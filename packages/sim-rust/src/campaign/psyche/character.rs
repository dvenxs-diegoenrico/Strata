//! Character: what a temperament makes of a person at birth, and how much life can still bend it.
use super::rules::{rules, Source};

/// The character of someone born with these traits, values and genes. No dice: a function of them.
pub(super) fn birth_character(traits: &[u8; 7], values: &[u8; 10], genes: &[u8; 7]) -> [u8; 12] {
    rules().birth.each_ref().map(|sources| {
        let pull: i32 = sources
            .iter()
            .map(|&(source, weight)| {
                let (level, middle) = match source {
                    Source::Trait(i) => (traits[i], 50),
                    Source::Value(i) => (values[i], 50),
                    Source::Gene(i) => (genes[i], 128),
                };
                weight * (i32::from(level) - middle)
            })
            .sum();
        (128 + pull / 100).clamp(0, 255) as u8
    })
}

/// How much of a blow stays in the character at this age, in percent.
// Task 4 of the plan (memories that bend a character) is its first caller.
#[cfg_attr(not(test), expect(dead_code))]
pub(super) fn plasticity(age_years: u32) -> u32 {
    let points = &rules().plasticity;
    let after = points.partition_point(|point| point[0] <= age_years);
    let [from_age, from] = points[after - 1];
    let Some(&[to_age, to]) = points.get(after) else {
        return from;
    };
    (from * (to_age - age_years) + to * (age_years - from_age)) / (to_age - from_age)
}

#[cfg(test)]
mod tests {
    use super::super::Disposition;
    use super::*;

    const TRAITS: [u8; 7] = [50; 7];
    const VALUES: [u8; 10] = [50; 10];
    const GENES: [u8; 7] = [128; 7];

    fn of(character: [u8; 12], disposition: Disposition) -> u8 {
        character[disposition as usize]
    }

    #[test]
    fn character_follows_temperament() {
        assert_eq!(birth_character(&TRAITS, &VALUES, &GENES), [128; 12]);

        let mut careful = TRAITS;
        careful[1] = 85;
        let character = birth_character(&careful, &VALUES, &GENES);
        assert_eq!(of(character, Disposition::Discipline), 177);

        let mut unbeliever = VALUES;
        unbeliever[3] = 20;
        let character = birth_character(&TRAITS, &unbeliever, &GENES);
        assert_eq!(of(character, Disposition::Devotion), 74);
        assert_eq!(of(character, Disposition::Doubt), 152);

        let mut hardy = GENES;
        hardy[2] = 178;
        let character = birth_character(&TRAITS, &VALUES, &hardy);
        assert_eq!(of(character, Disposition::Resilience), 158);
    }

    #[test]
    fn the_extremes_stay_in_range() {
        for level in [0, 255] {
            birth_character(&[level; 7], &[level; 10], &[level; 7]);
        }
        let mut anxious = TRAITS;
        anxious[4] = 255;
        let character = birth_character(&anxious, &VALUES, &GENES);
        assert_eq!(of(character, Disposition::Resilience), 0);
        assert_eq!(of(character, Disposition::SelfEsteem), 0);
    }

    #[test]
    fn the_young_bend_more_than_the_old() {
        assert_eq!(plasticity(0), 200);
        assert_eq!(plasticity(6), 160);
        assert_eq!(plasticity(9), 145);
        assert!(plasticity(60) < plasticity(20));
        assert_eq!(plasticity(130), 30);
        assert_eq!(plasticity(400), 30);
        assert!((0..150).all(|age| plasticity(age + 1) <= plasticity(age)));
    }
}
