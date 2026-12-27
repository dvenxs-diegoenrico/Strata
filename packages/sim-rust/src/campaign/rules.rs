use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

use super::Activity;

pub(super) const NEEDS: [&str; 5] = ["hunger", "energy", "social", "comfort", "meaning"];
pub(super) const TRAITS: [&str; 7] = [
    "openness",
    "conscientiousness",
    "extraversion",
    "agreeableness",
    "neuroticism",
    "riskAppetite",
    "timePreference",
];
pub(super) const VALUES: [&str; 10] = [
    "wealth",
    "status",
    "family",
    "faith",
    "freedom",
    "order",
    "fairness",
    "loyalty",
    "knowledge",
    "pleasure",
];
pub(super) const STAGES: [&str; 7] = [
    "infant", "child", "youth", "young", "prime", "elder", "twilight",
];
pub(super) const QUIRKS: [&str; 11] = [
    "Avaricia",
    "Devoción",
    "Cautela",
    "Apuesta",
    "Generosidad",
    "Ahorro",
    "Rencor",
    "Carisma",
    "Curiosidad",
    "Nocturnidad",
    "Punto ciego",
];

#[derive(Deserialize)]
struct RawVerb {
    id: String,
    works: bool,
    #[serde(default)]
    stages: Vec<String>,
    utility: RawUtility,
    effects: RawEffect,
}

type Weights = BTreeMap<String, i32>;

#[derive(Default, Deserialize)]
#[serde(default)]
struct RawUtility {
    #[serde(default)]
    needs: Weights,
    #[serde(default)]
    traits: Weights,
    #[serde(default)]
    values: Weights,
    base: i32,
    risk: i32,
    mood: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawEffect {
    #[serde(default)]
    needs: Weights,
    #[serde(default)]
    coins_percent: u64,
    #[serde(default)]
    reserve: u64,
    #[serde(default)]
    opinion: i8,
}

#[derive(Deserialize)]
struct RawQuirk {
    bias: Weights,
}

pub(super) struct Verb {
    pub works: bool,
    stages: [bool; 7],
    pub needs: [i32; 5],
    pub traits: [i32; 7],
    pub values: [i32; 10],
    pub base: i32,
    pub risk: i32,
    pub mood: i32,
    pub effect: [i32; 5],
    pub coins_percent: u64,
    pub reserve: u64,
    pub opinion: i8,
    pub quirks: [i32; QUIRKS.len()],
}

impl Verb {
    pub fn allows(&self, stage: usize) -> bool {
        self.stages[stage]
    }

