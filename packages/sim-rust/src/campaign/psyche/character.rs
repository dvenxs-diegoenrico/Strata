//! Character: what a temperament makes of a person at birth, and how much life can still bend it.
use super::reach::Role;
use super::rules::{rules, Bend, Candidate, Source};
use super::*;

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
pub(super) fn plasticity(age_years: u32) -> u32 {
    let points = &rules().plasticity;
    let after = points.partition_point(|point| point[0] <= age_years);
    let [from_age, from] = points[after - 1];
    let Some(&[to_age, to]) = points.get(after) else {
        return from;
    };
    (from * (to_age - age_years) + to * (age_years - from_age)) / (to_age - from_age)
}

/// A disposition that has gone far from where it was born.
pub(super) struct Turn {
    person: usize,
    disposition: Disposition,
    grown: bool,
    cause: usize,
}

/// What there is to learn from a memory.
pub(super) struct Lesson {
    pub(super) kind: EventKind,
    pub(super) feeling: Feeling,
    pub(super) blame: Blame,
    /// Who whoever learns it was in it.
    pub(super) role: Role,
    pub(super) proud: bool,
    /// Whether whoever is blamed was dear to them.
    pub(super) betrayed: bool,
    /// Whether they remember nothing else of the kind, or it is their first child.
    pub(super) first: bool,
    /// How many of the kind they have lived.
    pub(super) times: u8,
    pub(super) age: u32,
    /// What they were born like, and how they stood when it came.
    pub(super) born: [u8; 12],
    pub(super) then: Then,
    /// Whether it renews what they remembered already.
    pub(super) again: bool,
}

/// Whether what someone was born with is what a row of the data asks for.
fn is_of_temper(row: &Bend, born: &[u8; 12]) -> bool {
    let of = |side: Disposition| (born[side as usize], std::cmp::Reverse(side as usize));
    let mut temper = row.temper.iter();
    temper.all(|&(side, [from, to])| (from..=to).contains(&born[side as usize]))
        && row.leans.is_none_or(|[one, other]| of(one) > of(other))
}

/// Which way a memory pulls each disposition: percents of what the rows of the data say per 100 of
/// its weight.
pub(super) fn pulls(lesson: &Lesson) -> [i64; 12] {
    let bends = &rules().bends;
    let mut pulls = [0_i64; 12];
    for row in &bends.rows {
        let fits = (row.feel.is_empty() || row.feel.contains(&lesson.feeling))
            && (row.blame.is_empty() || row.blame.iter().any(|&who| names(who, lesson.blame)))
            && row.kind.is_none_or(|of| of == lesson.kind)
            && (row.who.is_empty() || row.who.contains(&lesson.role))
            && row.before.is_none_or(|before| lesson.age < before)
            && (!row.betrayed || lesson.betrayed)
            && (!row.first || lesson.first)
            && row.from.is_none_or(|from| lesson.age >= from)
            && row.alone.is_none_or(|alone| lesson.then.alone == alone)
            && (!row.hard || lesson.then.hard)
            && (!lesson.again || row.again)
            && is_of_temper(row, &lesson.born);
        if !fits {
            continue;
        }
        let mut add = |pull: &[(Disposition, i32)], share: u32| {
            for &(disposition, per_100) in pull {
                pulls[disposition as usize] += i64::from(per_100) * i64::from(share);
            }
        };
        match &row.proud {
            Some((share, besides)) if lesson.proud => {
                add(&row.bend, *share);
                add(besides, 100);
            }
            _ if lesson.times >= bends.hardened_after && !row.hardened.is_empty() => {
                add(&row.hardened, 100);
            }
            _ => add(&row.bend, 100),
        }
    }
    if !lesson.role.is_close() {
        // As with the faith a judgement touches at once (`take`): what befalls strangers and
        // friends does not move it.
        pulls[Disposition::Devotion as usize] = 0;
        pulls[Disposition::Doubt as usize] = 0;
    }
    pulls
}

impl Mind {
    /// What a memory does to the character of whoever has just formed or renewed it: `weight` is
    /// what it weighs, or what it adds to the one there was.
    pub(super) fn bend(&mut self, lesson: &Lesson, weight: u32) {
        let pulls = pulls(lesson);
        let depth = i64::from(weight) * i64::from(plasticity(lesson.age));
        for (level, pull) in self.character.iter_mut().zip(pulls) {
            // To the nearest whole: cut short, a light memory would never bend an adult.
            let moved = (pull * depth + (pull * depth).signum() * 500_000) / 1_000_000;
            *level = (i64::from(*level) + moved).clamp(0, 255) as u8;
        }
    }

    pub(super) fn is_proud(&self) -> bool {
        self.character[Disposition::Pride as usize] >= rules().bends.proud_from
    }

    /// Notes each disposition that stands far from birth for the first time on that side.
    pub(super) fn mark(&mut self, person: usize, cause: usize, turns: &mut Vec<Turn>) {
        let from = rules().marked.from;
        for disposition in Disposition::ALL {
            let i = disposition as usize;
            let (born, now) = (self.born[i], self.character[i]);
            let grown = now > born;
            let bit = 1 << (2 * i + usize::from(!grown));
            if now.abs_diff(born) >= from && self.told & bit == 0 {
                self.told |= bit;
                turns.push(Turn {
                    person,
                    disposition,
                    grown,
                    cause,
                });
            }
        }
    }
}

impl Campaign {
    /// A marked change of character goes into the chronicle, with what brought it.
    pub(super) fn tell_turn(&mut self, world: &World, turn: &Turn) {
        let person = &world.people[turn.person];
        let words = &rules().marked.words[turn.disposition as usize];
        let word = &words[usize::from(!turn.grown)][usize::from(person.female)];
        self.event_add(
            EventKind::Feeling,
            Some(person.town),
            &[turn.person],
            Some(turn.cause),
            format!("{} se ha vuelto {word}.", person.name(turn.person)),
        );
    }
}

/// Whether the data's word for someone is who this person holds answerable.
pub(super) fn names(who: Candidate, blame: Blame) -> bool {
    match blame {
        Blame::Myself => who == Candidate::Myself,
        Blame::Person(_) => who == Candidate::Person,
        Blame::Group => who == Candidate::Group,
        Blame::Ruler => who == Candidate::Ruler,
        Blame::God => who == Candidate::God,
        Blame::Nobody => who == Candidate::Nobody,
    }
}

#[cfg(test)]
mod tests {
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
        let mut careful = TRAITS;
        careful[1] = 255;
        let character = birth_character(&careful, &VALUES, &GENES);
        assert_eq!(of(character, Disposition::Discipline), 255);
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
