//! Reach: whom an event gets to, and what each of them is to those it happened to.
use super::rules::{rules, Entry, Subject};
use super::*;
use std::ops::Range;

/// Who a person is in an event. Its place in `ALL` is its place in the data's entries, and the
/// order in which a person takes the first that fits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// It happened to them.
    Subject,
    /// Named in the event, but it happened to someone else.
    Other,
    Household,
    /// Parents, children and partner of the subject.
    Kin,
    Friend,
    Rival,
    Town,
}

impl Role {
    pub(super) const ALL: [Self; 7] = [
        Self::Subject,
        Self::Other,
        Self::Household,
        Self::Kin,
        Self::Friend,
        Self::Rival,
        Self::Town,
    ];

    /// Whether it befell the person or their own, rather than someone they know or live near.
    pub(super) fn is_close(self) -> bool {
        matches!(
            self,
            Self::Subject | Self::Other | Self::Household | Self::Kin
        )
    }

    /// Its id in the data.
    pub(super) fn key(self) -> &'static str {
        [
            "subject",
            "other",
            "household",
            "kin",
            "friend",
            "rival",
            "town",
        ][self as usize]
    }
}

/// Someone an event reaches, and through whom (nobody in particular for their town).
pub(super) struct Reached {
    pub person: usize,
    pub role: Role,
    pub subject: Option<usize>,
    /// Their neuroticism.
    pub nerves: u8,
}

/// What someone is to a subject.
#[derive(Clone, Copy)]
pub(super) struct Link {
    person: usize,
    role: Role,
    subject: usize,
}

/// What the end of a day asks about everyone, looked up once.
#[derive(Default)]
pub(super) struct Neighbourhood {
    /// By subject.
    acquaintances: Vec<Link>,
    /// Those whose weekly turn is today.
    pub(super) turn: Vec<usize>,
    /// The living of each town, by ascending id, and the nerves of each.
    towns: [Vec<(usize, u8)>; MAX_TOWNS],
    /// Those born on the day of the first event or later, by ascending id: whoever of them hears of
    /// something may have been born too late for it.
    newborn: Vec<usize>,
}

impl Campaign {
    /// One look at everyone serves a whole day: opinions are held by those who have them, so the
    /// friends and rivals of whoever these events happened to are found by asking all.
    pub(super) fn neighbourhood(&self, world: &World, events: Range<usize>) -> Neighbourhood {
        let first = self.events.get(events.start);
        let since = first.map_or(i32::MAX, |event| event.day as i32);
        let mut subjects: Vec<usize> = events
            .filter_map(|event| Some((self.entry(event)?, event)))
            .filter(|(entry, _)| entry.reaches(Role::Friend) || entry.reaches(Role::Rival))
            .flat_map(|(entry, event)| subjects(entry, &self.events[event]))
            .copied()
            .collect();
        subjects.sort_unstable();
        subjects.dedup();
        let weekday = self.day % DAYS_PER_WEEK;
        let tuning = &rules().appraisal;
        let mut around = Neighbourhood::default();
        for &person in &world.living {
            let life = &self.lives[person];
            around.towns[world.people[person].town].push((person, life.traits[4]));
            if life.born_day >= since {
                around.newborn.push(person);
            }
            if life.offset == weekday {
                around.turn.push(person);
            }
            if subjects.is_empty() {
                continue;
            }
            for &(subject, opinion) in &life.opinions {
                let role = if opinion >= tuning.friend {
                    Role::Friend
                } else if opinion <= tuning.rival {
                    Role::Rival
                } else {
                    continue;
                };
                if subjects.binary_search(&subject).is_ok() {
                    around.acquaintances.push(Link {
                        person,
                        role,
                        subject,
                    });
                }
            }
        }
        around.acquaintances.sort_by_key(|link| link.subject);
        around
    }

