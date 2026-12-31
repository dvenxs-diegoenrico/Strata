//! Children and the law (`data/world/minors.json`, design
//! `docs/superpowers/specs/2026-12-29-minors-and-the-law-design.md`): from 7 to 15 a child may take
//! something small for a reason that is told, and the law answers by age.
//!
//! Needs `rumors`, and with it `justice`: without them the layer stays off. Its dice are its own
//! (stream `campaign.minors`), and every coin only changes hands. Switched on per game
//! (`CampaignOptions::minors`, bit 24 of the save's second flag word), so earlier saves replay as
//! they did.
use super::rumors::Offence;
use super::*;

pub(super) mod rules;
#[cfg(test)]
mod tests;
mod thefts;
pub use thefts::{MinorTotals, Reason};

/// The layer's state (`Campaign::minors`).
#[derive(Clone, Debug, Default)]
pub(super) struct Minors {
    on: bool,
    /// By reason, from the data; the tests raise them.
    chances: [u32; 6],
    totals: MinorTotals,
}

impl Campaign {
    /// Switches the layer on; its data is checked here, before the first day.
    pub(super) fn minors_turn_on(&mut self) {
        self.minors.chances = rules::minors().chances.all();
        self.minors.on = true;
    }

    /// Whether children can break the law and are judged by their age (`CampaignOptions::minors`).
    pub fn minors_enabled(&self) -> bool {
        self.minors.on
    }

    /// The age from which people of a town answer for themselves: the same in every town so far.
    pub fn full_age(&self, _town: usize) -> u32 {
        rules::minors().full_age
    }
}
