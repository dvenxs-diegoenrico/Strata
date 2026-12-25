//! Arable land (`data/world/land.json`). The harvest used to be labour times a yield, so a second
//! farmer on the same field gathered as much as the first and no town was ever short of land.
//!
//! Each town has the arable hectares its terrain gives it, for good. Harvest = yield × √(land ×
//! field labour): twice the hands on the same land gather 1.41 times the grain, so the real wage
//! (grain per field worker, `EconomyMonth::real_wage`) falls as a town fills and rises when it
//! empties. Fields worked by more hands than they were laid out for also lose soil, which comes
//! back slowly once they are not. No dice are rolled; everything is integer.
//!
//! The terrain's food points now set how much land there is, so the older terrain term of
//! `grain_percent` is switched off with the layer on: it would count the same soil twice.
//!
//! Switched on per game (`CampaignOptions::arable`, layout-2 extra flag 19), so earlier saves
//! replay as they did. `land` was taken: it is the option of the land careers.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

/// Soil in its best state.
pub const SOIL_MAX: u32 = 1_000;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    base_hectares: u32,
    hectares_per_hundred_food: u32,
    standard_hectares: u32,
    max_hectares: u32,
    soil_start: u32,
    soil_floor_permille: u32,
    wear_per_year: u32,
    recovery_permille: u32,
    exhausted_below: u32,
    recovered_from: u32,
    technique_harvest_percent: u32,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../../../data/world/land.json"))
            .expect("Strata land data");
        assert!(
            (1..=10_000).contains(&rules.base_hectares)
                && rules.hectares_per_hundred_food <= 1_000
                && (1..=100).contains(&rules.standard_hectares)
                && (rules.standard_hectares..=1_000).contains(&rules.max_hectares)
                && rules.soil_start <= SOIL_MAX
                && rules.soil_floor_permille <= SOIL_MAX
                && rules.wear_per_year <= SOIL_MAX
                && rules.recovery_permille <= SOIL_MAX
                && rules.exhausted_below < rules.recovered_from
                && rules.recovered_from <= SOIL_MAX
                && rules.technique_harvest_percent <= 5_000,
            "land data out of range"
        );
        let _ = &rules.note;
        rules
    })
}

/// The fields of a town.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fields {
    /// Arable hectares, fixed by the terrain.
    pub hectares: u32,
    /// Fertility of the soil, 0 to `SOIL_MAX`.
    pub soil: u32,
    /// The soil fell under the exhaustion line and has not recovered yet.
    pub exhausted: bool,
    /// Field labour of the year so far, in thousandths of a full worker's day.
    labour: u64,
}

impl Fields {
    /// What `labour` (thousandths of a full worker) counts for on these fields: itself with the
    /// standard hectares per worker and good soil, less on crowded or tired land.
    pub fn effective(&self, labour: u32) -> u32 {
        let rule = rules();
        let hands = effective_labour(
            self.hectares,
            labour,
            rule.standard_hectares,
            rule.max_hectares,
        );
        let floor = rule.soil_floor_permille;
        let soil = floor + (SOIL_MAX - floor) * self.soil / SOIL_MAX;
        (u64::from(hands) * u64::from(soil) / u64::from(SOIL_MAX)) as u32
    }

    /// Soil after a year in which `workers` thousandths of a full worker tilled it on average.
    fn soil_after(&self, workers: u64) -> u32 {
        let rule = rules();
        let laid_out = u64::from(self.hectares) * 1_000 / u64::from(rule.standard_hectares);
        let wear = u64::from(rule.wear_per_year) * workers / laid_out.max(1);
        let gain = (SOIL_MAX - self.soil) * rule.recovery_permille / 1_000;
        (u64::from(self.soil + gain).saturating_sub(wear) as u32).min(SOIL_MAX)
    }
}

/// √(land × labour) with land counted in standard plots, so it equals `labour` when every worker
/// has `standard` hectares. Workers till `max` hectares each at most.
pub fn effective_labour(hectares: u32, labour: u32, standard: u32, max: u32) -> u32 {
    let labour = u64::from(labour);
    let tilled = (u64::from(hectares) * 1_000).min(labour * u64::from(max));
    (tilled * labour / u64::from(standard.max(1))).isqrt() as u32
}

impl Campaign {
    pub fn arable_enabled(&self) -> bool {
        self.arable_on
    }

