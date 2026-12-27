//! Un veredicto: qué le pasó a una medida al cambiar la regla, y cuánto de eso lo explicaría la suerte.
use strata_sim::lab::trial::{luck_percent, median, Measure, Reading};

/// How sure a verdict is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// The islands still live.
    Waiting,
    /// The rule never came into play: every island lived the same life as its twin.
    Same,
    /// Luck alone would hardly do it.
    Clear,
    /// Something points that way, and luck could still do it.
    Hint,
    /// The islands with the change are no further apart than luck sets them.
    Luck,
}

/// Luck alone sets the islands this far apart at most this often, in percent: a clear verdict,
/// and one that only points somewhere.
const CLEAR: u32 = 6;
const HINT: u32 = 20;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict {
    pub measure: Measure,
    pub level: Level,
    /// The middle island with the change and the middle one without it.
    pub changed: u64,
    pub usual: u64,
    /// How often luck alone would set them this far apart, in percent.
    pub luck: u32,
    /// Islands of each kind that already lived all their years.
    pub islands: usize,
    planned: usize,
}

impl Verdict {
    /// The verdict on `measure` from the islands that finished, in the order of their dice.
    pub fn new(measure: Measure, changed: &[Reading], usual: &[Reading], planned: usize) -> Self {
        let islands = changed.len().min(usual.len());
        let read = |side: &[Reading]| -> Vec<u64> {
            side[..islands].iter().map(|r| r.get(measure)).collect()
        };
        let (with, without) = (read(changed), read(usual));
        let luck = luck_percent(&with, &without).unwrap_or(100);
        let level = if islands < planned {
            Level::Waiting
        } else if changed == usual {
            Level::Same
        } else {
            match luck {
                0..=CLEAR => Level::Clear,
                n if n <= HINT => Level::Hint,
                _ => Level::Luck,
            }
        };
        Self {
            measure,
            level,
            changed: median(&with),
            usual: median(&without),
            luck,
            islands,
            planned,
        }
    }

    pub fn name(&self) -> &'static str {
        match self.measure {
            Measure::Population => "Habitantes",
            Measure::Hunger => "Muertes por hambre",
            Measure::WarDead => "Muertes en guerras",
            Measure::Riots => "Motines",
            Measure::Wealth => "Riqueza",
            Measure::Inequality => "Desigualdad",
            Measure::Thefts => "Hurtos",
            Measure::Epidemics => "Muertes por epidemia",
            Measure::Migrants => "Gente que se fue",
        }
    }

    /// What more or less of the measure is called.
    fn what(&self) -> &'static str {
        match self.measure {
            Measure::Population => "gente",
            Measure::Hunger => "muertes por hambre",
            Measure::WarDead => "muertes en guerras",
            Measure::Riots => "motines",
            Measure::Wealth => "riqueza por persona",
            Measure::Inequality => "desigualdad",
            Measure::Thefts => "hurtos",
            Measure::Epidemics => "muertes por epidemia",
            Measure::Migrants => "gente que se va",
        }
    }

    pub fn headline(&self) -> String {
        let way = if self.changed > self.usual {
            "más"
        } else {
            "menos"
        };
        match self.level {
            Level::Waiting => format!("{} de {} islas listas", self.islands, self.planned),
            Level::Same => "Nada cambió".into(),
            Level::Clear if self.changed == self.usual => "Cambia, pero no en lo normal".into(),
            Level::Clear => capital(&format!("{way} {}", self.what())),
            Level::Hint if self.changed == self.usual => "Sin diferencia clara".into(),
            Level::Hint => format!("Quizá {way} {}", self.what()),
            Level::Luck => "Sin diferencia clara".into(),
        }
    }

    /// The numbers behind it: the middle island of each kind.
    pub fn numbers(&self) -> String {
        if self.islands == 0 {
            return String::new();
        }
        let change = if self.usual > 0 && self.changed != self.usual {
            let percent = self.changed.abs_diff(self.usual) * 100 / self.usual;
            let sign = if self.changed > self.usual { '+' } else { '-' };
            format!(" ({sign}{percent} %)")
        } else {
            String::new()
        };
        format!(
            "{} frente a {}{change}",
            thousands(self.changed),
            thousands(self.usual)
        )
    }

    /// How far luck could explain it.
    pub fn luck(&self) -> String {
        match self.level {
            Level::Waiting => "El veredicto llega cuando acaben.".into(),
            Level::Same => "La regla no llegó a actuar en estos años.".into(),
            _ if self.luck >= 100 => "La suerte sola lo explica.".into(),
            _ => format!("Por suerte saldría {} de cada 100 veces.", self.luck),
        }
    }
}

/// The two islands of the table while they live.
pub fn so_far(changed: u64, usual: u64) -> String {
    format!("Va: {} frente a {}", thousands(changed), thousands(usual))
}

fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}

/// A number with a thin gap every three digits, from five digits on: `12 345`, `1234`.
pub fn thousands(number: u64) -> String {
    let digits = number.to_string();
    if digits.len() < 5 {
        return digits;
    }
    let mut out = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(digit);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn people(values: &[u64]) -> Vec<Reading> {
        values
            .iter()
            .map(|&value| {
                let mut reading = Reading::default();
                reading.0[0] = value;
                reading
            })
            .collect()
    }

    fn verdict(changed: &[u64], usual: &[u64]) -> Verdict {
        Verdict::new(Measure::Population, &people(changed), &people(usual), 4)
    }

    #[test]
    fn four_islands_apart_from_four_are_a_clear_verdict() {
        let it = verdict(&[900, 950, 1_000, 980], &[400, 420, 500, 450]);
        assert_eq!(it.level, Level::Clear);
        assert_eq!(it.headline(), "Más gente");
        assert_eq!(it.numbers(), "950 frente a 420 (+126 %)");
        assert_eq!(it.luck(), "Por suerte saldría 3 de cada 100 veces.");
    }

    #[test]
    fn mixed_islands_are_luck_and_equal_ones_say_so() {
        let mixed = verdict(&[5, 9, 4, 8], &[6, 7, 5, 8]);
        assert_eq!(mixed.level, Level::Luck);
        assert_eq!(mixed.headline(), "Sin diferencia clara");
        let same = verdict(&[5, 9, 4, 8], &[5, 9, 4, 8]);
        assert_eq!(same.level, Level::Same);
        assert_eq!(same.headline(), "Nada cambió");
    }

    #[test]
    fn there_is_no_verdict_until_every_island_has_lived() {
        let early = verdict(&[900, 950], &[400, 420, 430]);
        assert_eq!(early.level, Level::Waiting);
        assert_eq!(early.headline(), "2 de 4 islas listas");
        assert_eq!(verdict(&[], &[]).numbers(), "");
    }

    #[test]
    fn long_numbers_are_spaced() {
        assert_eq!(thousands(1_234), "1234");
        assert_eq!(thousands(12_345), "12 345");
        assert_eq!(thousands(1_234_567), "1 234 567");
    }
}
