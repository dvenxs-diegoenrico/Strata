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
}

/// What someone is to a subject.
#[derive(Clone, Copy)]
pub(super) struct Link {
    person: usize,
    role: Role,
    subject: usize,
}

impl Campaign {
    /// The friends and rivals of whoever these events happened to, by subject. Opinions are held
    /// by those who have them, so one look at everyone serves a whole day.
    pub(super) fn acquaintances(&self, world: &World, events: Range<usize>) -> Vec<Link> {
        let mut subjects: Vec<usize> = events
            .filter_map(|event| Some((self.entry(event)?, event)))
            .filter(|(entry, _)| entry.reaches(Role::Friend) || entry.reaches(Role::Rival))
            .flat_map(|(entry, event)| subjects(entry, &self.events[event]))
            .copied()
            .collect();
        if subjects.is_empty() {
            return Vec::new();
        }
        subjects.sort_unstable();
        subjects.dedup();
        let tuning = &rules().appraisal;
        let mut links = Vec::new();
        for &person in &world.living {
            for &(subject, opinion) in &self.lives[person].opinions {
                let role = if opinion >= tuning.friend {
                    Role::Friend
                } else if opinion <= tuning.rival {
                    Role::Rival
                } else {
                    continue;
                };
                if subjects.binary_search(&subject).is_ok() {
                    links.push(Link {
                        person,
                        role,
                        subject,
                    });
                }
            }
        }
        links.sort_by_key(|link| link.subject);
        links
    }

    /// The living an event reaches, each once and by ascending id.
    pub(super) fn reached(
        &self,
        world: &World,
        entry: &Entry,
        event: usize,
        acquaintances: &[Link],
    ) -> Vec<Reached> {
        let event = &self.events[event];
        let mut near = self.near(world, event, subjects(entry, event), acquaintances);
        near.retain(|link| entry.reaches(link.role) && world.people[link.person].died.is_none());
        // A stable sort: of two subjects a person is as close to, the first named counts.
        near.sort_by_key(|link| (link.person, link.role as usize));
        near.dedup_by_key(|link| link.person);
        let mut reached: Vec<Reached> = near
            .iter()
            .map(|link| Reached {
                person: link.person,
                role: link.role,
                subject: Some(link.subject),
            })
            .collect();
        if entry.reaches(Role::Town) {
            let strangers = world.living.iter().copied().filter(|&person| {
                event.town == Some(world.people[person].town)
                    && near
                        .binary_search_by_key(&person, |link| link.person)
                        .is_err()
            });
            reached.extend(strangers.map(|person| Reached {
                person,
                role: Role::Town,
                subject: None,
            }));
            reached.sort_unstable_by_key(|reached| reached.person);
        }
        // A newborn has nobody's news to judge, its own birth's included. Nor what came before it:
        // an answered moment (`moments.rs`) acts between two days and is judged with the next.
        reached.retain(|reached| self.lives[reached.person].born_day < event.day as i32);
        reached
    }

    /// Everyone tied to an event by name, home, blood or opinion, once for each tie.
    fn near(
        &self,
        world: &World,
        event: &Event,
        subjects: &[usize],
        acquaintances: &[Link],
    ) -> Vec<Link> {
        let mut near = Vec::new();
        for &person in &event.actors {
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
            // As it stands at the end of the day, after its weddings and guardians: a wedding is
            // judged from the new home, and an orphan's day from the one that took them in.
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
fn subjects<'a>(entry: &Entry, event: &'a Event) -> &'a [usize] {
    let actors = &event.actors[..];
    match entry.subject {
        Subject::Each => actors,
        Subject::First => &actors[..actors.len().min(1)],
        Subject::Last => &actors[actors.len().saturating_sub(1)..],
    }
}
