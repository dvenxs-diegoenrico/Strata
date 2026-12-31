//! Whom or what a feeling is about, and what someone remembers of an event: no more than they know,
//! in the words of the data (`rules/sight.rs`). The page is put together in `told.rs`.
use super::character::names;
use super::rules::About;
use super::view::sight;
use super::*;
use std::borrow::Cow;

const MOTIVE: &str = "{motivo}";

impl Campaign {
    /// The words for whom a memory's feeling is towards, when it is towards someone.
    pub(super) fn towards(memory: &Memory) -> Option<&'static str> {
        let mut blamed = sight().blamed[memory.feeling as usize].iter();
        let blamed = blamed.find(|&&(who, _)| names(who, memory.latest.blame));
        blamed.map(|(_, words)| &**words)
    }

    /// Whom a memory's feeling is towards, and why if asked; or else what it is about.
    pub(super) fn about(&self, world: &World, person: usize, memory: &Memory, why: bool) -> String {
        let Some(words) = Self::towards(memory) else {
            return self.reason(world, person, memory);
        };
        let whom = match memory.latest.blame {
            Blame::Person(peer) => fill(words, [named(world, peer), None]),
            Blame::Ruler if self.has_a_new_ruler(world, person, memory) => {
                let [now, then] = &sight().lines.former;
                words.replace(now, then)
            }
            // Words with a place for it always say why.
            _ if words.contains(MOTIVE) => {
                let why = self.reason(world, person, memory);
                return words.replace(MOTIVE, &why).trim_end().to_owned();
            }
            _ => words.to_owned(),
        };
        let reason = if why {
            self.reason(world, person, memory)
        } else {
            String::new()
        };
        if reason.is_empty() {
            return whom;
        }
        with(&sight().lines.why, &whom, &reason)
    }

    /// Whether somebody else has come to rule since: whoever does now has no part in it.
    fn has_a_new_ruler(&self, world: &World, person: usize, memory: &Memory) -> bool {
        let town = self.event(memory.latest.event).and_then(|event| event.town);
        let town = town.or_else(|| Some(world.try_person(person)?.town));
        let seat = town.and_then(|town| self.seat(town));
        seat.is_some_and(|seat| match memory.latest.ruler {
            Some(then) => seat.ruler != then,
            None => seat.since_day > memory.latest.day,
        })
    }

    /// What it was the last time.
    fn reason(&self, world: &World, person: usize, memory: &Memory) -> String {
        let about = about(memory.kind);
        let Some((about, event)) = about.zip(self.event(memory.latest.event)) else {
            return String::new();
        };
        let own = event.actors.contains(&person);
        let guilty = memory.latest.blame == Blame::Myself;
        let foiled = about.foiled.as_ref().filter(|_| self.was_foiled(event));
        let role = memory.latest.role;
        let toned = about.tones.get(&memory.latest.tone);
        let beside = toned.and_then(|toned| toned.wronged.as_ref());
        if let Some(words) = beside.filter(|_| own && role != Role::Subject) {
            return words.clone();
        }
        if let Some(words) = about.wronged.as_ref().filter(|_| role == Role::Other) {
            return words.clone();
        }
        let words = match (foiled, &about.fault, toned, &about.fact, &about.other) {
            (Some(foiled), ..) if guilty => &foiled.fault,
            (Some(foiled), ..) => &foiled.own,
            (_, Some(fault), ..) if guilty => fault,
            (.., Some(toned), _, _) if own => &toned.own,
            (.., Some(toned), _, _) => &toned.other,
            (.., Some(fact), _) if memory.feeling != Feeling::Grief => fact,
            (.., Some(other)) if !own => other,
            _ => &about.own,
        };
        let mut others = event.actors.iter().copied().filter(|&id| id != person);
        let first = others.next();
        let names = [first, others.next_back().or(first)];
        fill(words, names.map(|id| named(world, id?)))
    }

    /// What someone remembers of an event whose telling says more than they know (who robbed them);
    /// `None` when they know it all. Of a child's case that goes by its file, theft and steps alike.
    fn unseen(&self, person: usize, event: &Event) -> Option<&'static str> {
        if let Some(theft) = self.case_of(event.id) {
            let hidden = !self.may_know(person, event.id);
            return hidden.then(|| self.unseen_case(person, theft, event.id))?;
        }
        let words = about(event.kind)?.unseen.as_deref();
        words.filter(|_| event.actors.first() != Some(&person) && !self.was_foiled(event))
    }

    /// The words for an event of a child's case for whoever may not know of it: only who lives in the
    /// home robbed is told that theirs was, and a step is never told as another robbery.
    fn unseen_case(&self, person: usize, theft: usize, event: usize) -> Option<&'static str> {
        let home = |id: usize| Some(self.life(id)?.household);
        let robbed = home(person) == home(self.case_file(theft)?.owner);
        let words = about(EventKind::Crime)?;
        let case = words.unseen_case.as_ref()?;
        match (event == theft, robbed) {
            (true, true) => words.unseen.as_deref(),
            (true, false) => Some(&case.elsewhere),
            (false, true) => Some(&case.step),
            (false, false) => Some(&case.step_elsewhere),
        }
    }

    /// The event, if this person may read all that the chronicle says of it.
    pub fn known(&self, person: usize, event: usize) -> Option<usize> {
        let told = self.event(event)?;
        self.unseen(person, told).is_none().then_some(event)
    }

    /// What someone remembers of an event: what the chronicle says, or as much as they know, and
    /// without the noughts and ones of its sums.
    pub(in super::super) fn recalled(&self, person: usize, event: usize) -> String {
        let Some(event) = self.event(event) else {
            return String::new();
        };
        match self.unseen(person, event) {
            Some(words) => words.to_owned(),
            None => {
                let text = Self::reworded(event);
                text.strip_suffix('.').unwrap_or(&text).to_owned()
            }
        }
    }

    /// What the chronicle says of an event to whoever reads it on their own page: its text, but of a
    /// child's case they may not know no more than `unseen` says. An adult's theft is told whole,
    /// as it always was.
    pub fn told_to<'a>(&self, person: usize, event: &'a Event) -> Cow<'a, str> {
        match self.unseen(person, event) {
            Some(words) if !self.may_know(person, event.id) => format!("{words}.").into(),
            _ => Cow::Borrowed(&event.text),
        }
    }

    /// What the chronicle says of an event, as a page says it: without the noughts and ones of its
    /// sums.
    pub fn reworded(event: &Event) -> String {
        let said = |text: String, (from, to): &(String, String)| text.replace(from, to);
        sight().reworded.iter().fold(event.text.clone(), said)
    }

    /// The event behind what someone thinks of another, no more than they know of it, and its year.
    pub fn reason_told(&self, of: usize, about: usize) -> Option<(String, u32)> {
        let event = self.opinion_reason(of, about)?;
        let text = self.recalled(of, event);
        (!text.is_empty()).then(|| (text, self.year_of(event)))
    }

    /// Who did what a memory tells and what they were to whoever remembers it, if they were dear.
    pub(super) fn betrayed(&self, world: &World, memory: &Memory) -> String {
        let (Some(tie), Blame::Person(peer)) = (memory.dear, memory.blame) else {
            return String::new();
        };
        let female = world.try_person(peer).is_some_and(|person| person.female);
        let words = &sight().ties[tie as usize][usize::from(female)];
        let line = sight().lines.betrayed.replace("{lazo}", words);
        fill(&line, [named(world, peer), None])
    }

    pub(super) fn year_of(&self, event: usize) -> u32 {
        self.event(event)
            .map_or(0, |event| event.day / DAYS_PER_YEAR)
            + 1
    }
}

/// Words with something said and its reason, or its year, in place.
pub(super) fn with(words: &str, text: &str, note: &str) -> String {
    let said = words.replace("{motivo}", note).replace("{cuando}", note);
    said.replace("{texto}", text)
}

pub(super) fn about(kind: EventKind) -> Option<&'static About> {
    let mut all = sight().about.iter();
    all.find(|(of, _)| *of == kind).map(|(_, about)| about)
}

pub(super) fn named(world: &World, id: usize) -> Option<String> {
    world.try_person(id).map(|someone| someone.name(id))
}

/// Words with their names in place; nothing when one is missing.
fn fill(words: &str, names: [Option<String>; 2]) -> String {
    let mut said = words.to_owned();
    for (gap, name) in ["{nombre}", "{otro}"].into_iter().zip(names) {
        if said.contains(gap) {
            let Some(name) = name else {
                return String::new();
            };
            said = said.replace(gap, &name);
        }
    }
    said
}
