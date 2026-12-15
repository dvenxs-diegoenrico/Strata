//! Balance revisions: rule changes found by `strata-audit` that would alter saved games. A save
//! records the revision it was played under (version word bits 30..=31, see `replay.rs`) and
//! replays with it. Revision 0 is the rules before any revision.
//!
//! New games use `BALANCE_REVISION`; `LATEST_REVISION` is the newest one this program knows and
//! can be chosen with `World::use_balance_revision` (`strata-audit --revision`). Like the
//! era-rules layer, a revision stays a candidate until it passes the calibrated tests: revision 1
//! moves the 3-seed and 8-seed thresholds of `tests/divergence.rs` and `tests/careers.rs`, which
//! were already on their margin under revision 0 (see `docs/PROGRESS.md`).
//!
//! Revision 1 (`data/world/balance.json`):
//! - yearly decay of medical knowledge 15 -> 10 per mille, so the fourth medicine tier is reached
//!   in some campaigns (2 % of seeds before, see `docs/audit/`);
//! - rank-4 seats 150 -> 140 per mille of a guild. Seats are cumulative, so exactly rank 3 held
//!   10 % and rank 4 8 %: small guilds rounded them level and the pyramid broke on some seeds
//!   (medicine track 80/80 on seeds 9-16 under revision 0). Now 11 % and 7 %.
//!
//! Two other candidates (a calm statute review and a lighter hunger penalty on legitimacy) were
//! measured and dropped: see `docs/PROGRESS.md`.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

/// The revision new games are played under.
pub const BALANCE_REVISION: u8 = 0;
/// The newest revision this program can play and replay.
pub const LATEST_REVISION: u8 = 1;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Balance {
    revision: u8,
    pub knowledge_decay_permille_per_year: u32,
    pub rank_slots_permille: [u32; RANKS],
}

pub(super) fn rules() -> &'static Balance {
    static RULES: OnceLock<Balance> = OnceLock::new();
    RULES.get_or_init(|| {
        let b: Balance = serde_json::from_str(include_str!("../../../../data/world/balance.json"))
            .expect("Strata balance data");
        assert_eq!(
            b.revision, LATEST_REVISION,
            "balance.json describes another revision"
        );
        assert!(b.knowledge_decay_permille_per_year < 1_000);
        assert!(
            b.rank_slots_permille[0] == 1_000
                && b.rank_slots_permille
                    .windows(2)
                    .all(|pair| pair[0] >= pair[1]),
            "rank slots shrink with rank"
        );
        b
    })
}

impl Campaign {
    pub fn balance_revision(&self) -> u8 {
        self.revision
    }

    /// Only for replays: the revision a save was played under, before its first day.
    pub(crate) fn set_balance_revision(&mut self, revision: u8) -> Result<(), &'static str> {
        if revision > LATEST_REVISION {
            return Err("La partida usa reglas de equilibrio más nuevas que este programa.");
        }
        if self.day > 0 {
            return Err("La revisión de reglas solo se fija al empezar.");
        }
        self.revision = revision;
        Ok(())
    }

    /// Share of a guild (per mille) that may hold `rank` (1-based) or above.
    pub(super) fn slots_permille(&self, rank: usize, original: u32) -> u32 {
        if self.revision >= 1 {
            rules().rank_slots_permille[rank - 1]
        } else {
            original
        }
    }

    pub(super) fn knowledge_decay_permille(&self, original: u32) -> u32 {
        if self.revision >= 1 {
            rules().knowledge_decay_permille_per_year
        } else {
            original
        }
    }
}
