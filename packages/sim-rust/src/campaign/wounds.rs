//! Wounds (`data/world/wounds.json`). A fire or an eruption killed or spared: nobody was hurt, so
//! the dead of a disaster showed only as graves and nobody in the town carried it afterwards.
//! Here each survivor can be wounded: for every death the disaster was expected to cause,
//! `woundsPerDeath` survivors are hurt on average. A wound is the condition `Wound` the
//! simulation already has: the person is ill for some weeks, works less, and then heals or dies
//! of it as any wounded person does. The chronicle links the wound to the disaster.
//!
//! Switched on per game (`CampaignOptions::wounds`, layout-2 extra flag 15), so earlier saves
//! replay as they did. The draws come from their own stream, `campaign.wounds`.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    wounds_per_death: u64,
    min_days: u32,
    max_days: u32,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../../../data/world/wounds.json"))
            .expect("Strata wound data");
        assert!(
            rules.wounds_per_death > 0 && (1..=rules.max_days).contains(&rules.min_days),
            "wound data out of range"
        );
        let _ = &rules.note;
        rules
    })
}

/// Totals over the game.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WoundTotals {
    pub wounded: u32,
}

impl Campaign {
    pub fn wounds_enabled(&self) -> bool {
        self.wounds_on
    }

    pub fn wound_totals(&self) -> WoundTotals {
        self.wound_totals
    }

    /// After a disaster killed with `death_permille` per resident: wounds some of the living of
    /// `town`. `what` names the disaster in the chronicle ("el incendio").
    pub(super) fn wound_survivors(
        &mut self,
        world: &mut World,
        town: usize,
        death_permille: u64,
        event: usize,
        what: &str,
    ) {
        if !self.wounds_on {
            return;
        }
        let rule = rules();
        let permille = (death_permille * rule.wounds_per_death).min(1_000);
        let survivors: Vec<usize> = world
            .living
            .iter()
            .copied()
            .filter(|&id| world.people[id].town == town)
            .collect();
        let rng = world.rng.stream("campaign.wounds").expect("wound stream");
        // Two draws per survivor whatever the outcome, so the stream never shifts.
        let hurt: Vec<(usize, u32)> = survivors
            .into_iter()
            .filter_map(|id| {
                let struck = u64::from(roll(rng, 1_000)) < permille;
                let days = rule.min_days + roll(rng, u64::from(rule.max_days - rule.min_days) + 1);
                struck.then_some((id, days))
            })
            .collect();
        for (id, days) in hurt {
            // Someone already ill carries that illness; the wound is not a second one.
            if self.lives[id].condition.is_some() {
                continue;
            }
            let text = format!("{} quedó herido en {what}.", world.people[id].name(id));
            let wound = self.event_add(EventKind::Illness, Some(town), &[id], Some(event), text);
            self.injure(id, self.day + days, wound);
            self.wound_totals.wounded += 1;
        }
    }
}
