//! The page of a mind: what someone feels and about whom, how much they carry, what they are like
//! and what made them so, what pulls them apart and what they remember. Made when it is asked for,
//! from the state and the chronicle, for anyone who ever lived; it changes nothing and no rule
//! reads it. What it shows and its words are in the data (`rules/sight.rs`); how they are put
//! together is in `told.rs`.
use super::anniversary::left;
use super::character::{plasticity, pulls, Lesson};
use super::rules::{rules, Level, Sight};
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

impl Feeling {
    /// Whether it makes what someone carries lighter.
    pub fn lifts(self) -> bool {
        rules().stress.reliefs.contains(&self)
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
    /// «por Mina L3», «contra quien gobierna», from the last time of what is behind it; and why,
    /// when it is great or they feel another thing towards the same one. When nothing they remember is, that a
    /// great one has built up, and nothing of a slight one.
    pub about: String,
    /// None, too, when what the chronicle says of it is more than they know.
    pub event: Option<usize>,
}

/// To whom what someone remembers came back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Again {
    /// To them, or to nobody in particular.
    Own,
    Family,
    Friend,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemoryLine {
    pub text: String,
    /// Who did it to them, when it was somebody dear: «Greta L3 era su amiga». Empty otherwise.
    pub betrayed: String,
    /// From 1, as the chronicle counts them.
    pub year: u32,
    /// The year it last came back, if it was another and they remember the first; and to whom.
    pub again: Option<(u32, Again)>,
    pub formative: bool,
    /// They were too young to remember it, though it marked them.
    pub early: bool,
    /// None when what the chronicle says of it is more than they know.
    pub event: Option<usize>,
}

/// Whom they mourn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MourningLine {
    pub dead: usize,
    /// Whole years since.
    pub years: u32,
    /// It is lifting, and what began to lift it, when it was a long one that something lifted.
    pub lifting: bool,
    pub since: Option<usize>,
    /// Nothing did but the years.
    pub by_years: bool,
    /// What it has come to, and the event that told it.
    pub extreme: Option<(Extreme, usize)>,
    /// Whom it is against, when they blame somebody and not God.
    pub guilty: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MindView {
    /// The strongest first.
    pub feelings: Vec<FeelingLine>,
    pub load: Load,
    /// While the load is not low.
    pub coping: Option<Coping>,
    /// What stands out, the most marked first; true when it is high. Nothing, nor changed nor torn,
    /// in whoever is too young to have a character.
    pub character: Vec<(Disposition, bool)>,
    /// How far they are from who they were born, the furthest first, and of what they remember what
    /// pushed that way the most, if they may know it.
    pub changes: Vec<(Disposition, i16, Option<usize>)>,
    /// The loss they are in, unless they hold up.
    pub mourning: Option<MourningLine>,
    /// They can bear no more and have nobody.
    pub alone: bool,
    /// Two things that pull them apart; true when the first is winning.
    pub pull: Option<(&'static str, &'static str, bool)>,
    /// The heaviest first.
    pub memories: Vec<MemoryLine>,
}

pub(super) fn sight() -> &'static Sight {
    &rules().view
}

