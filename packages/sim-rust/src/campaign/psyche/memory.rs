//! Memories: which judgements stay with a person, how they fade, what they do to their opinion of
//! others, and the wounds that open again. How they bend a character is in `character.rs`.
use super::appraise::Appraised;
use super::rules::rules;
use super::*;

/// Why a person thinks what they do of another: what moved their opinion the most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Reason {
    pub(super) peer: usize,
    pub(super) event: usize,
    pub(super) change: u8,
    /// Whether it was for the worse.
    pub(super) ill: bool,
}

impl Psyche {
    /// A person's opinions wear away with the week: all of them with the layer off, and with it on
    /// those of anyone they do not still remember something they lay at the door of. Without `warm`
    /// only grudges do this week (`ties/friends.rs`).
    pub(in super::super) fn fade_opinions(
        &self,
        person: usize,
        opinions: &mut [(usize, i8)],
        warm: bool,
    ) {
        let mind = self
            .minds
            .get(person)
            .filter(|mind| mind.memories.name_someone());
        for (peer, opinion) in opinions {
            let about = |memory: &Memory| {
                memory.blame == Blame::Person(*peer) || memory.sworn == Some(*peer)
            };
            let wears = warm || *opinion < 0;
            if wears && !mind.is_some_and(|mind| mind.memories.iter().any(about)) {
                *opinion -= opinion.signum();
            }
        }
    }

