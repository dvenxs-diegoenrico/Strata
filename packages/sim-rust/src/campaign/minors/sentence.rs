//! What the law answers to a theft the guards saw, by the age of whoever is caught. A tale or a
//! suspicion never gets here.
use super::rules::minors;
use super::*;

/// What a thief is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sentence {
    /// Nothing: a judge lets it be.
    Pardon,
    /// Their people are told, or they are when nobody grown lives with them.
    Warning,
    /// The same before the whole town.
    Public,
    /// They give back what they took, or ask forgiveness if they took nothing.
    Return,
    /// The home pays part of an adult's fine.
    Half { fine: u64 },
    /// The home cannot pay it all and keep its bread of the day: they work for whom they went to rob.
    Work { weeks: u32 },
    /// They live for a time in the home of this person.
    Placed { host: usize },
    /// An adult's fine, or what the home has of it.
    Full { fine: u64 },
}

impl Sentence {
    /// What sort of news it is for a mind (`psyche_tone`): what is given to somebody young weighs
    /// less than an adult's fine. A pardon, a warning or another home are no punishment, and the mind
    /// has nothing to say of them.
    pub(in super::super) fn tone(self) -> Option<i8> {
        match self {
            Self::Pardon | Self::Warning | Self::Placed { .. } => None,
            Self::Public | Self::Return | Self::Half { .. } | Self::Work { .. } => Some(-2),
            Self::Full { .. } => Some(-1),
        }
    }

    /// The coins that go from their home to the treasury.
    pub(in super::super) fn fine(self) -> u64 {
        match self {
            Self::Half { fine } | Self::Full { fine } => fine,
            _ => 0,
        }
    }

    /// As the digest of a save writes it: which it is, and how much or with whom.
    pub(super) fn written(self) -> [u32; 2] {
        match self {
            Self::Warning => [0, 0],
            Self::Half { fine } => [1, fine as u32],
            Self::Work { weeks } => [2, weeks],
            Self::Full { fine } => [3, fine as u32],
            Self::Pardon => [4, 0],
            Self::Public => [5, 0],
            Self::Return => [6, 0],
            Self::Placed { host } => [7, host as u32],
        }
    }

