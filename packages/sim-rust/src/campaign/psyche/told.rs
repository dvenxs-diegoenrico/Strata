//! The words of the page of a mind (`view.rs`): whom or what a feeling is about, what someone
//! remembers of an event, no more than they know, and the page a line at a time. They are in the
//! data (`rules/sight.rs`).
use super::character::names;
use super::rules::{rules, About};
use super::view::sight;
use super::*;

impl Campaign {
    /// The same page in the words of the game, a line for each thing it says.
    pub fn mind_lines(&self, world: &World, person: usize) -> Option<Vec<String>> {
        let page = self.mind_view(world, person)?;
        let (sight, female) = (sight(), usize::from(world.try_person(person)?.female));
        let words = &sight.lines;
        let of = |line: &str, text: &str| line.replace("{texto}", text);
        let or = |list: Vec<String>, none: &str, by: &str| match list.is_empty() {
            true => none.to_owned(),
            false => list.join(by),
        };
        let dated = |line: &str, year: &str, text: &str| {
            line.replace("{año}", year).replace("{suceso}", text)
        };
        let feelings = page.feelings.iter().map(|line| {
            let strong = sight.strengths.iter().rev();
            let strong = strong.clone().find(|(from, _)| *from <= line.level);
            let strong = strong.map_or("", |(_, word)| word);
            let said = format!("{} {strong} {}", line.feeling.name(), line.about);
            said.trim_end().to_owned()
        });
        let mut lines = vec![of(&words.now, &or(feelings.collect(), &words.calm, "; "))];
        let load = page.load.name();
        lines.push(match page.coping {
            Some(way) => {
                let carried = of(&words.coping, way.name());
                of(&words.load, &carried.replace("{carga}", load))
            }
            None => of(&words.load, load),
        });
        let traits = page
            .character
            .iter()
            .map(|&(side, high)| sight.traits[side as usize][usize::from(high)][female].clone());
        lines.push(of(
            &words.character,
            &or(traits.collect(), &words.plain, ", "),
        ));
        for &(side, by, _) in &page.changes {
            let word = &rules().marked.words[side as usize][usize::from(by < 0)][female];
            // Said in their words, though the page may not lead to the event.
            let change = match self.pushed(world, person, side, by > 0) {
                Some(event) => dated(
                    &of(&words.since, word),
                    &self.year_of(event).to_string(),
                    &self.recalled(person, event),
                ),
                None => word.clone(),
            };
            lines.push(of(&words.change, &change));
        }
        if let Some((one, other, first)) = page.pull {
            let line = words.pull.replace("{uno}", one).replace("{otro}", other);
            lines.push(line.replace("{gana}", if first { one } else { other }));
        }
        for memory in &page.memories {
            let line = match memory {
                MemoryLine { early: true, .. } => &words.early,
                MemoryLine {
                    formative: true, ..
                } => &words.for_life,
                _ => &words.memory,
            };
            let year = memory.year.to_string();
            let year = memory.again.map_or(year.clone(), |again| {
                words
                    .again
                    .replace("{año}", &year)
                    .replace("{luego}", &again.to_string())
            });
            lines.push(dated(line, &year, &memory.text));
        }
        Some(lines)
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
        let words = sight().lines.why.replace("{texto}", &whom);
        words.replace("{motivo}", &reason)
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
        let words = match (foiled, &about.fault, &about.fact, &about.other) {
            (Some(foiled), ..) if guilty => &foiled.fault,
            (Some(foiled), ..) => &foiled.own,
            (_, Some(fault), ..) if guilty => fault,
            (_, _, Some(fact), _) if memory.feeling != Feeling::Grief => fact,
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
    pub(super) fn known(&self, person: usize, event: usize) -> Option<usize> {
        let told = self.event(event)?;
        self.unseen(person, told).is_none().then_some(event)
    }

    /// What someone remembers of an event: what the chronicle says, or as much as they know.
    pub(super) fn recalled(&self, person: usize, event: usize) -> String {
        let Some(event) = self.event(event) else {
            return String::new();
        };
        match self.unseen(person, event) {
            Some(words) => words.to_owned(),
            None => event
                .text
                .strip_suffix('.')
                .unwrap_or(&event.text)
                .to_owned(),
        }
    }

    pub(super) fn year_of(&self, event: usize) -> u32 {
        self.event(event)
            .map_or(0, |event| event.day / DAYS_PER_YEAR)
            + 1
    }
}

fn about(kind: EventKind) -> Option<&'static About> {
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
