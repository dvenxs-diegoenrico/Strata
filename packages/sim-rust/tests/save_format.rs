//! Save layout 2: its own flag word, the fingerprint of the rules and the digest of the world
//! reached, so a load can say when it rebuilt another history (audit A1, A3).
use std::fs;
use std::path::Path;

use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;
use strata_sim::hash::Hasher;
use strata_sim::replay::{self, Fidelity};
use strata_sim::rule_files;

const VERSION: usize = 8;
const EXTRA: usize = 28;
const REVISION: usize = 36;
const RULES: usize = 40;
const STATE: usize = 48;

fn game(seed: u32, days: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Historical, options);
    for _ in 0..days {
        world.advance_day();
    }
    world
}

/// The save with one word replaced, sealed again so only the header can refuse it.
fn with_word(bytes: &[u8], at: usize, value: u32) -> Vec<u8> {
    let mut data = bytes[..bytes.len() - 8].to_vec();
    data[at..at + 4].copy_from_slice(&value.to_le_bytes());
    for part in Hasher::default().bytes(&data).digest_parts() {
        data.extend_from_slice(&part.to_le_bytes());
    }
    data
}

fn word(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

#[test]
fn a_game_saves_in_layout_2_and_loads_the_same_world() {
    for options in [
        CampaignOptions::GAME,
        CampaignOptions {
            era_rules: true,
            discoveries: true,
            land: false,
            offices: false,
            ..CampaignOptions::GAME
        },
    ] {
        let world = game(3, 400, options);
        let bytes = replay::encode(&world);
        assert_eq!(&bytes[..8], b"STRATAV2");
        assert_eq!(word(&bytes, VERSION), 35, "the ruleset is a plain number");
        let (loaded, fidelity) = replay::restore_checked(&bytes).unwrap();
        assert_eq!(fidelity, Fidelity::Verified);
        assert_eq!(fidelity.notice(), None);
        assert_eq!(replay::state_digest(&loaded), replay::state_digest(&world));
        assert!(loaded
            .campaign()
            .unwrap()
            .events()
            .eq(world.campaign().unwrap().events()));
        assert_eq!(
            replay::encode(&loaded),
            bytes,
            "saving again is byte-identical"
        );
    }
}

#[test]
fn the_header_records_the_rules_and_the_world_reached() {
    let world = game(4, 100, CampaignOptions::GAME);
    let bytes = replay::encode(&world);
    let rules = rule_files::fingerprint();
    assert_eq!([word(&bytes, RULES), word(&bytes, RULES + 4)], rules);
    let state = replay::state_digest(&world);
    assert_eq!([word(&bytes, STATE), word(&bytes, STATE + 4)], state);
}

#[test]
fn a_load_that_rebuilds_another_history_says_why() {
    let bytes = replay::encode(&game(5, 60, CampaignOptions::GAME));
    // Another recorded world under the same rules: the replay is not what was saved.
    let other_world = with_word(&bytes, STATE, word(&bytes, STATE) ^ 1);
    let (_, fidelity) = replay::restore_checked(&other_world).unwrap();
    assert_eq!(fidelity, Fidelity::Diverged);
    assert!(fidelity.notice().is_some());
    // Another world and other rules: the data files changed since the save.
    let other_rules = with_word(&other_world, RULES, word(&bytes, RULES) ^ 1);
    let (_, fidelity) = replay::restore_checked(&other_rules).unwrap();
    assert_eq!(fidelity, Fidelity::RulesChanged);
    assert!(fidelity.notice().unwrap().contains("reglas"));
    // Other rules but the same world: nothing the player needs to hear.
    let same_world = with_word(&bytes, RULES, word(&bytes, RULES) ^ 1);
    let (_, fidelity) = replay::restore_checked(&same_world).unwrap();
    assert_eq!(fidelity, Fidelity::Verified);
}

#[test]
fn unknown_flags_and_newer_revisions_are_refused() {
    let bytes = replay::encode(&game(6, 30, CampaignOptions::GAME));
    assert!(replay::restore(&bytes).is_ok());
    // Bits 0-18: traits, codes, era rules, discoveries, land, offices, later eras, letters,
    // politics, learned health, treasury, pósito, hamlets, building, husbandry, wounds, largesse,
    // charters, price signal. Bit 20 is the length of a long game, 21 `mint`, 22 ecology, 23
    // districts, 24 diseases, 25 indexation, 26 empty hamlets, 27 climate, 28 diet, 29 credit and
    // 30 choices; 19 waits for its layer. Bit 31 means "another flag word follows" (necessity is its
    // first flag), and a game carries it.
    assert_eq!(word(&bytes, EXTRA) >> 31, 1);
    for bit in (19..31).filter(|bit| !(20..=30).contains(bit)) {
        let forged = with_word(&bytes, EXTRA, word(&bytes, EXTRA) | 1 << bit);
        assert_eq!(
            replay::restore(&forged).err(),
            Some("La partida pertenece a otra versión de la simulación."),
            "extra bit {bit}"
        );
    }
    // In a save without that word (a game before necessity), bit 31 alone is refused: the word
    // it promises is not there, or what stands in its place is not a known flag.
    let before = replay::encode(&game(
        6,
        30,
        CampaignOptions {
            necessity: false,
            temper: false,
            provision: false,
            drive: false,
            era_steps: false,
            goods: false,
            hands: false,
            choices: false,
            surprises: false,
            promotions: false,
            childhood: false,
            childhood_surprises: false,
            posts: false,
            holdings: false,
            ties: false,
            survival: false,
            refuge: false,
            remembrance: false,
            daily_bread: false,
            customs: false,
            fish_trade: false,
            psyche: false,
            lore: false,
            ..CampaignOptions::GAME
        },
    ));
    assert_eq!(word(&before, EXTRA) >> 31, 0);
    // The word itself, and the level of the inner life after it.
    assert_eq!(before.len() + 8, bytes.len());
    let forged = with_word(&before, EXTRA, word(&before, EXTRA) | 1 << 31);
    assert_eq!(
        replay::restore(&forged).err(),
        Some("La partida pertenece a otra versión de la simulación.")
    );
    // An unknown flag in the second word is refused too. Bits 0 necessity, 1 hands, 2 posts, 3
    // holdings, 4 goods, 5 psyche (which brings a word of its own, `tests/psyche/saves.rs`), 6 promotions, 7
    // surprises, 8 childhood, 9 drive, 10 era steps, 11 provision, 12 the surprises of childhood,
    // 13 temper, 14 ties, 15 lore, 16 deals, 17 landlords, 18 fending, 19 shelter, 20 remembrance, 21 customs,
    // 22 bosses, 23 fish with an owner, 24 daily bread, 25 children and the law, 26 lodgers and 27
    // fish by road are known.
    for bit in 28..32 {
        let forged = with_word(&bytes, 56, word(&bytes, 56) | 1 << bit);
        assert_eq!(
            replay::restore(&forged).err(),
            Some("La partida pertenece a otra versión de la simulación."),
            "second word, bit {bit}"
        );
    }
    // Later eras (bit 6), the letters ladder (bit 7) and learned health (bit 9) need discoveries
    // (bit 3); learned health also needs the ladder.
    for bit in [6, 7, 9] {
        let forged = with_word(
            &bytes,
            EXTRA,
            word(&bytes, EXTRA) & !(1 << 3 | 1 << 6 | 1 << 7 | 1 << 9) | 1 << bit,
        );
        assert_eq!(
            replay::restore(&forged).err(),
            Some("Archivo de partida inválido."),
            "extra bit {bit}"
        );
    }
    assert!(replay::restore(&with_word(&bytes, REVISION, 99)).is_err());
    assert!(replay::restore(&with_word(&bytes, VERSION, 36)).is_err());
    assert!(replay::restore(&with_word(&bytes, VERSION, 3)).is_err());
}

/// Fish with an owner (bit 23 of the second flag word) needs the land ladders (bit 4 of the
/// first): its boats are their fishers. A save that says it has the one without the others is no
/// game this program writes.
#[test]
fn fish_with_an_owner_without_the_land_ladders_is_refused() {
    const SECOND: usize = 56;
    const LAND: u32 = 1 << 4;
    const FISH: u32 = 1 << 23;
    let bare = CampaignOptions {
        land: false,
        offices: false,
        lore: false,
        ..CampaignOptions::GAME
    };
    let bytes = replay::encode(&game(6, 30, bare));
    assert!(replay::restore(&bytes).is_ok());
    assert_eq!(word(&bytes, EXTRA) >> 31, 1, "a second word follows");
    assert_eq!(word(&bytes, EXTRA) & LAND, 0);
    assert_eq!(word(&bytes, SECOND) & FISH, 0);
    let forged = with_word(&bytes, SECOND, word(&bytes, SECOND) | FISH);
    assert_eq!(
        replay::restore(&forged).err(),
        Some("Archivo de partida inválido.")
    );
    // Asking for the rule in such a game does not write the flag: its save is the one above.
    let asked = CampaignOptions {
        fish_trade: true,
        ..bare
    };
    assert_eq!(replay::encode(&game(6, 30, asked)), bytes);
    // With the land ladders the same flag is a game that loads, with the rule on.
    let without = CampaignOptions {
        fish_trade: false,
        ..CampaignOptions::GAME
    };
    let whole = replay::encode(&game(6, 30, without));
    assert_eq!(word(&whole, EXTRA) & LAND, LAND);
    assert_eq!(word(&whole, SECOND) & FISH, 0);
    let forged = with_word(&whole, SECOND, word(&whole, SECOND) | FISH);
    let loaded = replay::restore(&forged).expect("fish with an owner and the land ladders");
    assert!(loaded.campaign().unwrap().fish_trade_enabled());
}

/// Children and the law (bit 25 of the second flag word) needs the gossip: a save that says it has
/// the one without the other is no game this program writes.
#[test]
fn children_and_the_law_without_the_gossip_is_refused() {
    const SECOND: usize = 56;
    const MINORS: u32 = 1 << 25;
    for (rumors, loads) in [(false, false), (true, true)] {
        let options = CampaignOptions {
            rumors,
            ..CampaignOptions::GAME
        };
        let bytes = replay::encode(&game(6, 1, options));
        assert_eq!(word(&bytes, SECOND) & MINORS, 0);
        let forged = with_word(&bytes, SECOND, word(&bytes, SECOND) | MINORS);
        match replay::restore(&forged) {
            Ok(world) => assert!(loads && world.campaign().unwrap().minors_enabled()),
            Err(error) => assert!(!loads && error == "Archivo de partida inválido.", "{error}"),
        }
    }
}

/// Fish by road (bit 27 of the second flag word) is a step of fish with an owner: a save that says
/// it has the one without the other is no game this program writes.
#[test]
fn fish_by_road_without_fish_with_an_owner_is_refused() {
    const SECOND: usize = 56;
    const ROAD: u32 = 1 << 27;
    for (fish_trade, loads) in [(false, false), (true, true)] {
        let options = CampaignOptions {
            fish_trade,
            ..CampaignOptions::GAME
        };
        let bytes = replay::encode(&game(6, 1, options));
        assert_eq!(word(&bytes, SECOND) & ROAD, 0);
        // Asking for the road without the rule it is a step of writes no flag.
        let asked = CampaignOptions {
            fish_road: true,
            ..options
        };
        let written = replay::encode(&game(6, 1, asked));
        assert_eq!(word(&written, SECOND) & ROAD != 0, loads);
        let forged = with_word(&bytes, SECOND, word(&bytes, SECOND) | ROAD);
        match replay::restore(&forged) {
            Ok(world) => assert!(loads && world.campaign().unwrap().fish_road_enabled()),
            Err(error) => assert!(!loads && error == "Archivo de partida inválido.", "{error}"),
        }
    }
}

#[test]
fn older_saves_still_load_but_cannot_be_checked() {
    // A layout of its time cannot say that a game has drive, hands or goods, which move people from
    // the first weeks: the game it holds has none.
    let options = CampaignOptions {
        drive: false,
        goods: false,
        hands: false,
        // Nor the layers of decisions, whose temptations and matches come from the first weeks too.
        choices: false,
        surprises: false,
        promotions: false,
        childhood: false,
        childhood_surprises: false,
        posts: false,
        holdings: false,
        ties: false,
        survival: false,
        refuge: false,
        remembrance: false,
        daily_bread: false,
        customs: false,
        psyche: false,
        // Nor the land and office careers, which people take up from the first day.
        land: false,
        offices: false,
        lore: false,
        // The island as it was before 2026-12-30, when towns began to charter others, rulers to strike
        // coin and eras to bring their own laws.
        charters: false,
        districts: false,
        mint: false,
        era_rules: false,
        ..CampaignOptions::GAME
    };
    let world = game(7, 30, options);
    let (loaded, fidelity) = replay::restore_checked(&replay::encode_legacy(&world)).unwrap();
    assert_eq!(fidelity, Fidelity::Unverified);
    assert_eq!(fidelity.notice(), None);
    assert_eq!(replay::state_digest(&loaded), replay::state_digest(&world));
}

/// Every `include_str!` in the simulation must be in `rule_files::FILES`, or editing that file
/// would change saved games without changing the fingerprint they record.
#[test]
fn the_rules_fingerprint_covers_every_embedded_file() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo = crate_dir.join("../..").canonicalize().unwrap();
    let mut embedded = Vec::new();
    let mut stack = vec![crate_dir.join("src")];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                if !path.ends_with("bin") {
                    stack.push(path);
                }
                continue;
            }
            let text = fs::read_to_string(&path).unwrap();
            for part in text.split("include_str!(\"").skip(1) {
                let relative = &part[..part.find('"').unwrap()];
                let file = path
                    .parent()
                    .unwrap()
                    .join(relative)
                    .canonicalize()
                    .unwrap();
                let name = file
                    .strip_prefix(&repo)
                    .unwrap()
                    .to_str()
                    .unwrap()
                    // Windows paths use backslashes; the list uses slashes.
                    .replace('\\', "/");
                embedded.push(name);
            }
        }
    }
    let listed: Vec<&str> = rule_files::FILES.iter().map(|(name, _)| *name).collect();
    for name in &embedded {
        assert!(
            listed.contains(&name.as_str()),
            "{name} is not in rule_files::FILES"
        );
    }
    for (name, text) in rule_files::FILES {
        assert_eq!(
            fs::read_to_string(repo.join(name)).unwrap(),
            *text,
            "{name}"
        );
    }
}