    /// Forgets the reasons of the opinions a person no longer has. After every change to them, for
    /// a peer forgotten and met again starts anew.
    pub(in super::super) fn keep_reasons(&mut self, person: usize, opinions: &[(usize, i8)]) {
        if let Some(mind) = self.minds.get_mut(person) {
            mind.reasons
                .retain(|reason| opinions.iter().any(|&(peer, _)| peer == reason.peer));
        }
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

    /// The weekly turn of `turn`: what they remember fades.
    pub(super) fn fade_memories(&mut self, turn: &[usize]) {
        for &person in turn {
            self.psyche.minds[person].fade(self.day);
        }
    }

    /// Someone who carries a wound hears that the same has happened in their town: part of what
    /// they felt comes back. Not on top of what they still feel, or a town where somebody dies
    /// every month would keep its widows at the worst of their grief for years. Once a day, however
    /// often the town is struck, and not on the day of the blow itself, which is still being felt.
    pub(super) fn reopen_wounds(&mut self, person: usize, event: usize) {
        let mind = &mut self.psyche.minds[person];
        let struck = &self.events[event];
        if !mind.memories.is_wounded_by(struck.kind) {
            return;
        }
        let tuning = &rules().memory;
        let (day, feelings) = (self.day, &mut mind.feelings);
        mind.memories.change(|memories| {
            for memory in memories {
                if memory.is_wound(tuning.wound_from)
                    && memory.kind == struck.kind
                    && memory.day < struck.day
                    && memory.reopened != Some(day)
                {
                    memory.reopened = Some(day);
                    let back = u32::from(memory.weight) * tuning.wound_percent / 100;
                    let felt = &mut feelings[memory.feeling as usize];
                    *felt = (*felt).max(back as u8);
                }
            }
        });
    }

    /// Keeps a judgement strong enough to be remembered, and says what it weighs in them and whether
    /// it only renewed what they remembered. One that finds no room leaves its mark all the same the
    /// first of the `times` they live it, and from then on what a renewed memory would. Another of
    /// the same kind and feeling renews the memory there is, unless one of them is laid at someone's
    /// door and the other is not, or at someone else's, or stands apart: that is only renewed by
    /// what they were the same in. It keeps the event it began with, and the latest that was theirs
    /// to feel (`own`), not a stranger's.
    pub(super) fn remember(
        &mut self,
        judgement: &Appraised,
        (role, then, first): (Role, Then, bool),
        (own, times): (bool, u8),
        age: impl Fn() -> u32,
    ) -> Option<(u32, bool)> {
        let tuning = &rules().memory;
        let weight = judgement.weight;
        let more = u32::from(weight) * tuning.again_percent / 100;
        if more == 0 && weight < tuning.keep_from {
            // Most of a town's news: too little to renew a memory or to be one.
            return None;
        }
        // What marks a child is for life; and at any age, what the data says is.
        let for_life = |weight: u8, age: &dyn Fn() -> u32| {
            judgement.for_life.is_some_and(|from| weight >= from)
                || (weight >= tuning.formative_from && age() < tuning.formative_before)
        };
        let Event { kind, day, .. } = self.events[judgement.event];
        let latest = Latest {
            event: judgement.event,
            day,
            blame: judgement.blame,
            amount: judgement.amount,
            role,
            tone: self
                .psyche
                .tones
                .get(&judgement.event)
                .copied()
                .unwrap_or(0),
        };
        let mind = &mut self.psyche.minds[judgement.person];
        let same = mind.memories.iter().position(|memory| {
            memory.kind == kind
                && memory.feeling == judgement.feeling
                && memory.apart == judgement.apart
                && (memory.apart == 0 || memory.role == role)
                && named(memory.blame) == named(judgement.blame)
        });
        if let Some(same) = same {
            mind.memories.change(|memories| {
                let memory = &mut memories[same];
                // What they had come to terms with comes back as heavy as this, and only if this is
                // enough to be remembered by itself.
                let back = memory.settled && own && weight >= tuning.keep_from;
                memory.weight = if back {
                    weight
                } else {
                    memory.weight.saturating_add(more as u8)
                };
                memory.dear = memory.dear.or(judgement.dear);
                if own {
                    memory.latest = latest;
                    memory.settled &= !back;
                }
                memory.formative |= for_life(memory.weight, &age);
                make_room(memories);
            });
            return Some((more, true));
        }
        if weight < tuning.keep_from {
            return None;
        }
        let faint = faintest(&mind.memories);
        if mind.memories.len() >= tuning.most
            && faint.is_none_or(|i| mind.memories[i].weight >= weight)
        {
            return Some(if times > 1 {
                (more, true)
            } else {
                (weight.into(), false)
            });
        }
        let memory = Memory {
            event: judgement.event,
            day,
            feeling: judgement.feeling,
            weight,
            blame: judgement.blame,
            formative: for_life(weight, &age),
            young: age() < tuning.formative_before,
            role,
            dear: judgement.dear,
            apart: judgement.apart,
            kind,
            settled: false,
            sworn: None,
            reopened: None,
            latest,
            then,
            first,
        };
        mind.memories.change(|memories| {
            add(memories, memory);
            make_room(memories);
        });
        Some((weight.into(), false))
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
        let signed = if thanks {
            change as i8
        } else {
            -(change as i8)
        };
        self.move_opinion(judgement.person, peer, signed);
        self.give_reason(judgement.person, peer, judgement.event, signed);
    }

    /// `event` has moved what a person thinks of `peer` by `change`: the reason for it, unless
    /// something moved it more and to the side it is on.
    pub(in super::super) fn give_reason(
        &mut self,
        person: usize,
        peer: usize,
        event: usize,
        change: i8,
    ) {
        let opinion = self.opinion(person, peer).unwrap_or(0);
        // A peace does not say why they think ill of them again.
        let turned = |known: &Reason| !known.ill && change < 0 && opinion < 0;
        let reasons = &mut self.psyche.minds[person].reasons;
        let reason = Reason {
            peer,
            event,
            change: change.unsigned_abs(),
            ill: change < 0,
        };
        match reasons.iter_mut().find(|known| known.peer == peer) {
            Some(known) if known.change < reason.change || turned(known) => *known = reason,
            Some(_) => {}
            None => reasons.push(reason),
        }
    }

    /// The worst opinion there can be, for this and nothing else.
    pub(super) fn never_forgive(&mut self, person: usize, peer: usize, event: usize) {
        // From the best opinion, one step only gets half the way.
        self.move_opinion(person, peer, -100);
        self.move_opinion(person, peer, -100);
        self.give_reason(person, peer, event, i8::MIN);
    }

    /// They make their peace with somebody: this, and no longer what came between them, is why they
    /// think well of them again.
    pub(super) fn forgive(&mut self, person: usize, peer: usize, event: usize) {
        let now = self.opinion(person, peer).unwrap_or(0);
        let change = i32::from(rules().crises.peace) - i32::from(now);
        self.move_opinion(person, peer, change.clamp(0, 127) as i8);
        let reasons = &mut self.psyche.minds[person].reasons;
        reasons.retain(|reason| reason.peer != peer);
        self.give_reason(person, peer, event, change.clamp(0, 127) as i8);
    }

    /// What somebody did that moved this person's opinion of them the most, if it was for the worse.
    pub(super) fn wronged_by(&self, person: usize, peer: usize) -> Option<usize> {
        let mut reasons = self.psyche.minds[person].reasons.iter();
        let reason = reasons.find(|reason| reason.peer == peer && reason.ill)?;
        self.known(person, reason.event)
    }
}

impl Mind {
    /// Whether nothing they remember is of the kind and the feeling of what they have just judged,
    /// or it stands out among them (`Mark`).
    pub(super) fn is_first(&self, kind: EventKind, judgement: &Appraised) -> bool {
        let same = |memory: &Memory| memory.kind == kind && memory.feeling == judgement.feeling;
        (1..u8::MAX).contains(&judgement.apart) || !self.memories.iter().any(same)
    }

