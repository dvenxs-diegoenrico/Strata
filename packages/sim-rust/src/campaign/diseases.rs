//! Disease ecology (`data/world/diseases.json`, DESIGN §3.1 and §3.5). The epidemics layer had one
//! disease, rolled once a year per town whatever the town was like. Here there are several, each
//! with a cause in the town's own state:
//!
//! - **viruela** (pox) comes from afar, spreads fast and leaves immunity, so it returns when a
//!   generation has grown up without it and then takes the children;
//! - **disentería** (flux) follows floods and crowding and yields to sanitation;
//! - **tercianas** (marsh fever) belong to wet land: nobody passes them on, a share of the town
//!   simply falls ill each bad summer;
//! - **peste** (plague) is rare, deadly, and likes full granaries;
//! - **pulmonía** (lung sickness) is winter's, worst where the woods are gone and houses are full.
//!
//! The island's medicine treats each with the efficacy its tiers already listed for fevers, flux,
//! lung sickness and pox (the last tier's pox efficacy is a vaccine). The plague has no cure.
//!
//! The yearly chance scales with people, so a small town has fewer outbreaks than a large one.
//! Rolls come from the epidemic stream, a fixed number per town in use. Switched on per game
//! (`CampaignOptions::diseases`, layout-2 extra flag 24, needs epidemics).
use super::intervention::GRAIN_PER_DAY;
use super::*;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    reference_people: u64,
    max_chance_permille: u64,
    /// Founders of this age or more arrive having had, where they came from, every disease that
    /// leaves immunity.
    founder_immune_age: u32,
    diseases: Vec<Disease>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Disease {
    id: String,
    name: String,
    /// `port`: news from afar that may not arrive. `local`: a sign in the town itself.
    warning: String,
    reason: String,
    earliest_day: u64,
    latest_day: u64,
    base_permille: u64,
    #[serde(default)]
    after_flood_permille: u64,
    #[serde(default)]
    crowded_permille: u64,
    #[serde(default)]
    wet_permille: u64,
    #[serde(default)]
    bare_woods_permille: u64,
    #[serde(default)]
    full_granary_permille: u64,
    hit_permille: u64,
    seed_cases: usize,
    #[serde(default)]
    seed_permille: usize,
    contacts_per_day: u32,
    contact_permille: u64,
    min_days: u32,
    span_days: u64,
    death_base_permille: u32,
    death_hunger_permille: u32,
    child_extra_permille: u32,
    old_age: u32,
    old_extra_permille: u32,
    #[serde(default)]
    immunity: bool,
    #[serde(default)]
    travels: bool,
    #[serde(default)]
    sanitation: bool,
    /// The medicine tiers' efficacy key that treats it (`data/people/medicine.json`); empty: none.
    #[serde(default)]
    medicine: String,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/diseases.json"))
                .expect("Strata disease data");
        assert!(rules.reference_people > 0 && rules.max_chance_permille <= 1_000);
        assert!(
            (1..=8).contains(&rules.diseases.len()),
            "one to eight diseases"
        );
        for disease in &rules.diseases {
            assert!(
                disease.earliest_day < disease.latest_day
                    && disease.latest_day <= u64::from(DAYS_PER_YEAR)
                    && disease.span_days > 0
                    && disease.seed_cases > 0
                    && disease.hit_permille <= 1_000
                    && matches!(disease.warning.as_str(), "port" | "local"),
                "disease {} out of range",
                disease.id
            );
        }
        let _ = &rules.note;
        rules
    })
}

/// Ids of the diseases, in data order.
pub fn disease_ids() -> Vec<&'static str> {
    rules().diseases.iter().map(|d| d.id.as_str()).collect()
}

/// What one disease has done in a game.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DiseaseTotals {
    pub outbreaks: u32,
    pub infected: u32,
    pub dead: u32,
}

