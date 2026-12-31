//! What the player reads: the page of the year, and what the year before it left.
use super::{rules::rules, Year, *};

/// Why a leaning that would otherwise be possible is blocked: its days do not fit.
pub const NO_DAYS: &str = "No te quedan días.";

/// One way to spend part of the year.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaningOption {
    pub index: usize,
    pub label: &'static str,
    /// What its weeks are spent on, and whether at a parent's work.
    pub activity: Activity,
    pub at_work: bool,
    pub gives: String,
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
    /// Days of the weekly turns still to come: the plan can ask for more after weeks were lost.
    pub turn_days: u32,
    /// Days given this year to people the player went to see.
    pub given_days: u32,
    /// Those of them still to come, and the work owed for a theft.
    pub owed_days: u32,
    /// What the year that ended left; empty on the first page.
    pub last_year: Vec<String>,
    /// `last_year` tells a whole year, not only since the player took up this life.
    pub whole_year: bool,
    pub options: Vec<LeaningOption>,
    /// The year is under way; until then its page is due.
    pub begun: bool,
}

impl YearPage {
    /// Free days that would be left with these leanings, a bit each; `None` when what they add to
    /// the plan does not fit. Weeks already planned are kept even if illness or hunger left more of
    /// them than turns, and giving those back frees only the turns there are.
    pub fn days_left(&self, picks: u32) -> Option<u32> {
        let (mut ahead, mut lived, mut adds) = (0, 0, false);
        for option in &self.options {
            lived += option.lived;
            if picks >> option.index & 1 == 1 {
                ahead += if option.chosen {
                    option.ahead
                } else {
                    option.days
                };
                adds |= !option.chosen;
            }
        }
        let free = self.free_days.checked_sub(lived + ahead + self.given_days);
        let left = free.zip(self.turn_days.checked_sub(ahead + self.owed_days));
        left.map(|(free, turns)| free.min(turns))
            .or((!adds).then_some(0))
    }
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
        let work = world.trade_of_home(self, person);
        let left = self.weeks_left(world, year);
        // A healer is paid whatever they do with the week (`feed`).
        let earns = life().stages[stage].work_permille > 0 && !self.lives[person].practitioner;
        let options = rules()
            .leanings
            .iter()
            .enumerate()
            .filter(|(_, leaning)| self.offered(world, person, leaning))
            .map(|(index, leaning)| {
                let unpaid = (earns && !leaning.activity().works()).then_some(&*rules().no_wage);
                let costs = [
                    Some(&*leaning.costs).filter(|text| !text.is_empty()),
                    unpaid,
                ];
                LeaningOption {
                    index,
                    label: &leaning.label,
                    activity: leaning.activity(),
                    at_work: leaning.at_work,
                    gives: match work.filter(|_| leaning.at_work) {
                        Some((parent, track)) => format!(
                            "{} con {} ({})",
                            leaning.gives,
                            world.people[parent].name(parent),
                            track_name(track)
                        ),
                        None if leaning.activity() == Activity::Learn
                            && self.learning_counts(world, person) =>
                        {
                            rules().learning_gives.clone()
                        }
                        None => leaning.gives.clone(),
                    },
                    costs: costs.into_iter().flatten().collect::<Vec<_>>().join(", "),
                    days: leaning.weeks * DAYS_PER_WEEK,
                    chosen: year.chosen[index],
                    ahead: year.ahead[index] * DAYS_PER_WEEK,
                    lived: year.lived[index] * DAYS_PER_WEEK,
                    blocked: if year.chosen[index] {
                        None
                    } else {
                        self.out_of_reach(world, person, leaning)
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
            turn_days: self.turns_until(person, year.end) * DAYS_PER_WEEK,
            given_days: year.given * DAYS_PER_WEEK,
            owed_days: self.turns_owed(world, person) * DAYS_PER_WEEK,
            last_year: year.last_year.clone(),
            whole_year: year.last_whole,
            options,
            begun: year.begun,
        })
    }

    /// What a year left, a line each: coin, skill, bad weeks, what happened and what had no time.
    pub(super) fn year_told(&self, year: &Year) -> Vec<String> {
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
        // Rises, falls and changes of trade have events of their own; a first job has none.
        match (start.job, self.job(id)) {
            (None, Some(job)) => lines.push(format!(
                "Empezaste en un oficio: {}.",
                track_name(usize::from(job.track))
            )),
            (Some(old), Some(job)) if old.track == job.track && old.skill != job.skill => {
                lines.push(format!(
                    "Tu habilidad en el oficio pasó de {} a {}.",
                    old.skill, job.skill
                ));
            }
            _ => {}
        }
        for (weeks, what) in [
            (start.hungry, &rules().bad_weeks.hungry),
            (start.ill, &rules().bad_weeks.ill),
            (start.low, &rules().bad_weeks.low),
        ] {
            match weeks {
                0 => {}
                1 => lines.push(format!("Pasaste una semana de {what}.")),
                _ => lines.push(format!("Pasaste {weeks} semanas de {what}.")),
            }
        }
        match start.owed {
            0 => {}
            1 => lines.push("Trabajaste una semana para otro hogar por lo que hiciste.".into()),
            weeks => lines.push(format!(
                "Trabajaste {weeks} semanas para otro hogar por lo que hiciste."
            )),
        }
        lines.extend(self.year_events(year));
        if year.begun {
            let weeks = year.ahead.into_iter().zip(year.lived);
            for (leaning, (ahead, lived)) in rules().leanings.iter().zip(weeks) {
                if ahead > 0 && lived == 0 {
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

    /// Notes a death in the home of the followed life or among its nearest kin, for its next page.
    pub(in super::super) fn note_loss(&mut self, world: &World, dead: usize, death: usize) {
        let Some(year) = &mut self.year else { return };
        let (person, life) = (&world.people[year.person], &self.lives[year.person]);
        let parents = person.parents;
        if life.household == self.lives[dead].household
            || person.partner == Some(dead)
            || parents.is_some_and(|parents| parents.contains(&dead))
            || life.children.contains(&dead)
        {
            year.losses.push(death);
        }
    }

    /// The last events of the year of a life and the deaths noted in it, newest last.
    fn year_events(&self, year: &Year) -> Vec<String> {
        let id = year.person;
        let mut told: Vec<String> = self.events[year.start.events..]
            .iter()
            .rev()
            .filter(|event| match event.kind {
                EventKind::Death => year.losses.contains(&event.id),
                EventKind::Marriage | EventKind::Birth | EventKind::Career | EventKind::Crime => {
                    event.actors.contains(&id)
                }
                _ => false,
            })
            .take(rules().most_events)
            .map(|event| self.event_told(event, id))
            .collect();
        told.reverse();
        told
    }

    /// An event as this person knows it. Whoever is robbed unseen misses the coins but not who took
    /// them.
    fn event_told(&self, event: &Event, person: usize) -> String {
        let robbed = event.kind == EventKind::Crime && event.actors.first() != Some(&person);
        if robbed && !self.was_foiled(event) {
            "Alguien se llevó monedas de casa sin que nadie lo viera.".to_owned()
        } else {
            event.text.clone()
        }
    }
}
