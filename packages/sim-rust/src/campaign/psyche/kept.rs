//! What somebody remembers, with the counts that let most people be passed over without a look
//! at it. A memory only changes here: inside `Memories::change`, which counts them anew, or by what
//! knows which counts it leaves as they were (`fade`, `reopen`). Outside the tests there is no other
//! way to one that can be written. The counts come from the list, and are neither saved nor in the
//! digest.
use super::memory::{bit, named};
use super::rules::rules;
use super::*;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Memories {
    list: Vec<Memory>,
    /// The kinds there are, a bit for each `EventKind`.
    kinds: u128,
    /// And those of the wounds.
    wounds: u128,
    /// Whom they blame or have sworn against, once for each memory that does.
    named: Vec<usize>,
    /// The days that those not for life began on, a bit for each of the days it takes one to fade.
    begun: u64,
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
        (self.kinds, self.wounds) = (0, 0);
        self.begun = 0;
        self.named.clear();
        let turn = turn();
        for memory in &self.list {
            self.kinds |= bit(memory.kind);
            if memory.is_wound(from) {
                self.wounds |= bit(memory.kind);
            }
            let blamed = named(memory.blame).filter(|&who| memory.sworn != Some(who));
            self.named.extend(memory.sworn.into_iter().chain(blamed));
            if memory.weight == 0 {
                self.begun = u64::MAX;
            } else if !memory.formative {
                self.begun |= 1_u64.checked_shl(memory.day % turn).unwrap_or(u64::MAX);
            }
        }
    }

    /// Whether this may be a week in which one of them fades: never no when one does.
    pub(super) fn may_fade(&self, day: u32) -> bool {
        let turn = turn();
        // Whole turns ago, and up to six days more.
        let begun = (0..DAYS_PER_WEEK).map(|more| (day % turn + turn - more) % turn);
        let mut is_one =
            begun.map(|day| self.begun.checked_shr(day).is_none_or(|days| days & 1 != 0));
        self.begun != 0 && is_one.any(|is_one| is_one)
    }

    /// A week goes by. Counted from the day of each memory, so its weekly turns fall one in each
    /// week it has lasted.
    pub(super) fn fade(&mut self, day: u32) {
        if !self.may_fade(day) {
            return;
        }
        let tuning = &rules().memory;
        let mut counts = true;
        self.list.retain_mut(|memory| {
            let weeks = (day - memory.day) / DAYS_PER_WEEK;
            if !memory.formative && weeks > 0 && weeks.is_multiple_of(tuning.fade_weeks) {
                let hurt = memory.is_wound(tuning.wound_from);
                memory.weight = memory.weight.saturating_sub(1);
                counts &= hurt == memory.is_wound(tuning.wound_from);
            }
            counts &= memory.weight > 0;
            memory.weight > 0
        });
        // Mostly nothing that is counted has changed.
        if !counts {
            self.count();
        }
    }

    /// Marks those that `hurts` says as open again on this day, and tells `felt` of each. No count
    /// asks when it was, so none is made anew.
    pub(super) fn reopen(
        &mut self,
        day: u32,
        hurts: impl Fn(&Memory) -> bool,
        mut felt: impl FnMut(&Memory),
    ) {
        for memory in &mut self.list {
            if memory.reopened != Some(day) && hurts(memory) {
                memory.reopened = Some(day);
                felt(memory);
            }
        }
    }

    /// Whether one of this kind may hurt again.
    pub(super) fn is_wounded_by(&self, kind: EventKind) -> bool {
        self.wounds & bit(kind) != 0
    }

    /// Whether there may be one of this kind: never no when there is.
    pub(super) fn may_have(&self, kind: EventKind) -> bool {
        self.kinds & bit(kind) != 0
    }

    /// Everyone they lay something at the door of.
    pub(super) fn named(&self) -> &[usize] {
        &self.named
    }

    #[cfg(test)]
    pub(super) fn counts(&self) -> (u128, u8) {
        (self.wounds, self.named.len() as u8)
    }
}

/// The days in which each memory not for life loses one of weight.
fn turn() -> u32 {
    rules().memory.fade_weeks * DAYS_PER_WEEK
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
