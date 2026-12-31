//! What the law answers to a theft the guards saw, by the age of whoever is caught. A tale or a
//! suspicion never gets here.
use super::rules::minors;
use super::*;

/// What a thief is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sentence {
    /// Their people are told, or they are when nobody grown lives with them.
    Warning,
    /// The home pays part of an adult's fine.
    Half { fine: u64 },
    /// The home cannot pay it all and keep its bread of the day: they work for whom they went to rob.
    Work { weeks: u32 },
    /// An adult's fine, or what the home has of it.
    Full { fine: u64 },
}

impl Sentence {
    /// What sort of news it is for a mind (`psyche_tone`): what is given to somebody young weighs
    /// less than an adult's fine. A warning is no punishment, and the mind has nothing to say of it.
    pub(in super::super) fn tone(self) -> Option<i8> {
        match self {
            Self::Warning => None,
            Self::Half { .. } | Self::Work { .. } => Some(-2),
            Self::Full { .. } => Some(-1),
        }
    }

    /// The coins that go from their home to the treasury.
    pub(in super::super) fn fine(self) -> u64 {
        match self {
            Self::Half { fine } | Self::Full { fine } => fine,
            Self::Warning | Self::Work { .. } => 0,
        }
    }
}

/// The event of a sentence, and who it was for.
pub(in super::super) struct Case {
    pub thief: usize,
    pub owner: usize,
    pub town: usize,
    pub sentence: Sentence,
    /// Family and town standing it cost.
    pub cost: [i8; 2],
    pub event: usize,
}

impl Campaign {
    /// What the law gives this thief for so much. Everybody answers as an adult without the layer.
    pub fn sentence_for(&self, world: &World, thief: usize, take: u64) -> Sentence {
        let fine = justice::adult_fine(take);
        let home = self.lives[thief].household;
        let age = world.people[thief].age(self.day / DAYS_PER_MONTH);
        if !self.minors.on || age >= self.full_age(world.people[thief].town) {
            return Sentence::Full {
                fine: fine.min(self.homes[home].coins),
            };
        }
        let rule = minors();
        if age < rule.half_from_age {
            return Sentence::Warning;
        }
        let half = &rule.half;
        let fine = fine * half.fine_percent / 100;
        if self.has_somebody_grown(world, thief) && self.over_the_bread(home) >= fine {
            return Sentence::Half { fine };
        }
        // Whoever owes weeks already never owes fewer for having stolen again.
        let owed = self.weeks_of_work(world, thief);
        let weeks = (take / half.coins_per_week).max(u64::from(owed));
        Sentence::Work {
            weeks: weeks.clamp(half.weeks_from.into(), half.weeks_to.into()) as u32,
        }
    }

    /// Whether somebody who can answer for a home lives in theirs.
    fn has_somebody_grown(&self, world: &World, person: usize) -> bool {
        let month = self.day / DAYS_PER_MONTH;
        let mut members = self.homes[self.lives[person].household].members.iter();
        members.any(|&id| world.people[id].age(month) >= justice::adult_age())
    }

    /// What a sentence costs with the family and with the town; an adult's is in `laws.json`.
    pub(in super::super) fn sentence_standing(sentence: Sentence) -> [i8; 2] {
        let (warning, half) = (&minors().warning, &minors().half);
        match sentence {
            Sentence::Warning => [warning.family_standing, warning.town_standing],
            Sentence::Half { .. } | Sentence::Work { .. } => {
                [half.family_standing, half.town_standing]
            }
            Sentence::Full { .. } => justice::adult_penalty(),
        }
    }

    /// How the sentence is told.
    pub(in super::super) fn sentence_text(
        &self,
        world: &World,
        [thief, owner]: [usize; 2],
        sentence: Sentence,
    ) -> String {
        let person = &world.people[thief];
        let (name, town) = (person.name(thief), TOWN_NAMES[person.town]);
        let age = person.age(self.day / DAYS_PER_MONTH);
        let caught = format!("La guardia de {town} sorprendió a {name}");
        let what = match sentence {
            Sentence::Full { fine } => format!(" y le impuso {fine} monedas de multa"),
            Sentence::Warning if self.has_somebody_grown(world, thief) => {
                format!(", de {age} años, y avisó a los suyos")
            }
            Sentence::Warning => format!(", de {age} años, y le hizo una advertencia"),
            Sentence::Half { fine } => format!(
                ", de {age} años: su hogar paga {}, la mitad de la multa",
                moments::amount(fine)
            ),
            Sentence::Work { weeks } => {
                let name = |id: usize| world.people[id].name(id);
                // One debt at a time: what they owed somebody else goes with it.
                let before = self.work_owed(world, thief).map(|(first, _)| first);
                let passed = before
                    .filter(|&first| first != owner)
                    .map_or(String::new(), |first| {
                        format!(", a quien pasan las que debía a {}", name(first))
                    });
                let weeks = match weeks {
                    1 => "una semana".to_owned(),
                    _ => format!("{weeks} semanas"),
                };
                format!(
                    ", de {age} años: trabajará {weeks} para {}{passed}",
                    name(owner)
                )
            }
        };
        format!("{caught}{what}; no se llevó nada.")
    }
}
