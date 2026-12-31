//! How used people are to each kind of event.
use super::reach::Role;
use super::rules::{Entry, Wears, MOST_KINDS, USED};
use super::*;

impl Mind {
    /// One more of a kind of event in a role; says how many that makes. What is never remembered
    /// is always the first.
    pub(super) fn grow_used(&mut self, entry: &Entry, role: Role) -> u8 {
        match entry.wears {
            Wears::Kind(kind) | Wears::Whole(kind) => self.habits.once_more(slot(kind, role)),
            Wears::Day | Wears::Never => 1,
        }
    }
}

impl Campaign {
    /// How many times it came before, for how much of a blow is left.
    pub(super) fn times_before(
        &self,
        person: usize,
        entry: &Entry,
        role: Role,
        event: usize,
    ) -> u32 {
        match entry.wears {
            Wears::Kind(kind) => self.psyche.minds[person]
                .habits
                .times(slot(kind, role))
                .into(),
            Wears::Day => self.psyche.days.get(&event).map_or(0, |day| day.before),
            Wears::Whole(_) | Wears::Never => 0,
        }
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

fn slot(kind: usize, role: Role) -> usize {
    role as usize * MOST_KINDS + kind
}
