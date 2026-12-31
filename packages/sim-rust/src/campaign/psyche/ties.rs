//! What makes the same event weigh more: that it comes from somebody dear, or that it is the first,
//! the highest or the hardest of its kind. How much more is in the data (`rules/weights.rs`).
use super::rules::{rules, Mark, Tuning, Weighing};
use super::*;

/// The tone of what tells that somebody was not chosen: a rise that comes from it was over them.
const PASSED_OVER: i8 = -2;

/// What somebody was to a person until the day they wronged them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tie {
    Partner,
    Parent,
    Child,
    Sibling,
    Friend,
}

impl Tie {
    pub(super) const ALL: [Self; 5] = [
        Self::Partner,
        Self::Parent,
        Self::Child,
        Self::Sibling,
        Self::Friend,
    ];

    /// Its id in the data.
    pub(super) fn key(self) -> &'static str {
        ["partner", "parent", "child", "sibling", "friend"][self as usize]
    }
}

impl Psyche {
    /// Someone's opinion of another crosses the line of a friend or of a rival today: what they
    /// were is kept until the day is judged, for the rules that move it act before that. And whoever
    /// comes to be on the far side of either is written down with those who think that of the other.
    pub(in super::super) fn note_crossing(&mut self, person: usize, peer: usize, moved: (i8, i8)) {
        if !self.on {
            return;
        }
        let tuning = &rules().appraisal;
        let (old, now) = moved;
        if tuning.is_strong(now) && !tuning.is_strong(old) {
            self.write_down(person, peer);
        }
        if (old >= tuning.friend && now < tuning.friend)
            || (old > tuning.rival && now <= tuning.rival)
        {
            self.before.entry((person, peer)).or_insert(old);
        }
    }

    fn write_down(&mut self, person: usize, peer: usize) {
        if self.minded_by.len() <= peer {
            self.minded_by.resize(peer + 1, Vec::new());
        }
        let minded_by = &mut self.minded_by[peer];
        if let Err(place) = minded_by.binary_search(&person) {
            minded_by.insert(place, person);
        }
    }

    /// Everyone who may hold somebody for a friend or a rival, by ascending id: all who do, and some
    /// who no longer do. Those are never taken out, nor are the dead: whoever asks leaves them aside.
    pub(super) fn who_minds(&self, peer: usize) -> &[usize] {
        self.minded_by.get(peer).map_or(&[], |people| people)
    }

    /// Writes down anew who minds whom, for opinions that were there before the layer, or that a
    /// test has set by hand.
    pub(super) fn note_all(&mut self, lives: &[Life]) {
        self.minded_by.clear();
        for (person, life) in lives.iter().enumerate() {
            for &(peer, opinion) in &life.opinions {
                if rules().appraisal.is_strong(opinion) {
                    self.write_down(person, peer);
                }
            }
        }
    }
}

impl Tuning {
    /// Whether an opinion makes somebody a friend or a rival.
    fn is_strong(&self, opinion: i8) -> bool {
        opinion >= self.friend || opinion <= self.rival
    }
}

impl Campaign {
    /// What `other` was to a person this morning, if they were dear. Family is, unless they thought
    /// ill of them already; and so is whoever they remember making friends with.
    pub(super) fn dear(&self, world: &World, person: usize, other: usize) -> Option<Tie> {
        let tuning = &rules().appraisal;
        let before = self.psyche.before.get(&(person, other)).copied();
        let opinion = before.or_else(|| self.opinion(person, other)).unwrap_or(0);
        if opinion <= tuning.rival && before.is_none() {
            return self.were_friends(person, other).then_some(Tie::Friend);
        }
        let parents = |id: usize| world.people[id].parents.into_iter().flatten();
        if world.people[person].partner == Some(other) {
            Some(Tie::Partner)
        } else if parents(person).any(|parent| parent == other) {
            Some(Tie::Parent)
        } else if parents(other).any(|parent| parent == person) {
            Some(Tie::Child)
        } else if parents(person).any(|parent| parents(other).any(|of| of == parent)) {
            Some(Tie::Sibling)
        } else {
            let friend = opinion >= tuning.friend || self.were_friends(person, other);
            friend.then_some(Tie::Friend)
        }
    }

