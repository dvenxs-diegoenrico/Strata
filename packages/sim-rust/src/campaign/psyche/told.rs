//! The words of the page of a mind (`view.rs`): whom or what a feeling is about, what someone
//! remembers of an event, no more than they know, and the page a line at a time. They are in the
//! data (`rules/sight.rs`).
use super::character::names;
use super::rules::{rules, About, Lines};
use super::view::{sight, Again};
use super::*;

const MOTIVE: &str = "{motivo}";

/// A part of the page. There is a line for each thing it says, but for what they feel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MindPart {
    Now,
    Load,
    Character,
    /// Whom they mourn, and that they can bear no more.
    Grief,
    Change,
    Pull,
    Memory,
    /// What marked them before they could remember it.
    Early,
}

impl MindPart {
    fn line(self, lines: &Lines) -> &str {
        match self {
            Self::Now => &lines.now,
            Self::Load => &lines.load,
            Self::Character => &lines.character,
            Self::Grief => &lines.grief,
            Self::Change => &lines.change,
            Self::Pull => &lines.pull,
            Self::Memory => &lines.memory,
            Self::Early => &lines.early,
        }
    }

    /// What its line says before anything else: «Ahora», «Recuerda», and «Al morir», «Recordaba» of
    /// the dead.
    pub fn name(self, alive: bool) -> &'static str {
        let line = self.line(sight().lines(alive));
        line.split('{')
            .next()
            .unwrap_or(line)
            .trim_end_matches([' ', ':'])
    }
}

/// One thing the page says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Told {
    pub part: MindPart,
    pub text: String,
    /// Why, or when; may be empty.
    pub note: String,
    /// What is behind it, if they may know it.
    pub event: Option<usize>,
}

impl Told {
    fn new(part: MindPart, text: impl Into<String>) -> Self {
        Self {
            part,
            text: text.into(),
            note: String::new(),
            event: None,
        }
    }

    fn whole(&self, lines: &Lines) -> String {
        match self.part {
            _ if self.note.is_empty() => self.text.clone(),
            MindPart::Memory | MindPart::Early => with(&lines.recalled, &self.text, &self.note),
            _ => with(&lines.why, &self.text, &self.note),
        }
    }
}

impl Campaign {
    /// The same page in the words of the game, a line for each thing it says.
    pub fn mind_lines(&self, world: &World, person: usize) -> Option<Vec<String>> {
        let page = self.mind_view(world, person)?;
        let told = self.mind_told(world, person, &page);
        let words = sight().lines(world.alive(person));
        let line = |part: MindPart, text: &str| part.line(words).replace("{texto}", text);
        let strength = |level: u8| {
            let mut words = sight().strengths.iter().rev();
            let word = words.find(|(from, _)| *from <= level);
            word.map_or("", |(_, word)| word)
        };
        let (now, rest): (Vec<&Told>, Vec<&Told>) =
            told.iter().partition(|said| said.part == MindPart::Now);
        let feelings = now.iter().zip(&page.feelings).map(|(said, line)| {
            let felt = format!("{} {} {}", said.text, strength(line.level), said.note);
            felt.trim_end().to_owned()
        });
        let feelings: Vec<String> = feelings.collect();
        let now = match feelings.is_empty() {
            true => now.iter().map(|said| said.whole(words)).collect(),
            false => feelings.join("; "),
        };
        let first = std::iter::once(line(MindPart::Now, &now));
        let rest = rest
            .into_iter()
            .map(|said| line(said.part, &said.whole(words)));
        Some(first.chain(rest).collect())
    }