/// How a disease spreads and kills, as `epidemics.rs` reads it.
pub(super) struct Strain {
    pub contacts_per_day: u32,
    pub contact_permille: u64,
    pub min_days: u32,
    pub span_days: u64,
    pub death_base_permille: u32,
    pub death_hunger_permille: u32,
    pub child_extra_permille: u32,
    pub old_age: u32,
    pub old_extra_permille: u32,
}

impl Campaign {
    pub fn diseases_enabled(&self) -> bool {
        self.diseases_on
    }

    /// Outbreaks, cases and deaths of each disease, in `disease_ids()` order.
    pub fn disease_totals(&self) -> &[DiseaseTotals] {
        &self.disease_totals
    }

    /// People who can no longer catch a disease.
    pub fn immune_to(&self, disease: usize) -> usize {
        self.immune_to.get(disease).map_or(0, BTreeSet::len)
    }

    pub(super) fn diseases_found(&mut self) {
        let count = rules().diseases.len();
        self.immune_to = vec![BTreeSet::new(); count];
        self.disease_totals = vec![DiseaseTotals::default(); count];
    }

    pub(super) fn disease_name(disease: usize) -> &'static str {
        &rules().diseases[disease].name
    }

    /// The numbers of a named disease in a town; sanitation slows the ones it can.
    pub(super) fn strain(&self, disease: usize, town: usize) -> Strain {
        let d = &rules().diseases[disease];
        let contact = if d.sanitation {
            d.contact_permille * self.unsanitary_permille(town) / 1_000
        } else {
            d.contact_permille
        };
        // What the island's medicine can do for this disease: a bad school of medicine (a
        // negative efficacy) kills more, a vaccine (1000) nobody.
        let untreated = if d.medicine.is_empty() {
            1_000
        } else {
            let tier = &rules::medicine().tiers[self.medicine_tier];
            (1_000 - i64::from(tier.efficacy_permille[d.medicine.as_str()])).clamp(0, 1_500) as u32
        };
        let treat = |permille: u32| permille * untreated / 1_000;
        Strain {
            contacts_per_day: d.contacts_per_day,
            contact_permille: contact,
            min_days: d.min_days,
            span_days: d.span_days,
            death_base_permille: treat(d.death_base_permille),
            death_hunger_permille: treat(d.death_hunger_permille),
            child_extra_permille: treat(d.child_extra_permille),
            old_age: d.old_age,
            old_extra_permille: treat(d.old_extra_permille),
        }
    }

    pub(super) fn disease_immune(&self, disease: usize, person: usize) -> bool {
        rules().diseases[disease].immunity && self.immune_to[disease].contains(&person)
    }

    /// A person recovered: whether they are now immune.
    pub(super) fn disease_recovered(&mut self, disease: usize, person: usize) -> bool {
        let lasting = rules().diseases[disease].immunity;
        if lasting {
            self.immune_to[disease].insert(person);
        }
        lasting
    }

    pub(super) fn disease_travels(disease: usize) -> bool {
        rules().diseases[disease].travels
    }

    /// How many fall ill on the first day.
    pub(super) fn disease_seeds(disease: usize, residents: usize) -> usize {
        let d = &rules().diseases[disease];
        d.seed_cases.max(residents * d.seed_permille / 1_000)
    }

    /// 1000 with no sanitation at all, less as medicine and the era improve it.
    fn unsanitary_permille(&self, town: usize) -> u64 {
        let sanitation =
            self.era_sanitation(town, rules::medicine().tiers[self.medicine_tier].sanitation);
        (1_000 - i64::from(sanitation)).clamp(0, 2_000) as u64
    }

    /// The year's chance of a disease in a town, in permille, before the roll.
    fn disease_chance(&self, world: &World, town: usize, disease: &Disease) -> u64 {
        let rule = rules();
        let place = &world.towns[town];
        let people = u64::from(place.population);
        let mut chance = disease.base_permille;
        if self.flooded_on[town].is_some_and(|day| self.day.saturating_sub(day) <= DAYS_PER_YEAR) {
            chance += disease.after_flood_permille;
        }
        if place.available_capacity() == 0 {
            chance += disease.crowded_permille;
        }
        if let Some(site) = self.terrain.towns.get(town) {
            let wet =
                u64::from(site.yields.freshwater_food) * 1_000 / u64::from(site.yields.food.max(1));
            // Wet land breeds more fever in a wet year and less in a dry one (climate cycles).
            chance += self.climate_flood_chance(disease.wet_permille * wet.min(1_000) / 1_000);
        }
        if self.ecology_on && matches!(self.forest_state(town), StockState::Low | StockState::Spent)
        {
            chance += disease.bare_woods_permille;
        }
        let year_of_grain = people * u64::from(GRAIN_PER_DAY) * u64::from(DAYS_PER_YEAR);
        if people > 0 && u64::from(self.markets[town].grain) > year_of_grain {
            chance += disease.full_granary_permille;
        }
        let chance = chance * people / rule.reference_people;
        let chance = if disease.sanitation {
            chance * self.unsanitary_permille(town) / 1_000
        } else {
            chance
        };
        chance.min(rule.max_chance_permille)
    }

    /// New year: each town rolls for each disease. Three rolls per disease and town, always, so
    /// the stream does not depend on what was drawn; at most one outbreak per town a year.
    pub(super) fn yearly_diseases(&mut self, world: &mut World) {
        if self.day == 0 {
            // The founders grew up where these diseases were old: the adults have had them.
            let month = self.day / DAYS_PER_MONTH;
            for &id in &world.living {
                if world.people[id].age(month) / 12 >= rules().founder_immune_age {
                    for (index, disease) in rules().diseases.iter().enumerate() {
                        if disease.immunity {
                            self.immune_to[index].insert(id);
                        }
                    }
                }
            }
        }
        let chances: Vec<Vec<u64>> = (0..self.town_count)
            .map(|town| {
                rules()
                    .diseases
                    .iter()
                    .map(|d| self.disease_chance(world, town, d))
                    .collect()
            })
            .collect();
        let rng = world
            .rng
            .stream("campaign.epidemic")
            .expect("epidemic stream");
        for (town, chances) in chances.iter().enumerate() {
            let mut chosen = None;
            for (index, disease) in rules().diseases.iter().enumerate() {
                let struck = u64::from(roll(rng, 1_000)) < chances[index];
                let span = disease.latest_day - disease.earliest_day;
                let day = self.day + (disease.earliest_day + u64::from(roll(rng, span))) as u32;
                let hits = u64::from(roll(rng, 1_000)) < disease.hit_permille;
                if struck && chosen.is_none() {
                    chosen = Some(epidemics::Outbreak::named(town, day, hits, index));
                }
            }
            self.outbreaks.extend(chosen);
        }
    }

    /// The warning a town gets before a named disease.
    pub(super) fn disease_warning(disease: usize, town: usize, day: u32) -> String {
        let d = &rules().diseases[disease];
        let on = day % DAYS_PER_YEAR + 1;
        if d.warning == "port" {
            format!(
                "Llegan noticias de {} en un puerto lejano; {} podría sufrirla hacia el día {on} (no es seguro).",
                d.name, TOWN_NAMES[town]
            )
        } else {
            format!(
                "{} teme un brote de {} hacia el día {on}: {}.",
                TOWN_NAMES[town], d.name, d.reason
            )
        }
    }

    pub(super) fn disease_count(
        &mut self,
        disease: Option<usize>,
        count: impl Fn(&mut DiseaseTotals),
    ) {
        if let Some(totals) = disease.and_then(|d| self.disease_totals.get_mut(d)) {
            count(totals);
        }
    }

    /// Immunity by disease for a report line.
    pub fn disease_summary(&self) -> BTreeMap<&'static str, (DiseaseTotals, usize)> {
        disease_ids()
            .into_iter()
            .enumerate()
            .filter_map(|(i, id)| Some((id, (*self.disease_totals.get(i)?, self.immune_to(i)))))
            .collect()
    }
}
