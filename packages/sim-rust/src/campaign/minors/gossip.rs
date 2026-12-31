//! What people say of the young. Anybody can be suspected, whatever their age; but nobody repeats
//! a tale about a small child, and what the one
//! robbed says of somebody young is believed by halves. Whoever passes it on adds no doubt of theirs.
use super::rules::minors;
use super::*;
use crate::demo_world::campaign::rumors::Hearsay;

impl Campaign {
    /// Whether people repeat this tale: not when it is about a small child.
    pub(in super::super) fn worth_telling(&self, people: &[Person], tale: usize) -> bool {
        let month = self.day / DAYS_PER_MONTH;
        let subject = self.tales[tale].subject;
        !self.minors.on || people[subject].age(month) >= minors().gossip.told_from_age
    }

    /// How firmly a listener takes what they are told: by halves, when the one robbed says it of
    /// somebody young. From there on it is lost at each step as any other tale.
    pub(in super::super) fn told_firmly(
        &self,
        people: &[Person],
        teller: usize,
        told: Hearsay,
    ) -> u32 {
        let firmly = u32::from(told.strength);
        if !self.minors.on {
            return firmly;
        }
        let tale = &self.tales[told.tale];
        let person = &people[tale.subject];
        let young = person.age(self.day / DAYS_PER_MONTH) < self.full_age(person.town);
        // A tale starts with whom was robbed and whom they suspect.
        let robbed = self.events[tale.event].actors.first() == Some(&teller);
        let percent = if young && robbed {
            minors().gossip.strength_percent
        } else {
            100
        };
        firmly * percent / 100
    }
}
