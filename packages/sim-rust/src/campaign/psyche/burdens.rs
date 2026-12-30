//! What somebody carries, which of it can break them, how much they can bear, and the mark that each
//! collapse leaves until years of calm give it back. What comes of it is in `crises.rs`.
use super::rules::{rules, Breaking};
use super::*;

impl Breaking {
    /// Whether it is a way for someone of this character and age to break.
    pub(super) fn suits(&self, character: &[u8; 12], age: u32) -> bool {
        let of = |side: Disposition| character[side as usize];
        let mut any = self.any.iter();
        age >= self.from_age
            && self.from.iter().all(|&(side, level)| of(side) >= level)
            && (self.any.is_empty()
                || any.any(|&(side, [from, to])| (from..=to).contains(&of(side))))
    }
}

impl Memory {
    /// Whether it has befallen them, or befallen them again, within the year.
    fn is_recent(&self, day: u32) -> bool {
        self.latest.day + DAYS_PER_YEAR > day
    }

    /// Whether it is recent and was a heavy blow by itself, however much it had piled up before. A
    /// death in their own home is, however used to them they were; unless it hardly touched them.
    fn is_fresh(&self, day: u32, heavy: u8) -> bool {
        let home = matches!(self.latest.role, Role::Partner | Role::Household);
        let from = if home && self.kind == EventKind::Death {
            rules().memory.keep_from
        } else {
            heavy
        };
        self.latest.amount >= from && self.is_recent(day)
    }

    /// What they failed at themselves: passed over, a rank, a post or a seat lost, a debt or a rent not paid,
    /// a punishment. What is said of them in the street is not.
    pub(super) fn is_failure(&self) -> bool {
        self.role == Role::Subject
            && match self.kind {
                EventKind::Career | EventKind::Politics => true,
                EventKind::Default | EventKind::Justice | EventKind::Holding => {
                    self.feeling == Feeling::Shame
                }
                _ => false,
            }
    }
}

impl Mind {
    /// The memory that weighs the most of those that hurt and still can, the oldest of two as heavy.
    /// A wedding may weigh more, and breaks nobody. After the end of a story, only a fresh blow.
    pub(super) fn heaviest_burden(&self, day: u32) -> Option<usize> {
        self.heaviest(|memory| !self.fall.ended || self.is_struck_by(memory, day))
    }

    /// Whether a memory is of a blow of this year heavy enough to break them anew: the more they have
    /// collapsed, the less it takes.
    pub(super) fn is_struck_by(&self, memory: &Memory, day: u32) -> bool {
        let crises = &rules().crises;
        let less = self.fall.worn * crises.mark.blow_percent / 100;
        let heavy = u16::from(crises.heavy_from).saturating_sub(less) as u8;
        memory.is_fresh(day, heavy.max(rules().memory.keep_from))
    }

    pub(super) fn has_fresh_blow(&self, day: u32) -> bool {
        self.heaviest(|memory| self.is_struck_by(memory, day))
            .is_some()
    }

    pub(super) fn collapses(&self) -> u8 {
        self.fall.times
    }

    /// The load they break at: more in the resilient, less in whoever has collapsed.
    pub(super) fn breaking_point(&self) -> u16 {
        let crises = &rules().crises;
        let resilience = u16::from(self.character[Disposition::Resilience as usize]);
        (crises.base + crises.per_resilience * resilience).saturating_sub(self.fall.worn)
    }

    /// The percent that what they feel weighs on them: the ordinary, until a second collapse.
    pub(super) fn sorer(&self) -> i32 {
        let mark = &rules().crises.mark;
        let beyond = self.fall.worn.saturating_sub(mark.collapse);
        100 + i32::from(beyond) * i32::from(mark.heavier) / 100
    }

    pub(super) fn is_worn(&self) -> bool {
        self.fall.worn > 0
    }

    /// Weeks without breaking give back what the collapses took, and sooner with somebody dear at home.
    pub(super) fn mend(&mut self, since: Option<u32>, dear: bool) {
        let mark = &rules().crises.mark;
        let Some(weeks) = since.map(|days| days / DAYS_PER_WEEK) else {
            return;
        };
        if self.fall.worn > 0 && weeks > 0 && weeks.is_multiple_of(mark.calm_weeks) {
            let back = if dear { mark.dear } else { mark.calm };
            let back = if self.fall.hardened {
                (back * mark.hardened / 100).max(1)
            } else {
                back
            };
            self.fall.worn = self.fall.worn.saturating_sub(back);
        }
    }

    pub(super) fn heaviest(&self, of: impl Fn(&Memory) -> bool) -> Option<usize> {
        (0..self.memories.len())
            .rev()
            .filter(|&i| {
                let memory = &self.memories[i];
                memory.is_burden() && !memory.settled && of(memory)
            })
            .max_by_key(|&i| self.memories[i].weight)
    }

    /// The heaviest of these that is still a memory of some weight, unless something heavier has
    /// befallen them within the year: a fresh loss leaves no place for less.
    pub(super) fn outranking(&self, day: u32, of: impl Fn(&Memory) -> bool) -> Option<usize> {
        let least = rules().memory.keep_from;
        let found = self.heaviest(|memory| memory.weight >= least && of(memory))?;
        let weight = self.memories[found].weight;
        let heavier = |memory: &Memory| memory.weight > weight && memory.is_recent(day);
        self.heaviest(heavier).is_none().then_some(found)
    }

    pub(super) fn has_sworn(&self, against: usize) -> bool {
        let mut memories = self.memories.iter();
        memories.any(|memory| memory.sworn == Some(against))
    }

    /// These burdens weigh no more, though they stay remembered.
    pub(super) fn settle(&mut self, of: impl Fn(&Memory) -> bool) {
        self.memories.change(|memories| {
            for memory in memories {
                memory.settled |= memory.is_burden() && of(memory);
            }
        });
    }
}
