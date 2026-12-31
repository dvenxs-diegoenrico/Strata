//! What people say of the young. Anybody can be suspected, whatever their age; but nobody repeats
//! a tale about a small child, and what the one robbed says of somebody young is believed by
//! halves. From there on it goes as any other tale. Nobody spends a turn on what no listener
//! would keep.
use super::rules::minors;
use super::*;
use crate::demo_world::campaign::rumors::Hearsay;

impl Campaign {
    /// Whether this person repeats this tale: not when it is about a small child, nor when they
    /// hold it so loosely that nobody they told would keep it.
    pub(in super::super) fn worth_telling(
        &self,
        people: &[Person],
        teller: usize,
        told: Hearsay,
    ) -> bool {
        if !self.minors.on {
            return true;
        }
        let month = self.day / DAYS_PER_MONTH;
        let subject = self.tales[told.tale].subject;
        people[subject].age(month) >= minors().gossip.told_from_age
            && rumors::is_kept(rumors::left_to_listener(
                self.told_firmly(people, teller, told),
            ))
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
