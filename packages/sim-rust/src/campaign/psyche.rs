//! The inner life of every resident (`docs/superpowers/specs/2026-12-27-psyche-design.md`):
//! character, feelings, memories and stress moved by what happens to them.
//!
//! Everyone is born with a character built from their temperament (`character.rs`), and at the end
//! of each day judges the events that reached them (`reach.rs`, `appraise.rs`), which stirs feelings;
//! some weigh more, and are remembered longer, for being the first or the highest of their kind or for
//! coming from somebody dear (`ties.rs`).
//! What weighs most is remembered (`memory.rs`), moves the opinion of whoever is blamed or thanked and
//! bends the character. On each person's weekly turn what they feel fades, weighs on them and tilts
//! what they choose to do (`stress.rs`), and whoever carries too much breaks (`crises.rs`). A marked
//! change and a crisis are told in the chronicle (`EventKind::Feeling`). What a page shows of all this is a view of
//! it (`view.rs`). The weights are in
//! `data/people/psyche.json`. No dice are rolled.
//! Switched on per game (`CampaignOptions::psyche`, layout-2 second flag word, bit 5), so earlier
//! saves replay as they did.
use super::*;

mod about;
mod anniversary;
mod appraise;
mod burdens;
mod character;
mod crises;
mod digest;
mod extremes;
mod habits;
mod kept;
mod lately;
mod memory;
mod mourning;
mod reach;
mod rules;
mod stress;
mod table;
#[cfg(test)]
mod tests;
mod ties;
mod told;
mod view;
mod worst;
mod wrongs;
use character::birth_character;
pub use crises::{Crisis, InnerNews};
pub use extremes::Extreme;
pub use kept::Memories;
pub use mourning::MourningTotals;
use reach::Role;
use rules::rules;
pub use stress::Coping;
pub(super) use stress::{laid_low, BARRED};
pub use told::{MindPart, Told};
pub use view::{Again, FeelingLine, Load, MemoryLine, MindView, MourningLine};

/// What a person is like, at 128 when ordinary. Its place in `ALL` is its place in `Mind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Disposition {
    Ambition,
    SelfEsteem,
    Discipline,
    Empathy,
    Pride,
    Trust,
    Courage,
    Devotion,
    Doubt,
    Resilience,
    Belonging,
    Honour,
}

impl Disposition {
    pub const ALL: [Self; 12] = [
        Self::Ambition,
        Self::SelfEsteem,
        Self::Discipline,
        Self::Empathy,
        Self::Pride,
        Self::Trust,
        Self::Courage,
        Self::Devotion,
        Self::Doubt,
        Self::Resilience,
        Self::Belonging,
        Self::Honour,
    ];

    /// Its id in the data.
    pub fn key(self) -> &'static str {
        [
            "ambition",
            "selfEsteem",
            "discipline",
            "empathy",
            "pride",
            "trust",
            "courage",
            "devotion",
            "doubt",
            "resilience",
            "belonging",
            "honour",
        ][self as usize]
    }

    pub fn name(self) -> &'static str {
        &rules().disposition_names[self as usize]
    }
}

/// What a person feels, at 0 when they do not. Its place in `ALL` is its place in `Mind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Feeling {
    Joy,
    Grief,
    Fear,
    Anger,
    Shame,
    Guilt,
    Envy,
    Hope,
    Gratitude,
    Loneliness,
}

impl Feeling {
    pub const ALL: [Self; 10] = [
        Self::Joy,
        Self::Grief,
        Self::Fear,
        Self::Anger,
        Self::Shame,
        Self::Guilt,
        Self::Envy,
        Self::Hope,
        Self::Gratitude,
        Self::Loneliness,
    ];

    /// Its id in the data.
    pub fn key(self) -> &'static str {
        [
            "joy",
            "grief",
            "fear",
            "anger",
            "shame",
            "guilt",
            "envy",
            "hope",
            "gratitude",
            "loneliness",
        ][self as usize]
    }

    pub fn name(self) -> &'static str {
        &rules().feeling_names[self as usize]
    }
}

