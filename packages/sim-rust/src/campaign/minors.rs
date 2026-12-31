//! Children and the law (`data/world/minors.json`, design
//! `docs/superpowers/specs/2026-12-29-minors-and-the-law-design.md`): from 7 to 15 a child may take
//! something small for a reason that is told, and the law answers by age.
//!
//! Needs `rumors`, and with it `justice`: without them the layer stays off. Its dice are its own
//! (stream `campaign.minors`), and every coin only changes hands. Switched on per game
//! (`CampaignOptions::minors`, bit 25 of the save's second flag word), so earlier saves replay as
//! they did.
use super::rumors::Offence;
use super::*;

mod file;
mod gossip;
mod judge;
mod record;
pub(super) mod rules;
mod sentence;
#[cfg(test)]
mod tests;
mod thefts;
mod weighing;
pub use file::{CaseFile, HomeAnswer, OwnerAnswer, Step};
pub use judge::Judgement;
pub use record::Record;
pub(super) use sentence::Case;
pub use sentence::Sentence;
pub use thefts::{MinorTotals, Reason};
pub use weighing::{Hearing, Weighed, Weighing};

/// The layer's state (`Campaign::minors`).
#[derive(Clone, Debug, Default)]
pub(super) struct Minors {
    on: bool,
    /// By reason, from the data; the tests raise them.
    chances: [u32; 6],
    totals: MinorTotals,
    /// From the data; the tests change it.
    full_age: u32,
    /// By person, only for the young who were sentenced: gone when they are of age or die.
    records: BTreeMap<usize, Record>,
    /// Every sentence of somebody young, by its event. Like the events, it is never forgotten.
    sentences: BTreeMap<usize, Sentence>,
    /// The file of each theft of a child, by its event.
    files: BTreeMap<usize, CaseFile>,
    /// The theft each step is of, by the event of the step. It only repeats what the files say, to
    /// find it at once, so the digest leaves it out.
    steps: BTreeMap<usize, usize>,
}

impl Campaign {
    /// Switches the layer on; its data is checked here, before the first day.
    pub(super) fn minors_turn_on(&mut self) {
        self.minors.chances = rules::minors().chances.all();
        self.minors.full_age = rules::minors().full_age;
        self.minors.on = true;
    }

    /// Whether children can break the law and are judged by their age (`CampaignOptions::minors`).
    pub fn minors_enabled(&self) -> bool {
        self.minors.on
    }

    /// The age from which people of a town answer for themselves: the same in every town so far.
    /// 0 without the layer: everybody does.
    pub fn full_age(&self, _town: usize) -> u32 {
        self.minors.full_age
    }
}