    /// Whether the nearest theft an event comes from, however far back, is theirs: a friend who
    /// points at the thief is right, and so is the talk of the town that follows. A theft can have an
    /// older one behind it, of somebody who set the example, and that one is not what it is about.
    pub(super) fn had_it_coming(&self, person: usize, event: usize) -> bool {
        let next = |event: &&Event| event.cause.map(|cause| &self.events[cause]);
        std::iter::successors(Some(&self.events[event]), next)
            .skip(1)
            .find(|cause| cause.kind == EventKind::Crime)
            .is_some_and(|theft| theft.actors.first() == Some(&person))
    }

    pub(super) fn were_friends(&self, person: usize, other: usize) -> bool {
        let mut memories = self.psyche.minds[person].memories.iter();
        memories.any(|memory| {
            memory.kind == EventKind::Bond
                && memory.feeling == Feeling::Joy
                && memory.blame == Blame::Person(other)
        })
    }

    fn is_hard_for(&self, person: usize) -> bool {
        let life = &self.lives[person];
        let grief = self.psyche.minds[person].feelings[Feeling::Grief as usize];
        life.hunger >= rules().appraisal.hard_hunger
            || life.condition.is_some()
            || grief >= rules().appraisal.hard_grief
    }

    /// How someone stands when something befalls them. Before they judge it.
    pub(super) fn stood(&self, world: &World, person: usize) -> Then {
        Then {
            alone: world.people[person].partner.is_none(),
            hard: self.is_hard_for(person),
        }
    }

    /// Whether an event is that to a person: their first child, a step of their trade.
    fn is_marked(&self, person: usize, event: usize, mark: Mark) -> bool {
        let event = &self.events[event];
        let life = &self.lives[person];
        match mark {
            Mark::First => life
                .children
                .first()
                .is_some_and(|child| event.actors.last() == Some(child)),
            Mark::Hard => self.is_hard_for(person),
            Mark::Chosen => event
                .cause
                .is_some_and(|cause| self.psyche.tones.get(&cause) == Some(&PASSED_OVER)),
            // They hold the rank the event tells of: it is judged the same day.
            Mark::Rank(rank) => self.jobs.get(&person).is_some_and(|job| job.rank == rank),
        }
    }

    pub(super) fn stands_apart(
        &self,
        person: usize,
        event: usize,
        marks: &[(Mark, Weighing)],
    ) -> bool {
        let mut apart = marks.iter().filter(|(_, weighing)| weighing.apart);
        apart.any(|(mark, _)| self.is_marked(person, event, *mark))
    }

    /// What of the marks a row lists holds, all together: the percents of the feeling and of the
    /// memory, and the mark that sets it apart from the rest of its kind.
    pub(super) fn marked_weight(
        &self,
        person: usize,
        event: usize,
        marks: &[(Mark, Weighing)],
    ) -> (Weighing, u8) {
        let (mut all, mut apart) = (Weighing::PLAIN, 0);
        for (place, (mark, weighing)) in marks.iter().enumerate() {
            if self.is_marked(person, event, *mark) {
                all = all.and(*weighing);
                if weighing.apart {
                    apart = place as u8 + 1;
                }
            }
        }
        (all, apart)
    }
}

/// Whether two people are of one family: no further apart than cousins, or married to someone who is.
pub(super) fn is_family(world: &World, one: usize, other: usize) -> bool {
    let parents = |id: usize| world.people[id].parents.into_iter().flatten();
    let line = |id: usize| -> Vec<usize> {
        let up = parents(id).flat_map(|parent| std::iter::once(parent).chain(parents(parent)));
        std::iter::once(id).chain(up).collect()
    };
    let blood = |one: usize, other: usize| {
        let of = line(other);
        line(one).iter().any(|id| of.contains(id))
    };
    let partner = |id: usize| world.people[id].partner;
    blood(one, other)
        || partner(one).is_some_and(|partner| blood(partner, other))
        || partner(other).is_some_and(|partner| blood(one, partner))
}
