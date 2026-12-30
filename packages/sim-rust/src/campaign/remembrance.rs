//! Days of remembrance (`docs/superpowers/specs/2026-12-29-town-memory-design.md`, step 1). A calamity
//! that takes enough of a town leaves a day that is kept every year. It is not the town that remembers but
//! its people: those who lived it, and those who heard it at home. When they are few it turns into a feast
//! or nobody comes, and it is over. No dice; no coin or grain moves.
mod day;
mod rules;
#[cfg(test)]
mod tests;
mod toll;
mod view;

use super::*;
pub use day::Keeping;
use rules::rules;
pub use view::{DayPart, Remembering};

/// What a town can remember. The order is that of the names in the data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Calamity {
    Hunger,
    Epidemic,
    War,
    Fire,
    Eruption,
    Flood,
}

impl Calamity {
    pub const COUNT: usize = 6;

    /// «el hambre», «la guerra»...
    pub fn name(self) -> &'static str {
        &rules().kinds[self as usize].name
    }

    /// «lo» or «la».
    pub fn pronoun(self) -> &'static str {
        &rules().kinds[self as usize].pronoun
    }

    pub fn short(self) -> &'static str {
        &rules().kinds[self as usize].short
    }
}

/// A day a town keeps every year.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptDay {
    pub town: usize,
    pub kind: Calamity,
    /// What it began with, in the chronicle. Two towns can share it (a war), each with a day of its own.
    pub event: usize,
    /// The day it is about.
    pub about: u32,
    pub dead: u32,
    pub homes: u32,
    /// Few who lived it are left: the town comes together for joy.
    pub feast: bool,
    /// How many times it has been kept, and what told of the last one.
    pub times: u32,
    pub last: Option<usize>,
}

impl Calamity {
    pub(super) fn title(self, year: u32) -> String {
        format!("{} del año {year}", self.name())
    }

    pub(super) fn of_title(self, year: u32) -> String {
        let title = self.title(year);
        match title.strip_prefix("el ") {
            Some(rest) => format!("del {rest}"),
            None => format!("de {title}"),
        }
    }
}

impl KeptDay {
    /// The year of the calamity, counting from 1.
    pub fn year(&self) -> u32 {
        self.about / DAYS_PER_YEAR + 1
    }

    /// «el hambre del año 12».
    pub fn title(&self) -> String {
        self.kind.title(self.year())
    }

    /// «del hambre del año 12», «de la guerra del año 40».
    pub fn of_title(&self) -> String {
        self.kind.of_title(self.year())
    }

    fn weight(&self) -> u32 {
        self.dead * rules().spell.homes_per_death + self.homes
    }

    fn falls_on(&self, day: u32) -> bool {
        day > self.about && (day - self.about).is_multiple_of(DAYS_PER_YEAR)
    }
}

/// What somebody holds of one of those days.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Held {
    pub event: usize,
    pub lived: bool,
    /// They lost somebody to it.
    pub loss: bool,
    /// Who told them, when they did not live it.
    pub from: Option<usize>,
    pub strength: u8,
}

/// A calamity that may not be over.
#[derive(Debug, Clone)]
struct Spell {
    town: usize,
    kind: Calamity,
    event: usize,
    /// The dead of each day that had any, in order.
    dead: Vec<(u32, u32)>,
    homes: u32,
    /// The day most homes were lost.
    blow: (u32, u32),
    last: u32,
    /// Who lost somebody to it.
    bereaved: Vec<usize>,
}

/// What an island has kept, for reports.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RemembranceTotals {
    pub begun: [u32; Calamity::COUNT],
    pub kept: u32,
    pub feasts: u32,
    pub ended: u32,
    /// Times that somebody was told.
    pub told: u32,
}

#[derive(Debug, Clone, Default)]
pub(super) struct Remembrance {
    pub(super) on: bool,
    spells: Vec<Spell>,
    /// In the order they began.
    days: Vec<KeptDay>,
    /// By person.
    held: BTreeMap<usize, Vec<Held>>,
    /// How the days that fell today were kept.
    today: Vec<Keeping>,
    /// The events of days kept as every year, in ascending id: they are not news.
    routine: Vec<usize>,
    totals: RemembranceTotals,
}

impl Campaign {
    pub fn remembrance_enabled(&self) -> bool {
        self.remembrance.on
    }

    pub fn remembrance_totals(&self) -> RemembranceTotals {
        self.remembrance.totals
    }

    /// Nobody holds anything of any day but these people.
    #[cfg(test)]
    pub(super) fn test_holds(&mut self, world: &World, holds: &[(usize, Held)]) {
        self.remembrance.held.clear();
        for &(person, held) in holds {
            self.hold(world, person, held);
        }
    }

    #[cfg(test)]
    fn spell_bereaved(&self) -> Vec<usize> {
        self.remembrance.spells[0].bereaved.clone()
    }
}
