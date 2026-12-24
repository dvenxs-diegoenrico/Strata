//! Repeal of era laws (layer `era_rules`): a council that has turned against a law in force can
//! undo it. Laws used to pile up for a century, so every town ended with the same set; now the
//! set follows each council's balance of groups (`data/world/era_council.json`).
use super::era_layer::{EraState, FAVOR_BASE, RETRY_MONTHS};
use super::era_rules::EraRules;
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    min_years: u32,
    favor_shift: i64,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        compile(include_str!("../../../../data/world/era_council.json")).expect("era council data")
    })
}

fn compile(json: &str) -> Result<Rules, String> {
    let r: Rules = serde_json::from_str(json).map_err(|e| format!("era council: {e}"))?;
    let _ = &r.note;
    if r.min_years == 0 || !(0..=100).contains(&r.favor_shift) {
        return Err("era council: minYears must be at least 1 and favorShift in 0..=100".into());
    }
    Ok(r)
}

impl Campaign {
    /// Brings the repeal of the era law the council opposes most, if any has waited long enough.
    /// Returns whether the town's yearly turn was used.
    pub(super) fn era_repeal(
        &mut self,
        era: &mut EraState,
        world: &World,
        rules: &EraRules,
        town: usize,
    ) -> bool {
        let Some(seat) = self.seat(town) else {
            return false;
        };
        if !self.council {
            return false;
        }
        let r = self::rules();
        let month = self.day / DAYS_PER_MONTH;
        let clout = self.clouts[town];
        let mut worst: Option<(i64, usize)> = None;
        for (i, law) in rules.laws.iter().enumerate() {
            if era.enacted[town] & 1 << i == 0
                || month < era.since[town][i] + r.min_years * 12
                || month < era.retry[town][i]
            {
                continue;
            }
            let score: i64 = (0..3)
                .map(|g| {
                    law.stance[g] * i64::from(clout.clout[g]) * era.favor[town][g] / FAVOR_BASE
                })
                .sum();
            if score < 0 && worst.is_none_or(|(s, _)| score < s) {
                worst = Some((score, i));
            }
        }
        let Some((_, i)) = worst else {
            return false;
        };
        let law = &rules.laws[i];
        let (mut yes, mut no, mut adults_yes) = (0, 0, 0);
        for g in 0..3 {
            if law.stance[g] < 0 {
                yes += clout.clout[g];
                adults_yes += clout.adults[g];
            } else if law.stance[g] > 0 {
                no += clout.clout[g];
            }
        }
        let (path, passed, change) = council::ballot(seat.legitimacy, yes, no, adults_yes);
        let name = world.people[seat.ruler].name(seat.ruler);
        let path_name = ["decreto", "votación del consejo", "referéndum"][path];
        let verdict = if passed { "derogada" } else { "se mantiene" };
        self.event_add(
            EventKind::Law,
            Some(town),
            &[seat.ruler],
            self.last_unrest[town],
            format!(
                "{name} propone en {} derogar la ley «{}», por {path_name}: {verdict}.",
                TOWN_NAMES[town], law.name
            ),
        );
        if let Some(s) = self.seats[town].as_mut() {
            s.legitimacy = (i64::from(s.legitimacy) + change).clamp(0, 1_000) as u32;
        }
        // Either way the law is not brought up again for the usual wait.
        era.retry[town][i] = month + RETRY_MONTHS;
        if passed {
            era.enacted[town] &= !(1 << i);
            era.totals.laws_repealed += 1;
            for g in 0..3 {
                era.favor[town][g] =
                    (era.favor[town][g] - law.stance[g] * r.favor_shift).clamp(0, 1_000);
            }
            self.era_apply(era, world, town, &law.effects, true, -1);
        } else {
            era.totals.repeals_rejected += 1;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_data_loads_and_bad_values_are_refused() {
        let good = include_str!("../../../../data/world/era_council.json");
        assert!(compile(good).is_ok());
        assert!(compile(&good.replacen("\"minYears\": 8", "\"minYears\": 0", 1)).is_err());
        assert!(compile(&good.replacen("\"favorShift\": 30", "\"favorShift\": 300", 1)).is_err());
        assert!(compile(&good.replacen("\"favorShift\"", "\"favour\"", 1)).is_err());
    }
}
