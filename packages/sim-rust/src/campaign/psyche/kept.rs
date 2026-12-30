//! What somebody remembers, with the two counts that let most people be passed over without a look
//! at it. A memory only changes inside `Memories::change`, which counts them anew: outside the tests
//! there is no other way to one that can be written.
use super::memory::{bit, named};
use super::rules::rules;
use super::*;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Memories {
    list: Vec<Memory>,
    /// The kinds of those that are wounds, a bit for each `EventKind`.
    wounds: u128,
    /// How many name someone.
    names: u8,
}

impl std::ops::Deref for Memories {
    type Target = Vec<Memory>;

    fn deref(&self) -> &Vec<Memory> {
        &self.list
    }
}

impl Memories {
    pub(super) fn change<T>(&mut self, change: impl FnOnce(&mut Vec<Memory>) -> T) -> T {
        let made = change(&mut self.list);
        self.count();
        made
    }

    fn count(&mut self) {
        let from = rules().memory.wound_from;
        (self.wounds, self.names) = (0, 0);
        for memory in &self.list {
            if memory.is_wound(from) {
                self.wounds |= bit(memory.kind);
            }
            let who = memory.sworn.or(named(memory.blame));
            self.names += u8::from(who.is_some());
        }
    }

    /// Whether one of this kind may hurt again.
    pub(super) fn is_wounded_by(&self, kind: EventKind) -> bool {
        self.wounds & bit(kind) != 0
    }

    pub(super) fn name_someone(&self) -> bool {
        self.names > 0
    }

    #[cfg(test)]
    pub(super) fn counts(&self) -> (u128, u8) {
        (self.wounds, self.names)
    }
}

/// The tests set a mind as they need it, and count it with `Mind::tally`.
#[cfg(test)]
impl std::ops::DerefMut for Memories {
    fn deref_mut(&mut self) -> &mut Vec<Memory> {
        &mut self.list
    }
}

#[cfg(test)]
impl From<Vec<Memory>> for Memories {
    fn from(list: Vec<Memory>) -> Self {
        let mut memories = Self {
            list,
            ..Self::default()
        };
        memories.count();
        memories
    }
}

#[cfg(test)]
impl Mind {
    pub(super) fn tally(&mut self) {
        self.memories.count();
    }
}

#[cfg(test)]
impl FromIterator<Memory> for Memories {
    fn from_iter<I: IntoIterator<Item = Memory>>(memories: I) -> Self {
        Vec::from_iter(memories).into()
    }
}