/// Whom a person holds responsible for what happened to them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blame {
    Myself,
    Person(usize),
    Group,
    Ruler,
    God,
    Nobody,
}

/// An event a person carries with them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Memory {
    pub event: usize,
    pub day: u32,
    pub feeling: Feeling,
    pub weight: u8,
    pub blame: Blame,
    pub formative: bool,
    /// They were a child, and what marks a child gives way to nothing.
    young: bool,
    /// Who they were in it.
    role: Role,
    /// What whoever is blamed was to them, when it was a betrayal.
    dear: Option<ties::Tie>,
    /// Which of its kind it is when it is remembered apart from the rest; 0 for the rest.
    apart: u8,
    /// The kind of `event`.
    kind: EventKind,
    /// They have come to terms with it: remembered, it weighs no more unless it comes back.
    settled: bool,
    /// Whom they have sworn never to forgive for it.
    sworn: Option<usize>,
    /// The last day it hurt again, if it is a wound that has.
    reopened: Option<u32>,
    latest: Latest,
    then: Then,
    /// They remembered no other of the kind when it came, or it stood out among them.
    first: bool,
}

impl Memory {
    #[cfg(test)]
    pub(super) fn is_betrayal(&self) -> bool {
        self.dear.is_some()
    }
}

impl Campaign {
    /// Leaves these people with nothing felt nor remembered, and what has happened judged.
    #[cfg(test)]
    pub(super) fn psyche_forget(&mut self, people: &[usize]) {
        for &person in people {
            let mind = &mut self.psyche.minds[person];
            mind.feelings = [0; 10];
            mind.memories = Memories::default();
            self.lives[person].traits[4] = 50;
        }
        self.psyche.seen = self.events.len();
    }
}

/// How someone stood when what they remember came: it says how it bent them (`character.rs`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Then {
    /// They had no partner.
    alone: bool,
    /// They were hungry, ill or in mourning.
    hard: bool,
}

/// The last time what someone remembers befell them, which is the first when it never came back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Latest {
    event: usize,
    day: u32,
    blame: Blame,
    /// Who ruled then, when it is the ruler they blame.
    ruler: Option<usize>,
    /// How much of the feeling it stirred.
    amount: u8,
    /// Who they were in it, and whether it was good or bad news (`Psyche::tones`).
    role: Role,
    tone: i8,
}

/// One person's inner life.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mind {
    /// Character at birth and now, by `Disposition`.
    pub born: [u8; 12],
    pub character: [u8; 12],
    /// By `Feeling`.
    pub feelings: [u8; 10],
    /// From 0 to 1000.
    pub stress: u16,
    /// How they are carrying it, while it is more than they can shrug off.
    pub coping: Option<Coping>,
    /// The last time it broke them, and the event that told it.
    pub crisis: Option<(Crisis, usize)>,
    fall: crises::Fall,
    /// Weeks of rest a collapse still asks for.
    resting: u8,
    pub memories: Memories,
    /// Those close to them they have lost of late, or still mourn.
    griefs: Vec<mourning::Grief>,
    /// Since when they can bear no more and have nobody (`worst.rs`).
    alone_since: Option<u32>,
    /// Who has been with them since then.
    company: Vec<worst::Company>,
    /// The day of remembrance, or of a table, that last stirred them.
    stirred: Option<anniversary::Stirred>,
    /// What moved their opinion of others the most, for those they have one of.
    reasons: Vec<memory::Reason>,
    /// The marked changes already told: two bits by `Disposition`, grown and shrunk.
    told: u32,
    /// How often they have judged each (kind of event, role).
    habits: habits::Habits,
}