impl Campaign {
    /// The page of anyone who ever lived, as they are or as they died; `None` with the layer off
    /// and for nobody.
    pub fn mind_view(&self, world: &World, person: usize) -> Option<MindView> {
        let (mind, sight) = (self.mind(person)?, sight());
        let words = sight.lines(world.alive(person));
        let grown = world.try_person(person)?.age(world.month()) >= sight.character_from;
        // The page of the dead stays as they left it.
        let until = self.lives[person].died_day.unwrap_or(self.day);
        let load = match mind.stress {
            stress if stress < sight.load[0] => Load::Low,
            stress if stress < sight.load[1] => Load::Mid,
            _ => Load::High,
        };
        let mut felt: Vec<(Feeling, u8)> = Feeling::ALL.into_iter().zip(mind.feelings).collect();
        felt.retain(|&(_, level)| level >= sight.feel_from);
        felt.sort_by_key(|&(_, level)| std::cmp::Reverse(level));
        felt.truncate(sight.most);
        let sources = felt.iter().map(|&(feeling, _)| mind.source_of(feeling));
        let sources: Vec<Option<&Memory>> = sources.collect();
        let feelings = felt
            .iter()
            .zip(&sources)
            .map(|(&(feeling, level), source)| {
                // Whom it is towards says little of a great feeling, or when they feel two things
                // towards the same one.
                let towards = |memory: &Memory| Self::towards(memory).map(|_| memory.latest.blame);
                let whom = source.and_then(towards);
                let same = sources.iter().flatten().filter(|of| towards(of) == whom);
                let why = whom.is_some() && (level >= sight.built_from || same.count() > 1);
                let day = self.day_behind(person, feeling, *source, until);
                let event = day.as_ref().map(|&(_, event)| event);
                FeelingLine {
                    feeling,
                    level,
                    about: match (day, source) {
                        (Some((words, _)), _) => words,
                        (_, Some(memory)) => self.about(world, person, memory, why),
                        // Great, and nothing they remember is behind it.
                        _ if level >= sight.built_from => words.built.clone(),
                        _ => String::new(),
                    },
                    event: event
                        .or_else(|| source.and_then(|of| self.known(person, of.latest.event))),
                }
            });
        let of = |side: Disposition| i16::from(mind.character[side as usize]);
        let mut character: Vec<Disposition> = Disposition::ALL.into();
        character
            .retain(|&side| grown && (of(side) - 128).unsigned_abs() >= sight.trait_from.into());
        character.sort_by_key(|&side| -(of(side) - 128).abs());
        let mut changes: Vec<(Disposition, i16)> = Disposition::ALL
            .map(|side| (side, of(side) - i16::from(mind.born[side as usize])))
            .into();
        changes.retain(|(_, by)| grown && by.unsigned_abs() >= sight.change_from.into());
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
            mourning: mind.grief_in_course(until).map(|grief| grief.line(until)),
            alone: self.is_alone(world, person),
            pull: mind.torn().filter(|_| grown),
            memories: self.recollections(world, person, &memories),
        })
    }

    /// What they remember, a line for each thing: one event can have left two memories.
    fn recollections(&self, world: &World, person: usize, of: &[&Memory]) -> Vec<MemoryLine> {
        let mut lines: Vec<MemoryLine> = Vec::with_capacity(of.len());
        for memory in of {
            let year = self.year_of(memory.event);
            let latest = self.year_of(memory.latest.event);
            let early = age_at(world, person, memory.day) < sight().remember_from;
            let line = MemoryLine {
                text: self.recalled(person, memory.event),
                betrayed: self.betrayed(world, memory),
                year,
                again: (latest != year && !early).then_some((
                    latest,
                    match memory.latest.role {
                        Role::Partner | Role::Household | Role::Kin => Again::Family,
                        Role::Friend => Again::Friend,
                        Role::Subject | Role::Other | Role::Rival | Role::Town => Again::Own,
                    },
                )),
                formative: memory.formative,
                early,
                event: self.known(person, memory.event),
            };
            let told = |other: &&mut MemoryLine| {
                (&other.text, other.year, other.again) == (&line.text, line.year, line.again)
                    && other.betrayed == line.betrayed
            };
            match lines.iter_mut().find(told) {
                Some(told) => told.formative |= line.formative,
                None => lines.push(line),
            }
        }
        lines
    }

    /// Of what a person remembers and their last crisis, what pushed a disposition that way the
    /// most. How much each did is not kept, so it is worked out again from what it weighs today.
    pub(super) fn pushed(
        &self,
        world: &World,
        person: usize,
        side: Disposition,
        up: bool,
    ) -> Option<usize> {
        let mind = self.mind(person)?;
        let proud =
            mind.is_proud() && mind.born[Disposition::Pride as usize] >= rules().bends.proud_from;
        let remembered = mind.memories.iter().map(|memory| {
            let age = age_at(world, person, memory.day);
            let lesson = Lesson {
                kind: memory.kind,
                feeling: memory.feeling,
                blame: memory.blame,
                role: memory.role,
                proud,
                betrayed: memory.dear.is_some(),
                first: memory.first,
                times: 1,
                age,
                born: mind.born,
                then: memory.then,
                again: false,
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
}

impl Mind {
    /// The memory behind what they feel now: the one with the most left of the feeling it stirred the
    /// last time, or gave back when its wound last opened. All lose the same each week, so which one
    /// it is does not change with the days.
    fn source_of(&self, feeling: Feeling) -> Option<&Memory> {
        // From the end: the oldest of two with as much.
        let of = self
            .memories
            .iter()
            .filter(|memory| memory.feeling == feeling);
        of.rev().max_by_key(|memory| memory.left(0))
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

/// How old someone was on a day, in whole years.
fn age_at(world: &World, person: usize, day: u32) -> u32 {
    let born = world.try_person(person).map_or(0, |person| person.born);
    (((day / DAYS_PER_MONTH) as i32 - born) / 12).max(0) as u32
}

impl Memory {
    /// What is left that day of the feeling it stirred the last time or gave back (`anniversary.rs`).
    pub(super) fn left(&self, today: u32) -> i64 {
        let Latest { day, amount, .. } = self.latest;
        let left = |amount: u32, day: u32| left(self.feeling, amount, day, today);
        let back = u32::from(self.weight) * rules().memory.wound_percent / 100;
        let opened = self.reopened.map(|day| left(back, day));
        opened.unwrap_or(i64::MIN).max(left(amount.into(), day))
    }
}
