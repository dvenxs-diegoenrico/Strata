//! How used people are to each kind of event.
use super::reach::Role;
use super::rules::{Entry, MOST_KINDS, USED};
use super::*;

impl Mind {
    /// One more of a kind of event in a role; says how many that makes.
    pub(super) fn grow_used(&mut self, entry: &Entry, role: Role) -> u8 {
        self.habits.once_more(slot(entry, role))
    }
}

/// How often someone has judged each kind of event of the data in each role, up to `USED`: after a
/// few times nothing changes any more. Two to a byte, for every event of a town asks everyone in it.
/// Together by role, so that a town's news finds all of a person's habits of it side by side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Habits([u8; (Role::ALL.len() * MOST_KINDS).div_ceil(2)]);

impl Default for Habits {
    fn default() -> Self {
        Self([0; (Role::ALL.len() * MOST_KINDS).div_ceil(2)])
    }
}

impl Habits {
    pub(super) fn bytes(&self) -> &[u8] {
        &self.0
    }

    #[cfg(test)]
    pub(super) fn bytes_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }

    pub(super) fn times(&self, slot: usize) -> u8 {
        self.0[slot / 2] >> (slot % 2 * 4) & USED
    }

    fn once_more(&mut self, slot: usize) -> u8 {
        let times = self.times(slot);
        if times < USED {
            self.0[slot / 2] += 1 << (slot % 2 * 4);
        }
        self.times(slot)
    }
}

pub(super) fn slot(entry: &Entry, role: Role) -> usize {
    role as usize * MOST_KINDS + entry.habit
}
