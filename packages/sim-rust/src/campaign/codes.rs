//! Building codes: the council's `works` statute (gasto en obras) changes how hazards play out in
//! its town. A town that spends little on works builds with timber and thatch and burns more often
//! and rebuilds slowly; one that spends a lot has stone, wells and a standing crew.
//!
//! - **Fire risk**: the yearly chance of a blaze is scaled by the statute's option.
//! - **Rebuilding**: the housing slots restored each week are scaled by it too.
//!
//! The layer rolls no dice and changes no draw order: fire rolls are still drawn for every town
//! every year, only the threshold moves. A town without a council has neutral rules (100 %), so
//! earlier games replay exactly as they did.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    works_statute: usize,
    fire_chance_percent: [u64; 3],
    rebuild_percent: [u32; 3],
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../data/world/codes.json"))
            .expect("valid codes rules")
    })
}

impl Campaign {
    pub fn codes_enabled(&self) -> bool {
        self.codes_on
    }

    /// The option (0 low .. 2 high) the town's council chose for works, if codes apply there.
    fn works_option(&self, town: usize) -> Option<usize> {
        if !self.codes_on || !self.council {
            return None;
        }
        let seat = self.seat(town)?;
        Some(usize::from(seat.laws[rules().works_statute]).min(2))
    }

    /// What the town's codes do now: (percent of base fire chance, percent of base rebuilding).
    pub fn code_effects(&self, town: usize) -> (u64, u32) {
        (self.fire_chance_percent(town), self.rebuild_percent(town))
    }

    /// Percent of the base yearly fire chance this town's codes allow.
    pub(super) fn fire_chance_percent(&self, town: usize) -> u64 {
        let percent = self
            .works_option(town)
            .map_or(100, |o| rules().fire_chance_percent[o]);
        self.discovery_fire(town, percent)
    }

    /// Percent of the base weekly rebuilding this town's codes allow.
    pub(super) fn rebuild_percent(&self, town: usize) -> u32 {
        let percent = self
            .works_option(town)
            .map_or(100, |o| rules().rebuild_percent[o]);
        self.discovery_rebuild(town, percent)
    }
}
