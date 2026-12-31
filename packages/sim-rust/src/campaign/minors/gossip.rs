//! What people say of the young. Anybody can be suspected, whatever their age; but nobody repeats
//! a tale about a small child, and one about somebody young is believed by halves.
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

    /// How firmly a listener takes what they are told: by halves, when it is about somebody young.
    pub(in super::super) fn told_firmly(&self, people: &[Person], told: Hearsay) -> u32 {
        let person = &people[self.tales[told.tale].subject];
        let young = person.age(self.day / DAYS_PER_MONTH) < self.full_age(person.town);
        let percent = if young {
            minors().gossip.strength_percent
        } else {
            100
        };
        u32::from(told.strength) * percent / 100
    }
}
