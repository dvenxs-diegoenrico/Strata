//! The page of a mind: what someone feels and about whom, how much they carry, what they are like
//! and what made them so, what pulls them apart and what they remember. Made when it is asked for,
//! from the state and the chronicle, for anyone who ever lived; it changes nothing and no rule
//! reads it. What it shows and its words are in the data (`rules/sight.rs`).
use super::character::{names, plasticity, pulls, Lesson};
use super::reach::Role;
use super::rules::{rules, About, Level, Sight};
use super::*;

/// How heavy what someone carries is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Load {
    Low,
    Mid,
    High,
}

impl Load {
    pub fn name(self) -> &'static str {
        &sight().loads[self as usize]
    }
}

impl Coping {
    /// What they are doing: «rezando».
    pub fn name(self) -> &'static str {
        &sight().coping[self as usize]
    }
}

impl Crisis {
    /// «derrumbe».
    pub fn name(self) -> &'static str {
        &sight().crises[self as usize]
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeelingLine {
    pub feeling: Feeling,
    pub level: u8,
    /// «por Mina L3», «contra quien gobierna»: from the heaviest memory of the feeling. Empty when
    /// nothing they remember is behind it.
    pub about: String,
    /// None, too, when what the chronicle says of it is more than they know.
    pub event: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemoryLine {
    pub text: String,
    /// From 1, as the chronicle counts them.
    pub year: u32,
    pub formative: bool,
    /// None when what the chronicle says of it is more than they know.
    pub event: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MindView {
    /// The strongest first.
    pub feelings: Vec<FeelingLine>,
    pub load: Load,
    /// While the load is not low.
    pub coping: Option<Coping>,
    /// What stands out, the most marked first; true when it is high.
    pub character: Vec<(Disposition, bool)>,
    /// How far they are from who they were born, the furthest first, and of what they remember what
    /// pushed that way the most, if they may know it.
    pub changes: Vec<(Disposition, i16, Option<usize>)>,
    /// Two things that pull them apart; true when the first is winning.
    pub pull: Option<(&'static str, &'static str, bool)>,
    /// The heaviest first.
    pub memories: Vec<MemoryLine>,
}

fn sight() -> &'static Sight {
    &rules().view
}

impl Campaign {
    /// The page of anyone who ever lived, as they are or as they died; `None` with the layer off
    /// and for nobody.
    pub fn mind_view(&self, world: &World, person: usize) -> Option<MindView> {
        let (mind, sight) = (self.mind(person)?, sight());
        world.try_person(person)?;
        let load = match mind.stress {
            stress if stress < sight.load[0] => Load::Low,
            stress if stress < sight.load[1] => Load::Mid,
            _ => Load::High,
        };
        let mut felt: Vec<(Feeling, u8)> = Feeling::ALL.into_iter().zip(mind.feelings).collect();
        felt.retain(|&(_, level)| level >= sight.feel_from);
        felt.sort_by_key(|&(_, level)| std::cmp::Reverse(level));
        felt.truncate(sight.most);
        let feelings = felt.into_iter().map(|(feeling, level)| {
            let memory = mind.heaviest_of(feeling);
            FeelingLine {
                feeling,
                level,
                about: memory.map_or(String::new(), |memory| self.about(world, person, memory)),
                event: memory.and_then(|memory| self.known(person, memory.event)),
            }
        });
        let of = |side: Disposition| i16::from(mind.character[side as usize]);
        let mut character: Vec<Disposition> = Disposition::ALL.into();
        character.retain(|&side| (of(side) - 128).unsigned_abs() >= sight.trait_from.into());
        character.sort_by_key(|&side| -(of(side) - 128).abs());
        let mut changes: Vec<(Disposition, i16)> = Disposition::ALL
            .map(|side| (side, of(side) - i16::from(mind.born[side as usize])))
            .into();
        changes.retain(|(_, by)| by.unsigned_abs() >= sight.change_from.into());
        changes.sort_by_key(|(_, by)| -by.abs());
        let mut memories: Vec<&Memory> = mind.memories.iter().collect();
        memories.sort_by_key(|memory| std::cmp::Reverse(memory.weight));
        Some(MindView {
            feelings: feelings.collect(),
            load,
            coping: mind.coping.filter(|_| load != Load::Low),
            character: character
                .iter()
                .map(|&side| (side, of(side) > 128))
                .collect(),
            changes: changes
                .into_iter()
                .map(|(side, by)| {
                    let pushed = self.pushed(world, person, side, by > 0);
                    (side, by, pushed.and_then(|event| self.known(person, event)))
                })
                .collect(),
            pull: mind.torn(),
            memories: memories
                .into_iter()
                .map(|memory| MemoryLine {
                    text: self.recalled(person, memory.event),
                    year: self.year_of(memory.event),
                    formative: memory.formative,
                    event: self.known(person, memory.event),
                })
                .collect(),
        })
    }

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
        let dated = |line: &str, year: u32, text: &str| {
            line.replace("{año}", &year.to_string())
                .replace("{suceso}", text)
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
                    self.year_of(event),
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
            let line = if memory.formative {
                &words.for_life
            } else {
                &words.memory
            };
            lines.push(dated(line, memory.year, &memory.text));
        }
        Some(lines)
    }

    /// Whom or what a memory's feeling is about.
    fn about(&self, world: &World, person: usize, memory: &Memory) -> String {
        let blamed = sight().blamed[memory.feeling as usize].iter();
        let named = |id: usize| world.try_person(id).map(|someone| someone.name(id));
        if let Some((_, words)) = blamed.clone().find(|&&(who, _)| names(who, memory.blame)) {
            return match memory.blame {
                Blame::Person(peer) => fill(words, [named(peer), None]),
                _ => words.clone(),
            };
        }
        let Some(about) = about(memory.kind) else {
            return String::new();
        };
        let actors = self
            .event(memory.event)
            .map_or(&[][..], |event| &event.actors);
        let own = actors.contains(&person);
        let mut words = match &about.other {
            Some(other) if !own => other,
            _ => &about.own,
        };
        match (&about.fault, &about.glad) {
            (Some(fault), _) if memory.blame == Blame::Myself => words = fault,
            (_, Some(glad)) if memory.feeling == Feeling::Joy && !own => words = glad,
            _ => {}
        }
        let mut others = actors.iter().copied().filter(|&id| id != person);
        let first = others.next();
        fill(
            words,
            [first, others.next_back().or(first)].map(|id| named(id?)),
        )
    }

    /// What someone remembers of an event whose telling says more than they know (who robbed them);
    /// `None` when they know it all.
    fn unseen(person: usize, event: &Event) -> Option<&'static str> {
        let words = about(event.kind)?.unseen.as_deref();
        words.filter(|_| event.actors.first() != Some(&person))
    }