impl Mind {
    fn new(life: &Life) -> Self {
        let born = birth_character(&life.traits, &life.values, &life.genes);
        Self {
            born,
            character: born,
            feelings: [0; 10],
            stress: 0,
            coping: None,
            crisis: None,
            fall: crises::Fall::default(),
            resting: 0,
            memories: Memories::default(),
            griefs: Vec::new(),
            alone_since: None,
            company: Vec::new(),
            stirred: None,
            reasons: Vec::new(),
            told: 0,
            habits: habits::Habits::default(),
        }
    }
}

/// The layer's state (`Campaign::psyche`).
#[derive(Clone, Debug, Default)]
pub(super) struct Psyche {
    on: bool,
    /// By person id, as `Campaign::lives`; empty with the layer off.
    minds: Vec<Mind>,
    /// How many events have been appraised: the next one to read.
    seen: usize,
    /// The day is over and not judged yet: the followed life still has to answer for it.
    late: bool,
    /// By event: whether it was good or bad news for its subject, for the kinds that can be both.
    /// Only for events not judged yet: nothing asks afterwards.
    tones: BTreeMap<usize, i8>,
    /// By event: those it befell though it names nobody. Only for events not judged yet, too.
    unnamed: BTreeMap<usize, (Vec<usize>, Vec<usize>)>,
    /// By person and whom they think of: their opinion before the change that took it over the line
    /// of a friend or a rival. Only until the day is judged, too.
    before: BTreeMap<(usize, usize), i8>,
    /// By event and person: whose opinion the layer that told of it has already moved. Only until the
    /// day is judged.
    opined: std::collections::BTreeSet<(usize, usize)>,
    /// Those with a reason for an opinion they do not have, which goes with the next change to those
    /// they do (`keep_reasons`).
    stray: std::collections::BTreeSet<usize>,
    /// By person: everyone who holds them for a friend or a rival, or did (`Psyche::who_minds`).
    minded_by: Vec<Vec<usize>>,
    mourning: MourningTotals,
    /// By event: what each `EventKind::Feeling` told, marked where it is told.
    news: BTreeMap<usize, InnerNews>,
    /// By death: who ruled that town when it came, if anybody did. Only until the day is judged.
    rulers: BTreeMap<usize, usize>,
    /// By event: the days of remembrance kept today, and the tables laid. Only until the day is judged.
    days: BTreeMap<usize, anniversary::Remembered>,
    /// Whoever takes their own life today, and the loss behind it. Empty at the end of the day.
    partings: Vec<(usize, usize)>,
    /// Every tone ever given, for the test of the places that give them.
    #[cfg(test)]
    given: Vec<(usize, i8)>,
}

impl Campaign {
    /// Lays someone low for so many weeks, as a collapse does.
    #[cfg(test)]
    pub(super) fn lay_low(&mut self, person: usize, weeks: u8) {
        self.psyche.minds[person].resting = weeks;
    }

    pub fn psyche_enabled(&self) -> bool {
        self.psyche.on
    }

    /// The inner life of a person, alive or dead; `None` with the layer off.
    pub fn mind(&self, person: usize) -> Option<&Mind> {
        self.psyche.minds.get(person)
    }

    /// What was said of an event, if anything was.
    #[cfg(test)]
    pub(super) fn test_tone(&self, event: usize) -> Option<i8> {
        let mut given = self.psyche.given.iter();
        given.find(|&&(id, _)| id == event).map(|&(_, tone)| tone)
    }

    /// Before the first day: the founders arrive with their character.
    pub(super) fn psyche_turn_on(&mut self) {
        self.psyche.on = true;
        self.psyche_grow();
        self.psyche.note_all(&self.lives);
    }

    /// Gives a mind to whoever has a life and no mind yet. Call it wherever `lives` grows.
    pub(super) fn psyche_grow(&mut self) {
        if self.psyche.on {
            let newcomers = &self.lives[self.psyche.minds.len()..];
            self.psyche.minds.extend(newcomers.iter().map(Mind::new));
        }
    }
}
