//! The words of the page of a mind (`view.rs`): whom or what a feeling is about, what someone
//! remembers of an event, no more than they know, and the page a line at a time. They are in the
//! data (`rules/sight.rs`).
use super::about::{named, with};
use super::rules::{rules, Lines};
use super::view::{sight, Again};
use super::*;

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
            told.push(self.grief_told(world, person, line, words));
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
    fn grief_told(&self, world: &World, person: usize, line: &MourningLine, words: &Lines) -> Told {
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
}
