//! Memories: which judgements stay with a person, how they fade, what they do to their opinion of
//! others, and the wounds that open again. How they bend a character is in `character.rs`.
use super::appraise::Appraised;
use super::rules::rules;
use super::*;
use crate::campaign::people::change_opinion;

/// Why a person thinks what they do of another: what moved their opinion the most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Reason {
    peer: usize,
    event: usize,
    change: u8,
}

impl Psyche {
    /// Whether a person's opinion of another wears away this week: always with the layer off, and
    /// with it on unless they still remember something they lay at that person's door.
    pub(in super::super) fn opinion_fades(&self, person: usize, peer: usize) -> bool {
        self.minds.get(person).is_none_or(|mind| {
            let about = |memory: &Memory| memory.blame == Blame::Person(peer);
            mind.names == 0 || !mind.memories.iter().any(about)
        })
    }
}

impl Campaign {
    /// The event behind what a person thinks of another, while they have an opinion of them and it
    /// has a reason. `None` with the layer off.
    pub fn opinion_reason(&self, person: usize, peer: usize) -> Option<usize> {
        let mind = self.mind(person)?;
        self.opinion(person, peer)?;
        let reason = mind.reasons.iter().find(|reason| reason.peer == peer)?;
        Some(reason.event)
    }

    /// The weekly turn of `turn`: what they remember fades, and so do the reasons of
    /// opinions they no longer have (`change_opinion` forgets the weakest to make room).
    pub(super) fn fade_memories(&mut self, turn: &[usize]) {
        for &person in turn {
            let mind = &mut self.psyche.minds[person];
            mind.fade(self.day);
            mind.keep_reasons(&self.lives[person].opinions);
        }
    }

    /// Someone who carries a wound hears that the same has happened in their town: part of what
    /// they felt comes back. Once a day, however often the town is struck, and not on the day of the
    /// blow itself, which is still being felt.
    pub(super) fn reopen_wounds(&mut self, person: usize, event: usize) {
        let mind = &mut self.psyche.minds[person];
        let struck = &self.events[event];
        if mind.wounds & bit(struck.kind) == 0 {
            return;
        }
        let tuning = &rules().memory;
        for memory in &mut mind.memories {
            if memory.weight >= tuning.wound_from
                && memory.kind == struck.kind
                && memory.day < struck.day
                && memory.reopened != Some(self.day)
            {
                memory.reopened = Some(self.day);
                let back = u32::from(memory.weight) * tuning.wound_percent / 100;
                let felt = &mut mind.feelings[memory.feeling as usize];
                *felt = felt.saturating_add(back as u8);
            }
        }
    }

    /// Keeps a judgement strong enough to be remembered, and says how heavy the memory is when it
    /// is a new one. Another of the same kind and feeling renews the memory there is, unless one of
    /// them is laid at someone's door and the other is not, or at someone else's.
    pub(super) fn remember(&mut self, judgement: &Appraised, age: impl Fn() -> u32) -> Option<u8> {
        let tuning = &rules().memory;
        let more = u32::from(judgement.amount) * tuning.again_percent / 100;
        if more == 0 && judgement.amount < tuning.keep_from {
            // Most of a town's news: too little to renew a memory or to be one.
            return None;
        }
        let mind = &mut self.psyche.minds[judgement.person];
        let memories = &mut mind.memories;
        let kind = self.events[judgement.event].kind;
        if let Some(memory) = memories.iter_mut().find(|memory| {
            memory.kind == kind
                && memory.feeling == judgement.feeling
                && named(memory.blame) == named(judgement.blame)
        }) {
            memory.weight = memory.weight.saturating_add(more as u8);
            memory.formative |=
                age() < tuning.formative_before && memory.weight >= tuning.formative_from;
            mind.tally();
            return None;
        }
        let weight = judgement.amount;
        if weight < tuning.keep_from {
            return None;
        }
        if memories.len() >= tuning.most {
            let faint = (0..memories.len())
                .filter(|&i| !memories[i].formative)
                .min_by_key(|&i| memories[i].weight)?;
            if memories[faint].weight >= weight {
                return None;
            }
            memories.remove(faint);
        }
        memories.push(Memory {
            event: judgement.event,
            day: self.events[judgement.event].day,
            feeling: judgement.feeling,
            weight,
            blame: judgement.blame,
            formative: age() < tuning.formative_before && weight >= tuning.formative_from,
            kind,
            reopened: None,
        });
        mind.tally();
        Some(weight)
    }

    /// Whoever is blamed or thanked by name is thought the worse or the better of.
    pub(super) fn hold_to_account(&mut self, judgement: &Appraised, thanks: bool) {
        let Blame::Person(peer) = judgement.blame else {
            return;
        };
        // An opinion goes no further than 100, and so no single change.
        let change = (judgement.amount / rules().memory.opinion_per).min(100);
        if change == 0 {
            return;
        }
        let opinions = &mut self.lives[judgement.person].opinions;
        let signed = if thanks {
            change as i8
        } else {
            -(change as i8)
        };
        let mind = &mut self.psyche.minds[judgement.person];
        // Before the change: a peer forgotten since starts again without the old reason.
        mind.keep_reasons(opinions);
        change_opinion(opinions, peer, signed);
        mind.keep_reasons(opinions);
        let reason = Reason {
            peer,
            event: judgement.event,
            change,
        };
        match mind.reasons.iter_mut().find(|known| known.peer == peer) {
            Some(known) if known.change < change => *known = reason,
            Some(_) => {}
            None => mind.reasons.push(reason),
        }
    }
}

impl Mind {
    /// A week goes by. Counted from the day of each memory, so its weekly turns fall one in each
    /// week it has lasted.
    fn fade(&mut self, day: u32) {
        let every = rules().memory.fade_weeks;
        self.memories.retain_mut(|memory| {
            let weeks = (day - memory.day) / DAYS_PER_WEEK;
            if !memory.formative && weeks > 0 && weeks.is_multiple_of(every) {
                memory.weight = memory.weight.saturating_sub(1);
            }
            memory.weight > 0
        });
        self.tally();
    }

    /// Notes anew what `wounds` and `names` say of the memories. After every change to them.
    pub(super) fn tally(&mut self) {
        let from = rules().memory.wound_from;
        let (mut wounds, mut names) = (0, 0);
        for memory in &self.memories {
            if memory.weight >= from {
                wounds |= bit(memory.kind);
            }
            names += u8::from(named(memory.blame).is_some());
        }
        (self.wounds, self.names) = (wounds, names);
    }

    fn keep_reasons(&mut self, opinions: &[(usize, i8)]) {
        self.reasons
            .retain(|reason| opinions.iter().any(|&(peer, _)| peer == reason.peer));
    }
}

/// The place of a kind of event in `Mind::wounds`.
pub(super) fn bit(kind: EventKind) -> u128 {
    // `Feeling` is the last kind.
    const { assert!((EventKind::Feeling as u32) < u128::BITS) };
    1 << kind as u32
}

/// The person someone holds answerable, if it is one.
fn named(blame: Blame) -> Option<usize> {
    match blame {
        Blame::Person(peer) => Some(peer),
        _ => None,
    }
}
