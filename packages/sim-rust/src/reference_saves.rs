//! Writes the reference saves in `tests/fixtures/saves`, which `tests/reference_saves.rs` loads.
//!
//! The files are frozen on purpose: they keep games from older versions of the format, and the
//! test checks that each still replays to the world it reached when it was written. Rewrite them
//! only when a change of rules is meant to change old games, with:
//!
//! ```text
//! STRATA_BLESS_SAVES=1 cargo test -p strata-sim --release --lib reference_saves
//! ```
//!
//! and say in the commit which saves changed and why.

use crate::campaign::{CampaignOptions, Difficulty, LATEST_REVISION};
use crate::demo_world::{Decree, World};
use crate::replay;
use crate::terrain::MapRules;

/// One reference save: its file name, the format it is written in and how the game went.
struct Reference {
    name: &'static str,
    v2: bool,
    build: fn() -> World,
}

const REFERENCES: &[Reference] = &[
    Reference {
        name: "v1_mensual",
        v2: false,
        build: || {
            let mut world = World::new(42, 120);
            world.decree(0, Decree::Bless).unwrap();
            for _ in 0..24 {
                world.advance();
            }
            world
        },
    },
    Reference {
        name: "v1_barcos",
        v2: false,
        build: || {
            let mut world =
                World::campaign_with_map(42, 1_100, Difficulty::Gentle, MapRules::Original);
            world.send_sea_grain(0, 3).unwrap();
            days(&mut world, 60);
            world
        },
    },
    Reference {
        name: "v1_cuencas",
        v2: false,
        build: || {
            let mut world =
                World::campaign_with_map(42, 100, Difficulty::Gentle, MapRules::Watersheds);
            world.decree(0, Decree::Drought).unwrap();
            days(&mut world, 60);
            world
        },
    },
    Reference {
        name: "v1_juego",
        v2: false,
        build: || game(11, Difficulty::Gentle, CampaignOptions::GAME, 5 * 336),
    },
    Reference {
        name: "v2_juego",
        v2: true,
        build: || game(12, Difficulty::Historical, CampaignOptions::GAME, 20 * 336),
    },
    Reference {
        name: "v2_eras",
        v2: true,
        build: || {
            let options = CampaignOptions {
                era_rules: true,
                discoveries: true,
                ..CampaignOptions::GAME
            };
            let mut world = World::new_seeded_campaign(13, 1_100, Difficulty::Gentle, options);
            world.use_balance_revision(LATEST_REVISION).unwrap();
            found(&mut world);
            days(&mut world, 336);
            world
        },
    },
];

fn days(world: &mut World, count: u32) {
    for _ in 0..count {
        world.advance_day();
    }
}

/// Founds Puerto on the first site the island allows, as a player who takes the first offer.
fn found(world: &mut World) {
    let campaign = world.campaign().unwrap();
    if campaign.can_found_puerto() {
        let site = campaign
            .founding_sites()
            .iter()
            .position(|&allowed| allowed)
            .unwrap();
        world.found_puerto(site).unwrap();
    }
}

/// A game as the Bevy game starts one, with Puerto founded and a shipment and a ration order on
/// the way.
fn game(seed: u32, difficulty: Difficulty, options: CampaignOptions, length: u32) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, difficulty, options);
    found(&mut world);
    days(&mut world, 40);
    world.send_sea_grain(0, 3).unwrap();
    days(&mut world, 60);
    world.open_rations(1).unwrap();
    days(&mut world, length - 100);
    world
}

pub(crate) fn hex([a, b]: [u32; 2]) -> String {
    format!("{a:08x}{b:08x}")
}

#[test]
fn reference_saves() {
    if std::env::var_os("STRATA_BLESS_SAVES").is_none() {
        return;
    }
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/saves");
    std::fs::create_dir_all(&dir).unwrap();
    let mut digests = String::from(
        "# Partida de referencia y resumen del mundo que alcanzó. Ver src/reference_saves.rs.\n",
    );
    for reference in REFERENCES {
        let world = (reference.build)();
        let bytes = if reference.v2 {
            replay::encode(&world)
        } else {
            replay::encode_v1(&world)
        };
        std::fs::write(dir.join(format!("{}.strata", reference.name)), &bytes).unwrap();
        digests += &format!("{} {}\n", reference.name, hex(world.state_digest()));
    }
    std::fs::write(dir.join("digests.txt"), digests).unwrap();
}
