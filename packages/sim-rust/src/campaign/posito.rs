//! The pósito, a municipal granary (`data/world/posito.json`). Bread riots in the simulation are
//! hunger crises in towns that hold grain the poor cannot pay for, with the treasury already spent
//! on alms: nobody buys the bread, the town riots, nothing changes, it riots again. Societies that
//! ended such cycles kept grain, not coin: China's ever-normal granaries, Rome's annona and the
//! Spanish pósitos set grain aside in good months and handed it out in dearth.
//!
//! Each month a town whose market holds more than `fillAboveDays` of its people's grain sets part
//! of the surplus aside, up to `reserveDays`. The reserve stays in the market's stock but buyers
//! cannot buy it; a resident who cannot buy, with no coin alms and no ration order, eats from it
//! free (counted as distributed grain). Spoilage, fire or shipments that shrink the stock shrink
//! the reserve with it. No coin moves and no dice are rolled.
//!
//! Switched on per game (`CampaignOptions::posito`, layout-2 extra flag 11), so earlier saves replay
//! as they did.
use super::intervention::GRAIN_PER_DAY;
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    reserve_days: u32,
    fill_above_days: u32,
    just_price: u32,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../../../data/world/posito.json"))
            .expect("Strata pósito data");
        assert!(
            rules.reserve_days > 0 && rules.fill_above_days >= rules.reserve_days,
            "pósito data out of range"
        );
        let _ = &rules.note;
        rules
    })
}

/// Totals over the game.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PositoTotals {
    /// Grain set aside, and rations sold from the reserve at the just price.
    pub stored: u64,
    pub rations: u64,
    /// Grain handed out from the reserve.
    pub served: u64,
}

/// The just price at which a pósito sells its reserve in dearth.
pub(super) fn just_price() -> u32 {
    rules().just_price
}

impl Campaign {
    pub fn posito_enabled(&self) -> bool {
        self.posito_on
    }

    pub fn posito_totals(&self) -> PositoTotals {
        self.posito_totals
    }

    /// Grain a town holds in its pósito now (never more than its market's stock).
    pub fn posito_grain(&self, town: usize) -> u32 {
        self.posito[town].min(self.markets[town].grain)
    }

    /// A riot breaks out: the council opens the pósito free to the penniless for a month
    /// ("collective bargaining by riot": riots that won relief were the ones not repeated).
    pub(super) fn posito_concede(&mut self, town: usize) {
        if self.posito_on {
            self.posito_open[town] = self.day + DAYS_PER_MONTH;
        }
    }

    /// Month's end: set grain aside where the market has plenty, and tell the chronicle what
    /// each pósito handed out.
    pub(super) fn monthly_posito(&mut self, world: &mut World) {
        if !self.posito_on {
            return;
        }
        let rule = rules();
        for town in 0..self.town_count {
            let daily = world.towns[town].population * GRAIN_PER_DAY;
            let reserve = self.posito_grain(town);
            let target = daily * rule.reserve_days;
            let spare = self.markets[town]
                .grain
                .saturating_sub(reserve + daily * rule.fill_above_days);
            let added = target.saturating_sub(reserve).min(spare);
            self.posito[town] = reserve + added;
            self.posito_totals.stored += u64::from(added);
            let given = std::mem::take(&mut self.posito_month[town]);
            let free = std::mem::take(&mut self.posito_free[town]);
            if given > 0 {
                let rations = given / GRAIN_PER_DAY.max(1);
                let text = if free > 0 {
                    format!(
                        "Tras el motín, el concejo abre el pósito de {}: {rations} raciones, {} gratis para quien no tenía nada.",
                        TOWN_NAMES[town],
                        free / GRAIN_PER_DAY.max(1)
                    )
                } else {
                    format!(
                        "El pósito de {} vende {rations} raciones a precio justo a quienes no podían pagar el pan.",
                        TOWN_NAMES[town]
                    )
                };
                // "Why?" walks to the riot that forced it, or to the weather behind the dearth.
                let cause = if free > 0 {
                    self.events
                        .iter()
                        .rev()
                        .find(|e| e.kind == EventKind::Unrest && e.town == Some(town))
                        .map(|e| e.id)
                } else {
                    self.weather_causes[town]
                };
                self.event_add(EventKind::Granary, Some(town), &[], cause, text.clone());
                world.log(text);
            }
        }
    }
}
