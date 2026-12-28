//! Woods (`data/world/ecology.json`, `forest`). A town's woods give firewood for every person
//! each month and timber for each house begun; a town fire burns part of them. They regrow on a
//! logistic curve over decades. Bare slopes shed rain: the flood chance rises as the woods go.
use super::*;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(in super::super) struct ForestRules {
    units_per_wood: u64,
    min_wood: u64,
    growth_permille_per_year: u64,
    firewood_per_person_month: u64,
    timber_per_house: u64,
    fire_permille_per_severity: u64,
    low_permille: u64,
    bare_permille: u64,
    recover_permille: u64,
    refuge_permille: u64,
    flood_extra_percent: u64,
}

impl ForestRules {
    pub(super) fn check(&self) {
        assert!(
            self.units_per_wood > 0
                && (1..=500).contains(&self.growth_permille_per_year)
                && self.refuge_permille < self.bare_permille
                && self.bare_permille < self.low_permille
                && self.low_permille <= self.recover_permille
                && self.recover_permille <= 1_000
                && self.fire_permille_per_severity <= 100
                && self.flood_extra_percent <= 400,
            "forest data out of range"
        );
    }
}

impl Campaign {
    /// A town's woods and what its land holds when fully grown.
    pub fn forest(&self, town: usize) -> (u64, u64) {
        (self.forest[town], self.forest_full(town))
    }

    pub fn forest_state(&self, town: usize) -> StockState {
        self.forest_state[town]
    }

    fn forest_full(&self, town: usize) -> u64 {
        let rule = &rules().forest;
        let wood = self.terrain.towns.get(town).map_or(0, |s| s.yields.wood);
        u64::from(wood).max(rule.min_wood) * rule.units_per_wood
    }

    /// Wood in the steepest corners, that no cutting reaches.
    pub(in super::super) fn forest_floor(&self, town: usize) -> u64 {
        self.forest_full(town) * rules().forest.refuge_permille / 1_000
    }

    /// Flood chance off the town's slopes: up to `floodExtraPercent` more as the woods go.
    pub(in super::super) fn ecology_flood_chance(&self, town: usize, permille: u64) -> u64 {
        if !self.ecology_on || self.forest_state[town] == StockState::Unseen {
            return permille;
        }
        let full = self.forest_full(town).max(1);
        let lost = full.saturating_sub(self.forest[town]);
        permille * (100 + rules().forest.flood_extra_percent * lost / full) / 100
    }

    /// Whether the hills have this much wood within reach today; always so where nobody counts it.
    pub(in super::super) fn has_wood(&self, town: usize, wood: u64) -> bool {
        let counted = self.ecology_on && self.forest_state[town] != StockState::Unseen;
        !counted || self.forest[town] >= self.forest_floor(town) + wood
    }

    /// Cuts wood for something other than the month's fires and houses.
    pub(in super::super) fn cut_wood(&mut self, town: usize, wood: u64) {
        if self.ecology_on && self.forest_state[town] != StockState::Unseen {
            let cut = wood.min(self.forest[town].saturating_sub(self.forest_floor(town)));
            self.forest[town] -= cut;
            self.ecology_totals.wood_used += cut;
        }
    }

    /// A town fire reaches the woods.
    pub(in super::super) fn forest_burn(&mut self, town: usize, severity: u32) {
        if !self.ecology_on {
            return;
        }
        let rule = &rules().forest;
        let burnt =
            self.forest[town] * rule.fire_permille_per_severity * u64::from(severity) / 1_000;
        let burnt = burnt.min(self.forest[town]);
        self.forest[town] -= burnt;
        self.ecology_totals.wood_burnt += burnt;
    }

    pub(super) fn monthly_forest(&mut self, world: &World, town: usize) {
        let rule = &rules().forest;
        let full = self.forest_full(town);
        if self.forest_state[town] == StockState::Unseen {
            self.forest[town] = full;
            self.forest_state[town] = StockState::Healthy;
            return;
        }
        let since = self.day.saturating_sub(DAYS_PER_MONTH);
        let begun = self
            .dwellings(town)
            .iter()
            .filter(|house| house.started > since)
            .count() as u64;
        let need = u64::from(world.towns[town].population) * rule.firewood_per_person_month
            + begun * rule.timber_per_house
            + self.oven_wood(town)
            + self.shop_wood(town);
        let need = self.worked(town, Area::Woods, need);
        let stock = self.forest[town].min(full);
        let floor = self.forest_floor(town);
        let grown = stock + regrow(stock, full, rule.growth_permille_per_year) / 12;
        let used = need.min(grown.saturating_sub(floor));
        let stock = (grown - used).max(floor).min(full);
        self.forest[town] = stock;
        self.ecology_totals.wood_used += used;
        let share = permille(stock, full);
        let name = TOWN_NAMES[town];
        let (next, text) = match self.forest_state[town] {
            StockState::Healthy if share < rule.low_permille => (
                StockState::Low,
                format!("Los montes de {name} clarean: se tala más de lo que crece."),
            ),
            StockState::Healthy | StockState::Low if share < rule.bare_permille => {
                self.ecology_totals.bared += 1;
                (
                    StockState::Spent,
                    format!("Las laderas de {name} han quedado peladas: la lluvia ya no encuentra monte que la frene."),
                )
            }
            StockState::Spent | StockState::Low if share >= rule.recover_permille => (
                StockState::Healthy,
                format!("El monte vuelve a cerrar sobre las laderas de {name}."),
            ),
            _ => return,
        };
        let cause = self.forest_event[town];
        let event = self.event_add(EventKind::Ecology, Some(town), &[], cause, text);
        self.forest_event[town] = Some(event);
        self.forest_state[town] = next;
    }
}