    /// The living an event reaches, each once and by ascending id.
    pub(super) fn reached(
        &self,
        world: &World,
        entry: &Entry,
        event: usize,
        around: &Neighbourhood,
    ) -> Vec<Reached> {
        let unnamed = self.psyche.unnamed.get(&event);
        let event = &self.events[event];
        let (named, subjects) = match unnamed {
            Some(people) => (&people[..], &people[..]),
            None => (&event.actors[..], subjects(entry, event)),
        };
        let mut near = self.near(world, named, subjects, &around.acquaintances);
        near.retain(|link| entry.reaches(link.role) && world.people[link.person].died.is_none());
        // A stable sort: of two subjects a person is as close to, the first named counts.
        near.sort_by_key(|link| (link.person, link.role as usize));
        near.dedup_by_key(|link| link.person);
        let town = event.town.filter(|_| entry.reaches(Role::Town));
        let strangers = town.map_or(&[][..], |town| &around.towns[town]);
        let mut reached = Vec::with_capacity(near.len() + strangers.len());
        // A newborn has nobody's news to judge, its own birth's included. Nor what came before it:
        // an answered moment (`moments.rs`) acts between two days and is judged with the next.
        let mut tell = |person: usize, nerves: u8, role: Role, subject: Option<usize>| {
            let may_be_late = around.newborn.binary_search(&person).is_ok();
            if !may_be_late || self.lives[person].born_day < event.day as i32 {
                reached.push(Reached {
                    person,
                    role,
                    subject,
                    nerves,
                });
            }
        };
        // Both lists rise by id: the town, with those near taking their own place in it.
        let mut strangers = strangers.iter().copied().peekable();
        for link in &near {
            while let Some((person, nerves)) = strangers.next_if(|&(id, _)| id < link.person) {
                tell(person, nerves, Role::Town, None);
            }
            strangers.next_if(|&(id, _)| id == link.person);
            let nerves = self.lives[link.person].traits[4];
            tell(link.person, nerves, link.role, Some(link.subject));
        }
        for (person, nerves) in strangers {
            tell(person, nerves, Role::Town, None);
        }
        reached
    }

    /// Everyone tied to an event by name, home, blood or opinion, once for each tie.
    fn near(
        &self,
        world: &World,
        named: &[usize],
        subjects: &[usize],
        acquaintances: &[Link],
    ) -> Vec<Link> {
        let mut near = Vec::new();
        for &person in named {
            let (role, subject) = match subjects.first() {
                _ if subjects.contains(&person) => (Role::Subject, person),
                Some(&subject) => (Role::Other, subject),
                None => continue,
            };
            near.push(Link {
                person,
                role,
                subject,
            });
        }
        for &subject in subjects {
            let mut tie = |person: usize, role: Role| {
                if person != subject {
                    near.push(Link {
                        person,
                        role,
                        subject,
                    });
                }
            };
            // As it stands at the end of the day, after its weddings and guardians, and after what
            // the player ordered since the day before: a wedding is judged from the new home, and an
            // orphan's day from the one that took them in.
            for &member in &self.homes[self.lives[subject].household].members {
                tie(member, Role::Household);
            }
            let person = &world.people[subject];
            for parent in person.parents.into_iter().flatten() {
                tie(parent, Role::Kin);
            }
            for &child in &self.lives[subject].children {
                tie(child, Role::Kin);
            }
            if let Some(partner) = person.partner {
                tie(partner, Role::Kin);
            }
            let first = acquaintances.partition_point(|link| link.subject < subject);
            let theirs = acquaintances[first..].iter();
            near.extend(theirs.take_while(|link| link.subject == subject));
        }
        near
    }

    pub(super) fn opinion(&self, person: usize, of: usize) -> Option<i8> {
        self.lives[person]
            .opinions
            .iter()
            .find(|(peer, _)| *peer == of)
            .map(|&(_, opinion)| opinion)
    }
}

/// Those an event happened to.
pub(super) fn subjects<'a>(entry: &Entry, event: &'a Event) -> &'a [usize] {
    let actors = &event.actors[..];
    match entry.subject {
        Subject::Each => actors,
        Subject::First => &actors[..actors.len().min(1)],
        Subject::Last => &actors[actors.len().saturating_sub(1)..],
    }
}