    /// The fields of a town; `None` without the layer.
    pub fn fields(&self, town: usize) -> Option<Fields> {
        self.arable_on.then(|| self.fields[town])
    }

    pub(super) fn start_arable(&mut self) {
        let rule = rules();
        self.arable_on = true;
        for (fields, site) in self.fields.iter_mut().zip(&self.terrain.towns) {
            *fields = Fields {
                hectares: rule.base_hectares
                    + site.yields.food * rule.hectares_per_hundred_food / 100,
                soil: rule.soil_start,
                ..Fields::default()
            };
        }
    }

    /// A chartered town takes its part of the parent's fields, by the food its land gives against
    /// what the parent keeps: no hectare is made or lost, and the soil is as worn on both sides.
    pub(super) fn split_fields(&mut self, parent: usize, town: usize) {
        let food = |t: usize| u64::from(self.terrain.towns[t].yields.food) + 1;
        let (left, taken) = (food(parent), food(town));
        let part = |amount: u64| amount * taken / (left + taken);
        let old = self.fields[parent];
        let hectares = part(old.hectares.into()) as u32;
        let labour = part(old.labour);
        self.fields[town] = Fields {
            hectares,
            labour,
            ..old
        };
        self.fields[parent] = Fields {
            hectares: old.hectares - hectares,
            labour: old.labour - labour,
            ..old
        };
    }

    /// Harvest bonus of farming techniques, scaled by `techniqueHarvestPercent` with the layer.
    pub(super) fn arable_technique(&self, shift: i64) -> i64 {
        if self.arable_on {
            shift * i64::from(rules().technique_harvest_percent) / 100
        } else {
            shift
        }
    }

    pub(super) fn note_field_labour(&mut self) {
        if self.arable_on {
            for (fields, market) in self.fields.iter_mut().zip(&self.markets) {
                fields.labour += market.month.field_labour;
            }
        }
    }

    /// Soil wears where fields are crowded and recovers where they are not; crossing a line is
    /// chronicled, caused by the harvest that crossed it.
    pub(super) fn yearly_soil(&mut self, world: &mut World) {
        if !self.arable_on {
            return;
        }
        let rule = rules();
        for town in 0..self.town_count {
            let fields = &mut self.fields[town];
            let workers = std::mem::take(&mut fields.labour) / u64::from(DAYS_PER_YEAR);
            fields.soil = fields.soil_after(workers);
            let text = if !fields.exhausted && fields.soil < rule.exhausted_below {
                format!(
                    "La tierra de {} se agota: demasiados brazos para {} hectáreas.",
                    TOWN_NAMES[town], fields.hectares
                )
            } else if fields.exhausted && fields.soil >= rule.recovered_from {
                format!("La tierra de {} recupera su fuerza.", TOWN_NAMES[town])
            } else {
                continue;
            };
            fields.exhausted = !fields.exhausted;
            let cause = self
                .events
                .iter()
                .rposition(|e| e.kind == EventKind::Harvest && e.town == Some(town));
            self.event_add(EventKind::Soil, Some(town), &[], cause, text.clone());
            world.log(text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soil_stays_in_bounds_whatever_the_crowd() {
        for hectares in [0, 1, 40, 4_000, u32::MAX] {
            for soil in [0, 1, 500, SOIL_MAX] {
                for workers in [0, 1, 1_000, 3_000_000] {
                    let mut fields = Fields {
                        hectares,
                        soil,
                        ..Fields::default()
                    };
                    for _ in 0..200 {
                        fields.soil = fields.soil_after(workers);
                        assert!(fields.soil <= SOIL_MAX);
                    }
                    assert!(
                        fields.effective(3_000_000)
                            <= effective_labour(
                                hectares,
                                3_000_000,
                                rules().standard_hectares,
                                rules().max_hectares
                            )
                    );
                }
            }
        }
    }

    #[test]
    fn crowded_fields_settle_on_poorer_soil() {
        let settle = |workers: u64| {
            let mut fields = Fields {
                hectares: 400,
                soil: SOIL_MAX,
                ..Fields::default()
            };
            for _ in 0..500 {
                fields.soil = fields.soil_after(workers);
            }
            fields.soil
        };
        let (idle, laid_out, crowded) = (settle(0), settle(100_000), settle(400_000));
        assert!(
            idle > laid_out && laid_out > crowded,
            "{idle} {laid_out} {crowded}"
        );
    }
}
