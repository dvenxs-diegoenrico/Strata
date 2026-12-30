//! Customs (`docs/superpowers/specs/2026-12-29-town-memory-design.md`, step 2). Somebody who saw hunger
//! close by lays a table once a year; the homes that think well of them pay for it, and the hungry eat.
//! The bread is bought at the day's price: coins go from those homes to the market and grain leaves the
//! store. No dice.
mod asked;
mod begin;
mod rules;
mod table;
#[cfg(test)]
mod tests;
mod view;

use super::*;
pub(super) use asked::Asked;
use begin::Begins;
use rules::rules;
#[cfg(test)]
use table::split;
pub use table::Table;

/// The order is that of the names in the data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CustomKind {
    FirstCatch,
    LastLoaves,
    TableOfTheDay,
}

impl CustomKind {
    pub const COUNT: usize = 3;

    /// «la mesa de la primera pesca»...
    pub fn name(self) -> &'static str {
        &rules().kinds[self as usize].name
    }
}

/// A table a town lays every year.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Custom {
    pub town: usize,
    pub kind: CustomKind,
    pub founder: usize,
    pub keeper: usize,
    /// How it began, in the chronicle.
    pub event: usize,
    pub since: u32,
    /// The calamity whose day it is laid on.
    pub about: Option<Calamity>,
    /// How many times it has been laid.
    pub times: u32,
    /// Years in a row that it could not be.
    pub missed: u32,
    /// What told of the last time.
    pub last: Option<usize>,
    /// The homes that have paid for it and how many times, in ascending order of home.
    pub homes: Vec<(usize, u32)>,
    /// How many ate the last time.
    pub fed: u32,
    /// The homes that did not want to take it on, until another does.
    pub refused: Vec<usize>,
    /// The homes that chose whether to help this keeper pay for it: only a followed life is asked, any
    /// other home helps who it thinks well of.
    pub said: Vec<(usize, bool)>,
}

/// What an island's customs have come to, for reports.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CustomTotals {
    pub begun: [u32; CustomKind::COUNT],
    pub laid: u32,
    pub missed: u32,
    pub handed_on: u32,
    pub ended: u32,
    /// How many times somebody ate at one, and what it cost.
    pub fed: u32,
    pub coins: u64,
}

/// Somebody who went hungry or died of it, and what told of it.
#[derive(Debug, Clone)]
struct Seen {
    person: usize,
    event: usize,
    died: bool,
    /// The family they left, if they died.
    family: Vec<usize>,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Customs {
    pub(super) on: bool,
    /// In the order they began.
    kept: Vec<Custom>,
    /// Those who went hungry of late, in the order of the chronicle.
    hungry: Vec<Seen>,
    /// The day each town began its last one.
    began: BTreeMap<usize, u32>,
    /// The followed life that chose not to begin one, and when.
    declined: Option<(usize, u32)>,
    /// The tables laid today.
    today: Vec<Table>,
    /// The events of tables laid as every year, in ascending id: they are not news.
    routine: Vec<usize>,
    totals: CustomTotals,
}

impl Campaign {
    pub fn customs_enabled(&self) -> bool {
        self.customs.on
    }

    pub fn custom_totals(&self) -> CustomTotals {
        self.customs.totals
    }
}
