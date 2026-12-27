//! Living ecology (`data/world/ecology.json`, DESIGN §3.4). A town's fishing grounds and woods
//! used to be numbers the map fixed for ever: a town could fish the same sea for a century and
//! there were no woods at all. Here both are stocks that regrow on a logistic curve, fastest at
//! half their full size, slowly when nearly gone.
//!
//! **Fish** (this file). The catch is capped by effort and scaled by how thick the fish are. A
//! small town takes less than the grounds give back; a town that keeps growing takes more, the
//! stock thins, the catch falls, and under the closing mark the fishers agree a closed season
//! (*veda*) and fish little until the stock returns. Boom, lean years, closure, recovery.
//!
//! **Woods** (`ecology/forest.rs`): firewood, timber, fires, and floods off bare slopes.
//!
//! No dice are rolled. Switched on per game (`CampaignOptions::ecology`, layout-2 extra flag 22),
//! so earlier saves replay as they did.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

mod forest;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Rules {
    #[serde(default)]
    note: String,
    fish: FishRules,
    pub(super) forest: forest::ForestRules,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FishRules {
    growth_permille_per_month: u64,
    sustain_percent: u64,
    effort_cap_percent: u32,
    low_permille: u64,
    close_permille: u64,
    reopen_permille: u64,
    closed_effort_percent: u32,
    refuge_permille: u64,
}

pub(super) fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/ecology.json"))
                .expect("Strata ecology data");
        let fish = &rules.fish;
        assert!(
            (1..=500).contains(&fish.growth_permille_per_month)
                && (1..=100).contains(&fish.sustain_percent)
                && fish.effort_cap_percent >= 100
                && fish.closed_effort_percent <= 100
                && fish.refuge_permille < fish.close_permille
                && fish.close_permille < fish.low_permille
                && fish.low_permille <= fish.reopen_permille
                && fish.reopen_permille <= 1_000,
            "fish data out of range"
        );
        rules.forest.check();
        let _ = &rules.note;
        rules
    })
}

/// How a stock stands, as the town has been told.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum StockState {
    /// Not yet counted: the stock starts full the first month the town exists.
    #[default]
    Unseen,
    Healthy,
    Low,
    /// Fish: a closed season is in force. Woods: the slopes are bare.
    Spent,
}

/// Running totals for reports and tests.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct EcologyTotals {
    /// Rations of fish landed.
    pub fish_caught: u64,
    /// Closed seasons agreed, and reopened.
    pub closures: u32,
    pub reopenings: u32,
    /// Firewood and timber taken, and woods burnt.
    pub wood_used: u64,
    pub wood_burnt: u64,
    /// Times a town's woods were stripped bare.
    pub bared: u32,
}

/// A stock's share of its full size, in permille.
fn permille(stock: u64, full: u64) -> u64 {
    (stock * 1_000).checked_div(full).unwrap_or(0)
}

/// One step of logistic regrowth: `rate`‰ of the stock, scaled by the room left.
fn regrow(stock: u64, full: u64, rate_permille: u64) -> u64 {
    if full == 0 {
        return 0;
    }
    stock * rate_permille * full.saturating_sub(stock) / full / 1_000
}

impl Campaign {
    pub fn ecology_enabled(&self) -> bool {
        self.ecology_on
    }

    pub fn ecology_totals(&self) -> EcologyTotals {
        self.ecology_totals
    }

    /// A town's fish stock and what its grounds hold when full, in rations.
    pub fn fish_stock(&self, town: usize) -> (u64, u64) {
        (self.fish_stock[town], self.fish_full(town))
    }

    pub fn fish_state(&self, town: usize) -> StockState {
        self.fish_state[town]
    }

    /// The fishing grounds a town works, as `feed` reads them.
    pub(super) fn fishing_grounds(&self, town: usize) -> u64 {
        let site = self.terrain.towns.get(town).map_or(0, |s| s.yields.fish);
        u64::from(site)
            + if town == 0 {
                u64::from(self.finished_work_bonus(WorkKind::Fishery))
            } else {
                0
            }
    }

    /// The full stock: the one whose best regrowth gives `sustainPercent` of the old daily cap
    /// (half the grounds) every day of the month.
    fn fish_full(&self, town: usize) -> u64 {
        let rule = &rules().fish;
        let sustained =
            self.fishing_grounds(town) / 2 * u64::from(DAYS_PER_MONTH) * rule.sustain_percent / 100;
        sustained * 4 * 1_000 / rule.growth_permille_per_month
    }

    /// For `feed`: the percent of the old effort cap a town may fish at, and how thick the fish
    /// are (permille of a full catch). `(100, 1000)` with the layer off.
    pub(super) fn fish_rule(&self, town: usize) -> (u32, u64) {
        if !self.ecology_on || self.fish_state[town] == StockState::Unseen {
            return (100, 1_000);
        }
        let rule = &rules().fish;
        let effort = if self.fish_state[town] == StockState::Spent {
            rule.effort_cap_percent * rule.closed_effort_percent / 100
        } else {
            rule.effort_cap_percent
        };
        let share = permille(self.fish_stock[town], self.fish_full(town));
        (effort, (share * 2).min(1_000))
    }

    /// The day's catch leaves the sea.
    pub(super) fn fish_landed(&mut self, caught: &[u32; MAX_TOWNS]) {
        if !self.ecology_on {
            return;
        }
        for town in 0..self.town_count {
            let taken = u64::from(caught[town]).min(self.fish_stock[town]);
            self.fish_stock[town] -= taken;
            self.ecology_totals.fish_caught += taken;
        }
    }

    /// Month's end: the stocks regrow and the towns learn how they stand.
    pub(super) fn monthly_ecology(&mut self, world: &World) {
        if !self.ecology_on {
            return;
        }
        for town in 0..self.town_count {
            self.monthly_fish(town);
            self.monthly_forest(world, town);
        }
    }

    fn monthly_fish(&mut self, town: usize) {
        let rule = &rules().fish;
        let full = self.fish_full(town);
        if self.fish_state[town] == StockState::Unseen {
            self.fish_stock[town] = full;
            self.fish_state[town] = StockState::Healthy;
            return;
        }
        let stock = self.fish_stock[town].min(full);
        let stock = (stock + regrow(stock, full, rule.growth_permille_per_month))
            .max(full * rule.refuge_permille / 1_000)
            .min(full);
        self.fish_stock[town] = stock;
        if full == 0 {
            return;
        }
        let share = permille(stock, full);
        let name = TOWN_NAMES[town];
        let (next, text) = match self.fish_state[town] {
            StockState::Healthy if share < rule.low_permille => (
                StockState::Low,
                format!("Las redes de {name} vuelven a medio llenar: se pesca más de lo que el mar repone."),
            ),
            StockState::Healthy | StockState::Low if share < rule.close_permille => {
                self.ecology_totals.closures += 1;
                (
                    StockState::Spent,
                    format!("Los caladeros de {name} están agotados: los pescadores acuerdan una veda."),
                )
            }
            StockState::Spent | StockState::Low if share >= rule.reopen_permille => {
                if self.fish_state[town] == StockState::Spent {
                    self.ecology_totals.reopenings += 1;
                }
                (
                    StockState::Healthy,
                    format!("El pescado vuelve a los caladeros de {name}."),
                )
            }
            _ => return,
        };
        let cause = self.fish_event[town];
        let event = self.event_add(EventKind::Ecology, Some(town), &[], cause, text);
        self.fish_event[town] = Some(event);
        self.fish_state[town] = next;
    }
}
