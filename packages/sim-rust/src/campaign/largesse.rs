//! Accession largesse (`data/world/largesse.json`). Civil wars in the simulation gather in hungry
//! towns under new, weak rulers: an heir inherits a failing father's legitimacy, an appointed
//! outsider starts lower still, and with unrest above 400 legitimacy can only fall. New rulers in
//! history bought goodwill at accession: Roman emperors' handouts, coronation tax remissions,
//! opened granaries.
//!
//! A ruler who takes the seat by inheritance or appointment opens the town's pósito free to the
//! destitute for a month (with the pósito rules), remits the street's levy (homes outside the
//! richest fifth) for `remitMonths`, and gains `legitimacyGain`. No coin moves: the remitted levy is
//! simply not collected.
//!
//! Switched on per game (`CampaignOptions::largesse`, layout-2 extra flag 13), so earlier saves
//! replay as they did.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    remit_months: u32,
    legitimacy_gain: u32,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/largesse.json"))
                .expect("Strata largesse data");
        assert!(rules.legitimacy_gain <= 1_000, "largesse data out of range");
        let _ = &rules.note;
        rules
    })
}

impl Campaign {
    pub fn largesse_enabled(&self) -> bool {
        self.largesse_on
    }

    /// Whether the street of a town pays no levy this month (accession remission).
    pub(super) fn levy_remitted(&self, town: usize) -> bool {
        self.largesse_on && self.day < self.levy_remit_until[town]
    }

    /// A new ruler, seated by inheritance or appointment, buys goodwill.
    pub(super) fn accession_largesse(&mut self, world: &World, town: usize) {
        if !self.largesse_on {
            return;
        }
        let rule = rules();
        self.posito_concede(town);
        self.levy_remit_until[town] = self.day + rule.remit_months * DAYS_PER_MONTH;
        let Some(seat) = self.seats[town].as_mut() else {
            return;
        };
        seat.legitimacy = (seat.legitimacy + rule.legitimacy_gain).min(1_000);
        let ruler = seat.ruler;
        let cause = self
            .events
            .iter()
            .rev()
            .find(|e| e.kind == EventKind::Politics && e.town == Some(town))
            .map(|e| e.id);
        let granary = if self.posito_on {
            "abre el pósito a los pobres y "
        } else {
            ""
        };
        let text = format!(
            "{} {granary}perdona el gravamen de la calle {} meses al subir al gobierno de {}.",
            world.people[ruler].name(ruler),
            rule.remit_months,
            TOWN_NAMES[town]
        );
        self.event_add(EventKind::Politics, Some(town), &[ruler], cause, text);
    }
}
