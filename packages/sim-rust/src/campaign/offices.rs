//! Office careers (DESIGN §10.4, State and Force families): ten ladders in
//! `data/world/careers_offices.json`, after the land ones. They need the land layer, so their
//! indices follow it.
//!
//! - **Seats:** each ladder holds at most `maxSharePermille` of a town's working-age adults, and
//!   only opens in a game with the rule layers it serves (`requires`): no tax collectors without
//!   treasuries, no guards without justice.
//! - **Effects:** the average guard's skill raises the town's watch, and the average tax
//!   collector's skill raises the chance of catching an evader. Both are read from a table that
//!   the monthly career step refreshes, so each month uses the guild as it stood the month before.
//!   The other eight ladders pay by rank and nothing more yet.
//!
//! Without the layer `office_levels` stays zero and every hook returns its input.
use super::{careers::track_by_id, *};
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawEffect {
    track: String,
    min_members: usize,
    gain_permille: u64,
    max_permille: u64,
}

#[derive(Deserialize)]
struct RawRules {
    watch: RawEffect,
    evasion: RawEffect,
}

struct Effect {
    track: u8,
    min_members: usize,
    gain_permille: u64,
    max_permille: u64,
}

struct Rules {
    watch: Effect,
    evasion: Effect,
}

fn compile(raw: RawEffect) -> Effect {
    let track = track_by_id(&raw.track).expect("a known office track");
    assert!(
        track >= Campaign::first_office_track(),
        "office effects come from office ladders"
    );
    assert!(
        raw.max_permille <= 1_000,
        "an office bonus stays under 100 %"
    );
    Effect {
        track: track as u8,
        min_members: raw.min_members.max(1),
        gain_permille: raw.gain_permille,
        max_permille: raw.max_permille,
    }
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let raw: RawRules =
            serde_json::from_str(include_str!("../../../../data/world/careers_offices.json"))
                .expect("Strata office career data");
        Rules {
            watch: compile(raw.watch),
            evasion: compile(raw.evasion),
        }
    })
}

/// Which office bonus: the watch (guards) or the catch of evaders (tax collectors).
const WATCH: usize = 0;
const EVASION: usize = 1;

impl Campaign {
    pub fn offices_enabled(&self) -> bool {
        self.offices
    }

    fn serves(&self, layer: &str) -> bool {
        match layer {
            "state" => self.state_enabled(),
            "justice" => self.justice_enabled(),
            "diplomacy" => self.diplomacy_enabled(),
            "polity" => self.polity_enabled(),
            "trade" => self.trade_enabled(),
            "rumors" => self.rumors_enabled(),
            _ => false,
        }
    }

    /// Ladders a new worker of this town cannot take: office ladders whose layer is off or whose
    /// seats are full. `adults` counts the town's working-age people, `members[track]` the
    /// town's workers per ladder.
    pub(super) fn closed_tracks(&self, adults: u64, members: &[u64], total: usize) -> Vec<bool> {
        let mut closed = vec![false; total];
        if !self.offices {
            return closed;
        }
        for (track, shut) in closed
            .iter_mut()
            .enumerate()
            .skip(Self::first_office_track())
        {
            let (share, requires) = careers::office_seats(track);
            let seats = (adults * u64::from(share)).div_ceil(1_000);
            *shut = !requires.iter().all(|layer| self.serves(layer))
                || members.get(track).copied().unwrap_or(0) >= seats;
        }
        closed
    }

    /// Month's end: the bonus each town's guards and tax collectors give the next month.
    pub(super) fn refresh_offices(&mut self, world: &World) {
        if !self.offices {
            return;
        }
        let rules = rules();
        let mut members = [[0_usize; MAX_TOWNS]; 2];
        let mut skill = [[0_u64; MAX_TOWNS]; 2];
        for (&id, job) in &self.jobs {
            let town = world.people[id].town;
            for (k, effect) in [&rules.watch, &rules.evasion].into_iter().enumerate() {
                if job.track == effect.track {
                    members[k][town] += 1;
                    skill[k][town] += u64::from(job.skill);
                }
            }
        }
        for town in 0..self.town_count {
            for (k, effect) in [&rules.watch, &rules.evasion].into_iter().enumerate() {
                self.office_levels[town][k] = if members[k][town] >= effect.min_members {
                    let level = skill[k][town] / members[k][town] as u64;
                    (level * effect.gain_permille / 1_000).min(effect.max_permille)
                } else {
                    0
                };
            }
        }
    }

    /// The town's watch with its guards' bonus (unchanged without the layer).
    pub(super) fn office_watch(&self, town: usize, permille: u64) -> u64 {
        if !self.offices {
            return permille;
        }
        (permille + self.office_levels[town][WATCH]).min(1_000)
    }

    /// Chance of catching an evader: the watch plus the tax collectors' bonus.
    pub(super) fn office_catch(&self, town: usize, watch: u64) -> u64 {
        if !self.offices {
            return watch;
        }
        (watch + self.office_levels[town][EVASION]).min(1_000)
    }

    /// Guard and tax collector bonus of a town, in permille, for reports and the Lab.
    pub fn office_bonus(&self, town: usize) -> [u64; 2] {
        self.office_levels[town]
    }
}
