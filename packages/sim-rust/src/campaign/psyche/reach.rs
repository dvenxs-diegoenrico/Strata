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
    /// Whoever shares a home and a life with the subject.
    Partner,
    Household,
    /// Parents and children of the subject, and a partner under another roof.
    Kin,
    Friend,
    Rival,
    Town,
}

impl Role {
    pub(super) const ALL: [Self; 8] = [
        Self::Subject,
        Self::Other,
        Self::Partner,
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
            Self::Subject | Self::Other | Self::Partner | Self::Household | Self::Kin
        )
    }

    /// Its id in the data.
    pub(super) fn key(self) -> &'static str {
        [
            "subject",
            "other",
            "partner",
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
}

/// What someone is to a subject.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Link {
    pub(super) person: usize,
    role: Role,
    subject: usize,
}

/// What the end of a day asks about everyone, looked up once.
pub(super) struct Neighbourhood {
    /// By subject, and those of each by ascending id. The dead too.
    pub(super) acquaintances: Vec<Link>,
    /// Those whose weekly turn is today.
    pub(super) turn: Vec<usize>,
}

impl Campaign {
    /// One look at everyone serves a whole day. The friends and rivals of whoever these events
    /// happened to are among those written down as they came to be (`Psyche::who_minds`).
    pub(super) fn neighbourhood(&self, world: &World, events: Range<usize>) -> Neighbourhood {
        let weekday = self.day % DAYS_PER_WEEK;
        let turn = world.living.iter().copied();
        let mut around = Neighbourhood {
            acquaintances: Vec::new(),
            turn: turn
                .filter(|&person| self.lives[person].offset == weekday)
                .collect(),
        };
        for subject in self.with_friends_to_hear(events) {
            for &person in self.psyche.who_minds(subject) {
                around.acquaintances.extend(self.link(person, subject));
            }
        }
        around
    }

    /// The same by asking everyone what they think: for opinions that a test has set by hand.
    #[cfg(test)]
    pub(super) fn neighbourhood_asked(&self, world: &World, events: Range<usize>) -> Neighbourhood {
        let mut around = self.neighbourhood(world, 0..0);
        for subject in self.with_friends_to_hear(events) {
            let everyone = world.living.iter();
            let links = everyone.filter_map(|&person| self.link(person, subject));
            around.acquaintances.extend(links);
        }
        around
    }

    /// What somebody is to another by what they think of them, if it is a friend or a rival.
    fn link(&self, person: usize, subject: usize) -> Option<Link> {
        let tuning = &rules().appraisal;
        let role = match self.opinion(person, subject)? {
            opinion if opinion >= tuning.friend => Role::Friend,
            opinion if opinion <= tuning.rival => Role::Rival,
            _ => return None,
        };
        Some(Link {
            person,
            role,
            subject,
        })
    }

    /// Those whose friends or rivals have something to make of these events, by ascending id.
    fn with_friends_to_hear(&self, events: Range<usize>) -> Vec<usize> {
        let mut subjects: Vec<usize> = events
            .filter_map(|event| Some((self.entry(event)?, event)))
            .filter(|(entry, _)| entry.reaches(Role::Friend) || entry.reaches(Role::Rival))
            .flat_map(|(entry, event)| subjects(entry, &self.events[event]))
            .copied()
            .collect();
        subjects.sort_unstable();
        subjects.dedup();
        subjects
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
            Some((people, others)) => ([&people[..], others].concat(), &people[..]),
            None => (event.actors.clone(), subjects(entry, event)),
        };
        let mut near = self.near(world, &named, subjects, &around.acquaintances);
        near.retain(|link| entry.reaches(link.role) && world.people[link.person].died.is_none());
        if entry.spares_named {
            // Before that role is dropped for having no row, their tie would be all that is left.
            near.retain(|link| {
                matches!(link.role, Role::Subject | Role::Other) || !named.contains(&link.person)
            });
        }
        // A stable sort: of two subjects a person is as close to, the first named counts.
        near.sort_by_key(|link| (link.person, link.role as usize));
        near.dedup_by_key(|link| link.person);
        let town = event.town.filter(|_| entry.reaches(Role::Town));
        let mut reached = Vec::with_capacity(near.len());
        // A newborn has nobody's news to judge, its own birth's included. Nor what came before it:
        // an answered moment (`moments.rs`) acts between two days and is judged with the next.
        let mut tell = |person: usize, role: Role, subject: Option<usize>| {
            if self.lives[person].born_day < event.day as i32 {
                reached.push(Reached {
                    person,
                    role,
                    subject,
                });
            }
        };
        // Both lists rise by id: the town, with those near taking their own place in it.
        let mut strangers = (town.iter().flat_map(|_| &world.living).copied())
            .filter(|&person| town == Some(world.people[person].town))
            .peekable();
        for link in &near {
            while let Some(person) = strangers.next_if(|&id| id < link.person) {
                tell(person, Role::Town, None);
            }
            strangers.next_if(|&id| id == link.person);
            tell(link.person, link.role, Some(link.subject));
        }
        for person in strangers {
            tell(person, Role::Town, None);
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
                // Of what befell nobody in particular, each is there for themselves.
                first => (Role::Other, first.copied().unwrap_or(person)),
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
                if self.lives[partner].household == self.lives[subject].household {
                    tie(partner, Role::Partner);
                }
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