    /// Everything a page says, in the words of the game: a thing for each feeling, in their order,
    /// or that there is none; the load; the character; and one for each change, pull and memory.
    pub fn mind_told(&self, world: &World, person: usize, page: &MindView) -> Vec<Told> {
        let Some(who) = world.try_person(person) else {
            return Vec::new();
        };
        let (sight, female) = (sight(), usize::from(who.female));
        let words = sight.lines(who.died.is_none());
        let of = |line: &str, text: &str| line.replace("{texto}", text);
        let mut told: Vec<Told> = page
            .feelings
            .iter()
            .map(|line| Told {
                note: line.about.clone(),
                event: line.event,
                ..Told::new(MindPart::Now, line.feeling.name())
            })
            .collect();
        if told.is_empty() {
            told.push(Told::new(MindPart::Now, &*words.calm));
        }
        let load = page.load.name();
        let carried = page.coping.map_or(load.to_owned(), |way| {
            of(&words.coping, way.name()).replace("{carga}", load)
        });
        told.push(Told::new(MindPart::Load, carried));
        let traits = page
            .character
            .iter()
            .map(|&(side, high)| sight.traits[side as usize][usize::from(high)][female].clone());
        let traits: Vec<String> = traits.collect();
        let character = match traits.is_empty() {
            true if who.age(world.month()) < sight.character_from => words.young.clone(),
            true => words.plain.clone(),
            false => traits.join(", "),
        };
        told.push(Told::new(MindPart::Character, character));
        let dated = |event: usize, when: &str| {
            let what = words
                .event
                .replace("{suceso}", &self.recalled(person, event));
            (
                what,
                when.replace("{año}", &self.year_of(event).to_string()),
            )
        };
        if page.alone {
            told.push(Told::new(MindPart::Grief, &*words.worst[female]));
        }
        if let Some(line) = &page.mourning {
            told.push(self.mourned(world, person, line, words));
        }
        told.extend(page.changes.iter().map(|&(side, by, event)| {
            let word = &rules().marked.words[side as usize][usize::from(by < 0)][female];
            // Said in their words, though the page may not lead to the event.
            let since = self.pushed(world, person, side, by > 0).map(|event| {
                let (what, when) = dated(event, &words.when);
                of(&words.since, &with(&words.recalled, &what, &when))
            });
            Told {
                note: since.unwrap_or_default(),
                event,
                ..Told::new(MindPart::Change, word)
            }
        }));
        if let Some((one, other, first)) = page.pull {
            let sides = words.sides.replace("{uno}", one).replace("{otro}", other);
            let sides = sides.replace("{gana}", if first { one } else { other });
            told.push(Told::new(MindPart::Pull, sides));
        }
        told.extend(page.memories.iter().map(|memory| {
            let mut when = words.when.replace("{año}", &memory.year.to_string());
            if let Some((again, whose)) = memory.again {
                let line = match whose {
                    Again::Own => &words.again,
                    Again::Family => &words.again_family,
                    Again::Friend => &words.again_friend,
                };
                let line = line.replace("{cuando}", &when);
                when = line.replace("{luego}", &again.to_string());
            }
            if memory.formative && !memory.early {
                when = words.for_life.replace("{cuando}", &when);
            }
            let part = if memory.early {
                MindPart::Early
            } else {
                MindPart::Memory
            };
            Told {
                note: when,
                event: memory.event,
                ..Told::new(
                    part,
                    words.event.replace("{suceso}", &memory.text) + &memory.betrayed,
                )
            }
        }));
        told
    }

    /// Whom they mourn and how long, with what it has come to; or what is lifting it.
    fn mourned(&self, world: &World, person: usize, line: &MourningLine, words: &Lines) -> Told {
        let text = match line.years {
            _ if line.lifting => &words.lifting,
            years => &words.mourns[years.min(2) as usize],
        };
        let text = text.replace("{otro}", &world.people[line.dead].name(line.dead));
        let event = match line.extreme {
            Some((_, told)) => Some(told),
            None => line.since,
        };
        let note = match (line.extreme, line.since) {
            (Some((extreme, _)), _) => {
                let words = match (extreme, line.guilty) {
                    (Extreme::Blame, Some(_)) => &words.extremes.guilty,
                    (Extreme::Blame, None) => &words.extremes.blame,
                    (Extreme::Toil, _) => &words.extremes.toil,
                    (Extreme::Shut, _) => &words.extremes.shut,
                };
                let guilty = line.guilty.and_then(|id| named(world, id));
                let words = words.replace("{culpable}", &guilty.unwrap_or_default());
                words.replace("{otro}", &world.people[line.dead].name(line.dead))
            }
            (None, Some(why)) => {
                let what = words.event.replace("{suceso}", &self.recalled(person, why));
                words.since.replace("{texto}", &what)
            }
            _ if line.by_years => words.by_years.clone(),
            _ => String::new(),
        };
        Told {
            note,
            event: event.and_then(|event| self.known(person, event)),
            ..Told::new(
                MindPart::Grief,
                text.replace("{n}", &line.years.to_string()),
            )
        }
    }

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
        seat.is_some_and(|seat| seat.since_day > memory.latest.day)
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
        let wronged = memory.latest.role == Role::Other;
        if let Some(words) = about.wronged.as_ref().filter(|_| wronged) {
            return words.clone();
        }
        let toned = about.tones.get(&memory.latest.tone);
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
    /// `None` when they know it all.
    fn unseen(&self, person: usize, event: &Event) -> Option<&'static str> {
        let words = about(event.kind)?.unseen.as_deref();
        words.filter(|_| event.actors.first() != Some(&person) && !self.was_foiled(event))
    }

    /// The event, if this person may read all that the chronicle says of it.
    pub fn known(&self, person: usize, event: usize) -> Option<usize> {
        let told = self.event(event)?;
        self.unseen(person, told).is_none().then_some(event)
    }

    /// What someone remembers of an event: what the chronicle says, or as much as they know, and
    /// without the noughts and ones of its sums.
    pub(super) fn recalled(&self, person: usize, event: usize) -> String {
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
fn with(words: &str, text: &str, note: &str) -> String {
    let said = words.replace("{motivo}", note).replace("{cuando}", note);
    said.replace("{texto}", text)
}

pub(super) fn about(kind: EventKind) -> Option<&'static About> {
    let mut all = sight().about.iter();
    all.find(|(of, _)| *of == kind).map(|(_, about)| about)
}

fn named(world: &World, id: usize) -> Option<String> {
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
