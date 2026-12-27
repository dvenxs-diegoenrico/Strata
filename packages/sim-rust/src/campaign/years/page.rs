//! What the player reads: the page of the year, and what the year before it left.
use super::{rules::rules, Year, *};

/// Why a leaning that would otherwise be possible is blocked: its days do not fit.
pub const NO_DAYS: &str = "No te quedan días.";

/// One way to spend part of the year.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaningOption {
    pub index: usize,
    pub label: &'static str,
    pub gives: &'static str,
    /// What it takes besides the days; empty when nothing.
    pub costs: String,
    pub days: u32,
    pub chosen: bool,
    /// Days of it still to come, and already lived this year.
    pub ahead: u32,
    pub lived: u32,
    pub blocked: Option<&'static str>,
}

/// The page of a followed life's year.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YearPage {
    pub person: usize,
    pub age: u32,
    pub free_days: u32,
    pub left_days: u32,
    /// What the year that ended left; empty on the first page.
    pub last_year: Vec<String>,
    /// `last_year` tells a whole year, not only since the player took up this life.
    pub whole_year: bool,
    pub options: Vec<LeaningOption>,
    /// The year is under way; until then its page is due.
    pub begun: bool,
}

impl Campaign {
    pub(super) fn year_page(&self, world: &World, person: usize) -> Option<YearPage> {
        let year = self.year.as_ref().filter(|year| year.person == person)?;
        let resident = world.people.get(person)?;
        if resident.died.is_some() {
            return None;
        }
        let age = resident.age(world.month);
        let stage = life().stage(age);
        let left = self.weeks_left(year);
        let earns = life().stages[stage].work_permille > 0;
        let options = rules()
            .leanings
            .iter()
            .enumerate()
            .filter(|(_, leaning)| verbs()[leaning.activity() as usize].allows(stage))
            .map(|(index, leaning)| {
                let unpaid = (earns && !leaning.activity().works()).then_some(&*rules().no_wage);
                let costs = [
                    Some(&*leaning.costs).filter(|text| !text.is_empty()),
                    unpaid,
                ];
                LeaningOption {
                    index,
                    label: &leaning.label,
                    gives: &leaning.gives,
                    costs: costs.into_iter().flatten().collect::<Vec<_>>().join(", "),
                    days: leaning.weeks * DAYS_PER_WEEK,
                    chosen: year.chosen[index],
                    ahead: year.ahead[index] * DAYS_PER_WEEK,
                    lived: year.lived[index] * DAYS_PER_WEEK,
                    blocked: if year.chosen[index] {
                        None
                    } else {
                        self.out_of_reach(world, person, leaning.activity())
                            .or((leaning.weeks > left).then_some(NO_DAYS))
                    },
                }
            })
            .collect();
        Some(YearPage {
            person,
            age,
            free_days: year.free * DAYS_PER_WEEK,
            left_days: left * DAYS_PER_WEEK,
            last_year: year.last_year.clone(),
            whole_year: year.last_whole,
            options,
            begun: year.begun,
        })
    }

    /// What a year left, a line each: coin, skill, bad weeks, what happened and what had no time.
    pub(super) fn year_told(&self, world: &World, year: &Year) -> Vec<String> {
        let (id, start) = (year.person, &year.start);
        let mut lines = Vec::new();
        let coins = self.homes[self.lives[id].household].coins;
        if coins != start.coins {
            let since = if year.whole {
                "hace un año había"
            } else {
                "cuando tomaste su vida había"
            };
            lines.push(format!(
                "En casa hay {coins} monedas; {since} {}.",
                start.coins
            ));
        }
        let skill = self.jobs.get(&id).map(|job| job.skill);
        if let (Some(before), Some(now)) = (start.skill, skill) {
            if before != now {
                lines.push(format!(
                    "Tu habilidad en el oficio pasó de {before} a {now}."
                ));
            }
        }
        for (weeks, what) in [(start.hungry, "hambre"), (start.ill, "enfermedad")] {
            match weeks {
                0 => {}
                1 => lines.push(format!("Pasaste una semana de {what}.")),
                _ => lines.push(format!("Pasaste {weeks} semanas de {what}.")),
            }
        }
        lines.extend(self.year_events(world, id, start.events));
        if year.begun {
            for (leaning, ahead) in rules().leanings.iter().zip(year.ahead) {
                if ahead == leaning.weeks {
                    lines.push(format!("No hubo tiempo para «{}».", leaning.label));
                } else if ahead > 0 {
                    let label = &leaning.label;
                    let days = ahead * DAYS_PER_WEEK;
                    lines.push(format!(
                        "«{label}» se quedó a medias: faltaron {days} días."
                    ));
                }
            }
        }
        lines
    }

    /// The last events of a life and the deaths of its nearest since event `first`, newest last.
    fn year_events(&self, world: &World, id: usize, first: usize) -> Vec<String> {
        let person = &world.people[id];
        let near = |other: &usize| {
            person.partner == Some(*other)
                || person
                    .parents
                    .is_some_and(|parents| parents.contains(other))
                || self.lives[id].children.contains(other)
        };
        let mut told: Vec<String> = self.events[first..]
            .iter()
            .rev()
            .filter(|event| match event.kind {
                EventKind::Death => event.actors.first().is_some_and(near),
                EventKind::Marriage | EventKind::Birth | EventKind::Career | EventKind::Crime => {
                    event.actors.contains(&id)
                }
                _ => false,
            })
            .take(rules().most_events)
            .map(|event| {
                // The one who was robbed does not know by whom.
                if event.kind == EventKind::Crime && event.actors.first() != Some(&id) {
                    "Alguien quiso robar en tu casa.".to_owned()
                } else {
                    event.text.clone()
                }
            })
            .collect();
        told.reverse();
        told
    }
}
