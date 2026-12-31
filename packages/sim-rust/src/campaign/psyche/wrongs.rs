//! The wrongs somebody carries that end in something between two people: whom they swear never to
//! forgive and whom they make their peace with, which event tells of it, and why they think what
//! they do of each other.
use super::crises::Over;
use super::memory::Reason;
use super::rules::rules;
use super::ties::is_family;
use super::*;

/// Whether an event names somebody in its text. The number that ends a name could be the start of
/// another's.
pub(super) fn says(world: &World, event: &Event, who: usize) -> bool {
    let name = world.people[who].name(who);
    let mut after = event.text.split(&name).skip(1);
    after.any(|rest| !rest.starts_with(|next: char| next.is_ascii_digit()))
}

impl Campaign {
    /// Of what they know of a wrong (the event itself, what brought it, or the suspicion that came
    /// of the theft behind it), the first that names them both, or else whoever did it. The guards'
    /// sentence does not name the robbed, and whoever reads of a vow has to find the two there.
    fn that_names(
        &self,
        world: &World,
        person: usize,
        wrong: usize,
        other: usize,
    ) -> Option<usize> {
        let tells =
            |event: &&Event| says(world, event, other) && self.known(person, event.id).is_some();
        // A name nobody saw is not learnt by following causes back (`Campaign::blame`).
        let hidden = |event: &Event| matches!(event.kind, EventKind::Crime | EventKind::Choice);
        let next = |event: &&Event| event.cause.map(|cause| &self.events[cause]);
        let chain = || {
            let steps = rules().appraisal.cause_steps;
            std::iter::successors(Some(&self.events[wrong]), next).take(1 + steps)
        };
        let theft = chain().find(|event| event.kind == EventKind::Crime);
        let talk = theft.into_iter().flat_map(|theft| {
            let week = self.events[theft.id..].iter();
            week.take_while(|event| event.day <= theft.day + DAYS_PER_WEEK)
                .filter(|event| event.kind == EventKind::Rumor && event.cause == Some(theft.id))
        });
        let told = chain().filter(|event| event.id == wrong || !hidden(event));
        let named: Vec<&Event> = told.chain(talk).filter(tells).collect();
        let both = named.iter().find(|event| says(world, event, person));
        both.or(named.first()).map(|event| event.id)
    }

    /// The heaviest wrong somebody alive did to them, while it still angers them, who it was and
    /// the event that says so. Nobody swears twice against the same one, nor against whom they
    /// cannot know it was.
    pub(super) fn resented(&self, world: &World, person: usize) -> Option<(usize, usize, usize)> {
        let mind = &self.psyche.minds[person];
        if mind.feelings[Feeling::Anger as usize] < rules().crises.felt_from {
            return None;
        }
        let whose = |memory: &Memory| match memory.blame {
            Blame::Person(other) => (world.people[other].died.is_none()
                && !mind.has_sworn(other)
                && self.known(person, memory.event).is_some())
            .then(|| Some((other, self.that_names(world, person, memory.event, other)?)))
            .flatten(),
            _ => None,
        };
        let memory = mind.outranking(self.day, |memory| whose(memory).is_some())?;
        let (other, told) = whose(&mind.memories[memory])?;
        Some((memory, other, told))
    }

    /// Of their family or their old friends alive who have done them a wrong they know of, the one
    /// they think the worst of, and that wrong: there is nothing to forgive the others.
    pub(super) fn estranged(&self, world: &World, person: usize) -> Option<Over> {
        let mind = &self.psyche.minds[person];
        let wrong = |other: usize| {
            let by_them = |memory: &Memory| {
                memory.blame == Blame::Person(other) && self.known(person, memory.event).is_some()
            };
            let memory = mind.heaviest(by_them);
            let event = memory.map(|memory| mind.memories[memory].event);
            let event = event.or_else(|| self.wronged_by(person, other))?;
            Some(Over {
                memory,
                event: self.that_names(world, person, event, other)?,
                other: Some(other),
                mourned: None,
            })
        };
        let turned = self.lives[person].opinions.iter();
        let turned = turned.filter(|&&(other, opinion)| {
            opinion < 0
                && world.people[other].died.is_none()
                && !mind.has_sworn(other)
                && (is_family(world, person, other) || self.were_friends(person, other))
        });
        let mut turned: Vec<(i8, usize)> = turned.map(|&(other, by)| (by, other)).collect();
        turned.sort_unstable();
        turned.into_iter().find_map(|(_, other)| wrong(other))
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
        let opinion = self.opinion(person, peer);
        if opinion.is_none() {
            self.psyche.stray.insert(person);
        }
        let opinion = opinion.unwrap_or(0);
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