    /// Someone they still mourn, whose death had been pushed out, comes back to be laid at
    /// somebody's door: in the place of the faintest, and as light as a memory can be.
    pub(super) fn bring_back(&mut self, grief: &super::mourning::Grief, blame: Blame) -> usize {
        let tuning = &rules().memory;
        let memory = Memory {
            event: grief.event,
            day: grief.day,
            feeling: Feeling::Anger,
            weight: tuning.keep_from,
            blame,
            formative: false,
            young: false,
            role: grief.role,
            dear: None,
            apart: 0,
            kind: EventKind::Death,
            settled: false,
            sworn: None,
            reopened: None,
            latest: Latest {
                event: grief.event,
                day: grief.day,
                blame,
                amount: tuning.keep_from,
                role: grief.role,
                tone: 0,
            },
            then: Then::default(),
            first: false,
        };
        self.memories.change(|memories| add(memories, memory));
        self.memories.len() - 1
    }

    /// A week goes by. Counted from the day of each memory, so its weekly turns fall one in each
    /// week it has lasted.
    fn fade(&mut self, day: u32) {
        let every = rules().memory.fade_weeks;
        self.memories.change(|memories| {
            memories.retain_mut(|memory| {
                let weeks = (day - memory.day) / DAYS_PER_WEEK;
                if !memory.formative && weeks > 0 && weeks.is_multiple_of(every) {
                    memory.weight = memory.weight.saturating_sub(1);
                }
                memory.weight > 0
            });
        });
    }
}

/// The faintest of those that are not for life.
fn faintest(memories: &[Memory]) -> Option<usize> {
    let fading = (0..memories.len()).filter(|&i| !memories[i].formative);
    fading.min_by_key(|&i| memories[i].weight)
}

/// One more, in the place of the faintest when there are as many as there can be. Whoever calls has
/// seen that there is a place.
fn add(memories: &mut Vec<Memory>, memory: Memory) {
    if memories.len() >= rules().memory.most {
        memories.remove(faintest(memories).expect("there is room for it"));
    }
    memories.push(memory);
}

/// Only so many memories are for life, or a long one would have no place for what comes next: past
/// that the lightest is a memory like any other again. Not what marked them as a child, nor what
/// they have sworn, or they could swear it twice.
fn make_room(memories: &mut [Memory]) {
    let lasting = |memory: &&mut Memory| memory.formative;
    while memories.iter_mut().filter(lasting).count() > rules().memory.most_for_life {
        let grown = memories.iter_mut().filter(lasting);
        let Some(lightest) = grown
            .filter(|memory| !memory.young && memory.sworn.is_none())
            .min_by_key(|memory| memory.weight)
        else {
            return;
        };
        lightest.formative = false;
    }
}

impl Memory {
    /// Whether it is of those that hurt (`stress.burdens`).
    pub(super) fn is_burden(&self) -> bool {
        rules().stress.burdens.contains(&self.feeling)
    }

    /// Whether it hurts again when the same happens in their town.
    pub(super) fn is_wound(&self, from: u8) -> bool {
        self.weight >= from && !self.settled
    }
}

/// The place of a kind of event in `Memories::wounds`. Past the last place there is, every one of them:
/// whoever carries a wound of such a kind is asked about all, and nobody is passed over by mistake.
pub(super) fn bit(kind: EventKind) -> u128 {
    1_u128.checked_shl(kind as u32).unwrap_or(u128::MAX)
}

/// The person someone holds answerable, if it is one.
pub(super) fn named(blame: Blame) -> Option<usize> {
    match blame {
        Blame::Person(peer) => Some(peer),
        _ => None,
    }
}
