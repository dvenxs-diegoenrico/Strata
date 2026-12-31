//! Local fame (`docs/superpowers/specs/2026-12-29-town-memory-design.md`, step 3). A town tells its
//! children of its best master, of who fed the hungry, of who led its watch and of its good and bad
//! rulers. Who it is comes from what they did, counted as it happens and weighed once a year. The story
//! is handed on at home and drifts with whoever tells it; what happened stays beside it. No dice; no
//! coin or grain moves.
mod effects;
mod rules;
mod telling;
#[cfg(test)]
mod tests;
mod view;
mod weigh;

use super::*;
use rules::rules;
pub use view::FameSaid;
use weigh::Deeds;

/// What somebody can be told of for. The order is that of the data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FameKind {
    Master,
    Giver,
    Watch,
    GoodRuler,
    BadRuler,
}

impl FameKind {
    pub const COUNT: usize = 5;
    pub const ALL: [Self; Self::COUNT] = [
        Self::Master,
        Self::Giver,
        Self::Watch,
        Self::GoodRuler,
        Self::BadRuler,
    ];

    pub fn name(self) -> &'static str {
        &rules().kinds[self as usize].name
    }
}

/// What the number of a story counts. The order is that of `units` in the data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Years,
    Meals,
    Thefts,
    Starved,
    Risings,
}

impl Unit {
    /// «12 años», «1 robo»...
    pub fn count(self, number: u32) -> String {
        let [one, many] = &rules().units[self as usize];
        match number {
            1 => one.clone(),
            _ => many.replace("{n}", &number.to_string()),
        }
    }
}

/// What happened, as far as the game knows: a number, what it counts and the event behind it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fact {
    pub unit: Unit,
    pub number: u32,
    /// The trade and rank of a master.
    pub rank: Option<(u8, u8)>,
    pub event: Option<usize>,
    /// What it is compared by: only a bad rule adds up two things.
    weight: u32,
}

impl Fact {
    fn trade(&self) -> Option<u8> {
        self.rank.map(|(track, _)| track)
    }
}

/// Somebody a town tells of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fame {
    pub town: usize,
    pub kind: FameKind,
    pub person: usize,
    /// How it began, in the chronicle.
    pub event: usize,
    pub since: u32,
    /// It grows while they go on, and stays when they are gone.
    pub fact: Fact,
}

/// What somebody holds of one of those stories.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Heard {
    /// The `event` of the fame.
    pub event: usize,
    /// They lived there then: they know it as it was.
    pub lived: bool,
    pub from: Option<usize>,
    /// How far from what happened is the story they were told, in permille of it: 1 000 is just as it was.
    pub told: u16,
    pub strength: u8,
}

impl Heard {
    /// The number they would say, of what happened until now.
    pub fn figure(&self, fact: &Fact) -> u32 {
        let said = (u64::from(fact.number) * u64::from(self.told) + 500) / 1_000;
        said.max(1) as u32
    }
}

/// What an island has told, for reports.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FameTotals {
    pub begun: [u32; FameKind::COUNT],
    /// Those that began by taking the place of another.
    pub passed_on: [u32; FameKind::COUNT],
    pub ended: [u32; FameKind::COUNT],
    pub told: u32,
    /// First trades taken by somebody who had been told of a master of it.
    pub followed: u32,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Fames {
    pub(super) on: bool,
    /// By town and person.
    deeds: BTreeMap<(usize, usize), Deeds>,
    /// In the order they began.
    told: Vec<Fame>,
    /// By person.
    held: BTreeMap<usize, Vec<Heard>>,
    totals: FameTotals,
}