    /// How hard it is beside another given for the same; `None` for what is not held against others:
    /// an adult's, and a year in another home.
    pub(super) fn hardness(self) -> Option<u8> {
        match self {
            Self::Pardon => Some(0),
            Self::Warning | Self::Return => Some(1),
            Self::Public | Self::Half { .. } | Self::Work { .. } => Some(2),
            Self::Placed { .. } | Self::Full { .. } => None,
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
    /// What the law of this town gives this thief for so much when nobody judges them. Everybody
    /// answers as an adult without the layer.
    pub fn sentence_for(&self, world: &World, thief: usize, town: usize, take: u64) -> Sentence {
        let fine = justice::adult_fine(take);
        let home = self.lives[thief].household;
        let age = world.people[thief].age(self.day / DAYS_PER_MONTH);
        if !self.minors.on || age >= self.full_age(town) {
            return Sentence::Full {
                fine: fine.min(self.homes[home].coins),
            };
        }
        if age < minors().half_from_age {
            return Sentence::Warning;
        }
        self.hard_end(world, thief, take)
    }

    /// What a judge gives in this case, by what everything weighs together. The first time that
    /// hunger led to it is never given the hard sentence, whoever judges and whatever it all weighs:
    /// the parts stay what they are, and it is this that does not follow them.
    pub(super) fn sentence_weighed(&self, world: &World, theft: usize, total: i32) -> Sentence {
        let rule = minors();
        let file = &self.minors.files[&theft];
        let (child, take) = (file.child, file.took);
        let before = self.judged_before(child, self.events.len(), self.day);
        let spared = file.reason.is_need() && before == 0;
        let age = world.people[child].age(self.day / DAYS_PER_MONTH);
        let hard = total >= rule.judge.hard_from && !spared;
        match (age < rule.half_from_age, hard) {
            _ if total <= rule.judge.pardon_to => Sentence::Pardon,
            (true, false) => Sentence::Warning,
            (true, true) => Sentence::Public,
            (false, false) => Sentence::Return,
            (false, true) => self.hard_end(world, child, take),
        }
    }

    /// The most that somebody young of twelve or more is given: half the fine, or work.
    fn hard_end(&self, world: &World, thief: usize, take: u64) -> Sentence {
        let half = &minors().half;
        let home = self.lives[thief].household;
        let fine = justice::adult_fine(take) * half.fine_percent / 100;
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
    pub(super) fn has_somebody_grown(&self, world: &World, person: usize) -> bool {
        let month = self.day / DAYS_PER_MONTH;
        let mut members = self.homes[self.lives[person].household].members.iter();
        members.any(|&id| world.people[id].age(month) >= justice::adult_age())
    }

    /// What a sentence costs with the family and with the town; an adult's is in `laws.json`.
    pub(in super::super) fn sentence_standing(sentence: Sentence) -> [i8; 2] {
        let rule = minors();
        let half = &rule.half;
        let cost = |cost: &rules::Cost| [cost.family_standing, cost.town_standing];
        match sentence {
            Sentence::Pardon | Sentence::Placed { .. } => [0; 2],
            Sentence::Warning => cost(&rule.warning),
            Sentence::Public => cost(&rule.public),
            Sentence::Return => cost(&rule.r#return),
            Sentence::Half { .. } | Sentence::Work { .. } => {
                [half.family_standing, half.town_standing]
            }
            Sentence::Full { .. } => justice::adult_penalty(),
        }
    }

    /// How a sentence nobody judged is told: the guards of this town saw it, and each age is given
    /// its own.
    pub(in super::super) fn sentence_text(
        &self,
        world: &World,
        [thief, owner]: [usize; 2],
        town: usize,
        sentence: Sentence,
    ) -> String {
        let person = &world.people[thief];
        let (name, town) = (person.name(thief), TOWN_NAMES[town]);
        let age = person.age(self.day / DAYS_PER_MONTH);
        let caught = format!("La guardia de {town} sorprendió a {name}");
        let what = match sentence {
            Sentence::Full { fine } => format!(" y le impuso {fine} monedas de multa"),
            Sentence::Half { fine } => format!(
                ", de {age} años: su hogar paga {}, la mitad de la multa",
                moments::amount(fine)
            ),
            Sentence::Work { weeks } => {
                let name = |id: usize| world.people[id].name(id);
                let first = self.debt_that_passes(world, thief, owner);
                let passed = first.map_or(String::new(), |first| {
                    format!(", a quien pasan las que debía a {}", name(first))
                });
                format!(
                    ", de {age} años: trabajará {} para {}{passed}",
                    weeks_told(weeks),
                    name(owner)
                )
            }
            Sentence::Warning if self.has_somebody_grown(world, thief) => {
                format!(", de {age} años, y avisó a los suyos")
            }
            Sentence::Warning => format!(", de {age} años, y le hizo una advertencia"),
            // Only a judge gives these.
            Sentence::Pardon => format!(", de {age} años, y no le puso castigo"),
            Sentence::Public => {
                format!(", de {age} años, y le hizo una advertencia ante el pueblo")
            }
            Sentence::Return => format!(", de {age} años, y le mandó pedir perdón"),
            Sentence::Placed { host } => {
                let host = world.people[host].name(host);
                format!(", de {age} años, y decidió que viva en casa de {host}")
            }
        };
        format!("{caught}{what}; no se llevó nada.")
    }

    /// How a sentence of a case with a file is told: how the law came to know, and what whoever
    /// judged gives and why.
    pub(super) fn judged_text(
        &self,
        world: &World,
        theft: usize,
        judge: Option<usize>,
        sentence: Sentence,
        weighing: &Weighing,
    ) -> String {
        let file = &self.minors.files[&theft];
        let (child, owner) = (file.child, file.owner);
        if judge.is_none() && file.foiled {
            return self.sentence_text(world, [child, owner], file.town, sentence);
        }
        let name = |id: usize| world.people[id].name(id);
        let (town, who) = (TOWN_NAMES[file.town], name(child));
        let age = world.people[child].age(self.day / DAYS_PER_MONTH);
        let known = if file.foiled {
            format!("La guardia de {town} sorprendió a {who}, de {age} años.")
        } else {
            format!(
                "{} contó a la guardia de {town} lo que hizo {who}, de {age} años.",
                name(owner)
            )
        };
        let gives = match sentence {
            Sentence::Pardon => "no le pone castigo".to_owned(),
            Sentence::Warning if self.has_somebody_grown(world, child) => {
                "avisa a los suyos y nada más".to_owned()
            }
            Sentence::Warning => "le hace una advertencia y nada más".to_owned(),
            Sentence::Public => "le hace una advertencia ante el pueblo".to_owned(),
            Sentence::Return if file.foiled => "le manda pedir perdón y nada más".to_owned(),
            Sentence::Return => "le manda devolver lo que se llevó y nada más".to_owned(),
            Sentence::Half { fine } => format!(
                "manda que su hogar pague {}, la mitad de la multa",
                moments::amount(fine)
            ),
            Sentence::Work { weeks } => format!(
                "le manda trabajar {} para {}",
                weeks_told(weeks),
                name(owner)
            ),
            Sentence::Placed { host } => format!("decide que viva en casa de {}", name(host)),
            Sentence::Full { fine } => {
                format!("le pone {} de multa", moments::amount(fine))
            }
        };
        let hard = sentence.hardness() == Some(2);
        let why = self.why(child, weighing, hard);
        let judge = judge.map_or("La guardia".to_owned(), name);
        let first = matches!(sentence, Sentence::Work { .. })
            .then(|| self.debt_that_passes(world, child, owner))
            .flatten();
        let passed = first.map_or(String::new(), |first| {
            format!(
                " Las semanas que debía a {} pasan a {}.",
                name(first),
                name(owner)
            )
        });
        format!("{known} {judge} {gives}{why}.{passed}")
    }

    /// Whom they owed weeks to that go to another now: there is one debt at a time.
    fn debt_that_passes(&self, world: &World, child: usize, owner: usize) -> Option<usize> {
        let first = self.work_owed(world, child).map(|(first, _)| first);
        first.filter(|&first| first != owner)
    }
}

fn weeks_told(weeks: u32) -> String {
    match weeks {
        1 => "una semana".to_owned(),
        _ => format!("{weeks} semanas"),
    }
}
