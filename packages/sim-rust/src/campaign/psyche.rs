//! The inner life of every resident (`docs/superpowers/specs/2026-12-27-psyche-design.md`):
//! character, feelings, memories and stress moved by what happens to them.
//!
//! For now the layer is only a switch that saves record: with it on, nothing changes yet.
//! Switched on per game (`CampaignOptions::psyche`, layout-2 second flag word, bit 0), so earlier
//! saves replay as they did.
use super::*;

/// The layer's state (`Campaign::psyche`).
#[derive(Clone, Debug, Default)]
pub(super) struct Psyche {
    on: bool,
}

impl Psyche {
    pub(super) fn turn_on(&mut self) {
        self.on = true;
    }
}

impl Campaign {
    pub fn psyche_enabled(&self) -> bool {
        self.psyche.on
    }
}