    /// A home at or under the reserve does not have the coin for it.
    pub fn unaffordable(&self, coins: u64) -> bool {
        self.reserve > 0 && coins <= self.reserve
    }
}

fn weights<const N: usize>(fields: &[&str; N], source: &Weights) -> [i32; N] {
    fields.map(|name| source.get(name).copied().unwrap_or_default())
}

pub(super) fn verbs() -> &'static [Verb; Activity::ALL.len()] {
    static VERBS: OnceLock<[Verb; Activity::ALL.len()]> = OnceLock::new();
    VERBS.get_or_init(|| {
        let raw: Vec<RawVerb> =
            serde_json::from_str(include_str!("../../../../data/people/verbs.lineage.json"))
                .expect("Strata lineage verb data");
        let quirks: Vec<RawQuirk> =
            serde_json::from_str(include_str!("../../../../data/people/quirks.json"))
                .expect("Strata quirk data");
        Activity::ALL.map(|activity| {
            let row = raw
                .iter()
                .find(|row| row.id == activity.key())
                .expect("required verb");
            Verb {
                works: row.works,
                stages: STAGES
                    .map(|stage| row.stages.is_empty() || row.stages.iter().any(|s| s == stage)),
                needs: weights(&NEEDS, &row.utility.needs),
                traits: weights(&TRAITS, &row.utility.traits),
                values: weights(&VALUES, &row.utility.values),
                base: row.utility.base,
                risk: row.utility.risk,
                mood: row.utility.mood,
                effect: weights(&NEEDS, &row.effects.needs),
                coins_percent: row.effects.coins_percent,
                reserve: row.effects.reserve,
                opinion: row.effects.opinion,
                quirks: std::array::from_fn(|i| {
                    quirks[i]
                        .bias
                        .get(activity.key())
                        .copied()
                        .unwrap_or_default()
                }),
            }
        })
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct LifeRules {
    pub stages: [Stage; 7],
    pub gestation_days: u32,
    pub twins_permille: u32,
    pub fertility: Vec<Fertility>,
    pub min_birth_spacing_days: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Stage {
    pub start_age: u32,
    pub work_permille: u32,
    pub ration_permille: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Fertility {
    age: u32,
    per_month_permille: u32,
}

impl LifeRules {
    pub fn stage(&self, age: u32) -> usize {
        self.stages.partition_point(|stage| stage.start_age <= age) - 1
    }

    pub fn fertility(&self, age: u32) -> u32 {
        let i = self.fertility.partition_point(|point| point.age <= age);
        if i == 0 || i == self.fertility.len() {
            return 0;
        }
        let a = &self.fertility[i - 1];
        let b = &self.fertility[i];
        (a.per_month_permille * (b.age - age) + b.per_month_permille * (age - a.age))
            / (b.age - a.age)
    }
}

pub(super) fn life() -> &'static LifeRules {
    static RULES: OnceLock<LifeRules> = OnceLock::new();
    RULES.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../data/people/lifecycle.json"))
            .expect("Strata lifecycle data")
    })
}

#[derive(Deserialize)]
pub(super) struct MedicineRules {
    pub tiers: Vec<MedicineTier>,
    pub knowledge: Knowledge,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Knowledge {
    /// Knowledge a year per 128 points of intelligence among those who study.
    pub per_scholar_points: u32,
    pub decay_permille_per_year: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct MedicineTier {
    pub unlock_knowledge: u32,
    pub sanitation: i32,
    pub efficacy_permille: Weights,
}

pub(super) fn medicine() -> &'static MedicineRules {
    static RULES: OnceLock<MedicineRules> = OnceLock::new();
    RULES.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../data/people/medicine.json"))
            .expect("Strata medicine data")
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MortalityData {
    bands: Vec<Hazard>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Hazard {
    cause: String,
    from_age: u32,
    to_age: u32,
    per_year_permille: u32,
}

pub(super) fn hazards() -> &'static [[u32; 3]; 131] {
    static HAZARDS: OnceLock<[[u32; 3]; 131]> = OnceLock::new();
    HAZARDS.get_or_init(|| {
        let raw: MortalityData =
            serde_json::from_str(include_str!("../../../../data/people/mortality.json"))
                .expect("Strata hazard data");
        std::array::from_fn(|age| {
            ["old_age", "infant", "accident"].map(|cause| {
                let annual = raw
                    .bands
                    .iter()
                    .find(|band| {
                        band.cause == cause && (band.from_age..band.to_age).contains(&(age as u32))
                    })
                    .map_or(0, |band| band.per_year_permille);
                monthly_hazard(annual)
            })
        })
    })
}

fn monthly_hazard(annual_permille: u32) -> u32 {
    if annual_permille == 0 {
        return 0;
    }
    if annual_permille >= 1_000 {
        return 1_000_000;
    }
    // Find the nearest monthly probability in millionths by compounding
    // survival over 12 months. Fixed-point arithmetic matches across targets.
    const UNIT: u64 = 1_000_000_000;
    let survived = |monthly: u32| {
        let one_month = UNIT - u64::from(monthly) * 1_000;
        (0..12).fold(UNIT, |total, _| total * one_month / UNIT)
    };
    let annual_survival = UNIT - u64::from(annual_permille) * 1_000_000;
    let (mut lo, mut hi) = (0, 1_000_000);
    while lo < hi {
        let mid = (lo + hi) / 2;
        if survived(mid) > annual_survival {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    if survived(lo).abs_diff(annual_survival) < survived(lo - 1).abs_diff(annual_survival) {
        lo
    } else {
        lo - 1
    }
}