    /// The event, if this person may read all that the chronicle says of it.
    fn known(&self, person: usize, event: usize) -> Option<usize> {
        let told = self.event(event)?;
        Self::unseen(person, told).is_none().then_some(event)
    }

    /// What someone remembers of an event: what the chronicle says, or as much as they know.
    fn recalled(&self, person: usize, event: usize) -> String {
        let Some(event) = self.event(event) else {
            return String::new();
        };
        match Self::unseen(person, event) {
            Some(words) => words.to_owned(),
            None => event
                .text
                .strip_suffix('.')
                .unwrap_or(&event.text)
                .to_owned(),
        }
    }

    fn year_of(&self, event: usize) -> u32 {
        self.event(event)
            .map_or(0, |event| event.day / DAYS_PER_YEAR)
            + 1
    }

    /// Of what a person remembers and their last crisis, what pushed a disposition that way the
    /// most. How much each did is not kept, so it is worked out again from what it weighs today;
    /// where only the past could tell (whether a home was shared then), it is not named.
    fn pushed(&self, world: &World, person: usize, side: Disposition, up: bool) -> Option<usize> {
        let mind = self.mind(person)?;
        let born = world.try_person(person)?.born;
        let proud =
            mind.is_proud() && mind.born[Disposition::Pride as usize] >= rules().bends.proud_from;
        let remembered = mind.memories.iter().map(|memory| {
            let month = (memory.day / DAYS_PER_MONTH) as i32;
            let age = ((month - born) / 12).max(0) as u32;
            let lesson = Lesson {
                kind: memory.kind,
                feeling: memory.feeling,
                blame: memory.blame,
                close: self.was_close(world, person, memory),
                proud,
                times: 1,
                age,
            };
            let depth = i64::from(memory.weight) * i64::from(plasticity(age));
            (pulls(&lesson)[side as usize] * depth, memory.event)
        });
        // A crisis moves the character by whole points; a memory, by millionths of one.
        let broken = mind.crisis.into_iter().flat_map(|(crisis, event)| {
            let bend = rules().crises.kinds[crisis as usize].bend.iter();
            bend.filter(|(of, _)| *of == side)
                .map(move |&(_, by)| (i64::from(by) * 1_000_000, event))
        });
        remembered
            .chain(broken)
            .filter(|&(push, _)| push != 0 && (push > 0) == up)
            .max_by_key(|&(push, event)| (push.abs(), std::cmp::Reverse(event)))
            .map(|(_, event)| event)
    }

    /// Whether what a memory tells is known to have befallen a person or their closest kin.
    fn was_close(&self, world: &World, person: usize, memory: &Memory) -> bool {
        let near = [Role::Subject, Role::Other, Role::Household, Role::Kin];
        let reaches = rules().appraisals.iter().any(|entry| {
            entry.kind == memory.kind && near.into_iter().any(|role| entry.reaches(role))
        });
        let (Some(event), Some(me)) = (self.event(memory.event), world.try_person(person)) else {
            return false;
        };
        let child_of = |child: &crate::demo_world::Person, parent: usize| {
            child
                .parents
                .is_some_and(|parents| parents.contains(&parent))
        };
        reaches
            && event.actors.iter().any(|&id| {
                let kin = world.try_person(id).is_some_and(|other| {
                    child_of(me, id) || child_of(other, person) || other.partner == Some(person)
                });
                id == person || kin || me.partner == Some(id)
            })
    }
}

impl Mind {
    /// The oldest of two as heavy.
    fn heaviest_of(&self, feeling: Feeling) -> Option<&Memory> {
        let of = self
            .memories
            .iter()
            .filter(|memory| memory.feeling == feeling);
        of.rev().max_by_key(|memory| memory.weight)
    }

    /// Of the pairs whose two sides are strong, the one whose weaker side is the strongest.
    fn torn(&self) -> Option<(&'static str, &'static str, bool)> {
        let of = |level: Level| match level {
            Level::Of(side) => (side.name(), self.character[side as usize]),
            Level::Felt(feeling) => (feeling.name(), self.feelings[feeling as usize]),
        };
        let pairs = sight().pulls.iter().map(|pair| pair.map(of));
        let strong = pairs.filter(|[one, other]| one.1.min(other.1) >= sight().pull_from);
        // From the end: the first listed of two as strong.
        let [one, other] = strong.rev().max_by_key(|[one, other]| one.1.min(other.1))?;
        Some((one.0, other.0, one.1 >= other.1))
    }
}

fn about(kind: EventKind) -> Option<&'static About> {
    let mut all = sight().about.iter();
    all.find(|(of, _)| *of == kind).map(|(_, about)| about)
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
