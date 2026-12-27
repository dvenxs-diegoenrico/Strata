//! The inner life of every resident (`campaign/psyche.rs`): off by default, and saved in the
//! second word of flags of layout 2.
use std::fs;
use std::path::Path;

use strata_sim::campaign::{CampaignOptions, Difficulty, Disposition, Feeling};
use strata_sim::demo_world::{World, LONG_END_MONTH};
use strata_sim::hash::Hasher;
use strata_sim::replay::{self, Fidelity, PSYCHE_LEVEL};
use strata_sim::rule_files;

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions {
    psyche: true,
    ..CampaignOptions::GAME
};

/// Offsets of the header words this layer touches.
const EXTRA: usize = 28;
const SECOND: usize = 32;
/// The twelve words of every save, the second flag word, and what follows them.
const AFTER_HEADER: usize = 8 + 13 * 4;
const MORE: u32 = 1 << 31;

const OTHER_VERSION: &str = "La partida pertenece a otra versión de la simulación.";
const OTHER_LEVEL: &str = "La partida usa otra versión de la mente de los vecinos.";
const INVALID: &str = "Archivo de partida inválido.";

fn new_game(seed: u32, options: CampaignOptions) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

fn live(mut world: World, days: u32) -> World {
    for _ in 0..days {
        world.advance_day();
    }
    world
}

fn game(seed: u32, years: u32, options: CampaignOptions) -> World {
    live(new_game(seed, options), years * DAYS)
}

fn word(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

/// Adds the checksum, so only the reader's own checks can refuse the save.
fn sealed(mut data: Vec<u8>) -> Vec<u8> {
    for part in Hasher::default().bytes(&data).digest_parts() {
        data.extend_from_slice(&part.to_le_bytes());
    }
    data
}

fn with_word(bytes: &[u8], at: usize, value: u32) -> Vec<u8> {
    let mut data = bytes[..bytes.len() - 8].to_vec();
    data[at..at + 4].copy_from_slice(&value.to_le_bytes());
    sealed(data)
}

#[test]
fn the_layer_is_off_in_the_game_and_in_all() {
    const { assert!(!CampaignOptions::GAME.psyche && !CampaignOptions::ALL.psyche) };
    let world = new_game(1, CampaignOptions::GAME);
    assert!(!world.campaign().unwrap().psyche_enabled());
    let world = new_game(1, ON);
    assert!(world.campaign().unwrap().psyche_enabled());
}

/// `game_one_flag_word.save` was written before the header could hold a second word of flags.
/// Replaying it and saving again must give the same bytes. The rules fingerprint is left out: it
/// follows every edit to a data file.
#[test]
fn a_save_without_the_layer_keeps_its_bytes() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/saves/game_one_flag_word.save");
    let frozen = fs::read(path).unwrap();
    let world = replay::restore(&frozen).unwrap();
    assert_eq!(world.tick(), 2 * DAYS * 24);
    assert!(!world.campaign().unwrap().psyche_enabled());
    let again = replay::encode(&world);
    assert_eq!(word(&again, EXTRA) & MORE, 0);
    let body = |bytes: &[u8]| {
        let mut data = bytes[..bytes.len() - 8].to_vec();
        data[40..48].fill(0);
        data
    };
    assert_eq!(body(&again), body(&frozen));
}

#[test]
fn a_save_with_the_layer_round_trips() {
    let world = game(7, 2, ON);
    let bytes = replay::encode(&world);
    assert_eq!(word(&bytes, EXTRA) & MORE, MORE);
    assert_eq!(word(&bytes, SECOND), 1);
    assert_eq!(word(&bytes, AFTER_HEADER), PSYCHE_LEVEL);
    let (back, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, Fidelity::Verified);
    assert!(back.campaign().unwrap().psyche_enabled());
    assert_eq!(replay::state_digest(&back), replay::state_digest(&world));
    assert_eq!(replay::encode(&back), bytes);
}

/// The length of a long game and the level of the layer are both optional words: together they
/// keep their order, and the commands after them are still read.
#[test]
fn a_long_game_with_the_layer_round_trips() {
    let mut world = new_game(7, ON);
    world.use_end_month(LONG_END_MONTH).unwrap();
    let mut world = live(world, 30);
    let person = world.people().next().unwrap().0;
    world.follow(person).unwrap();
    let world = live(world, 1);
    let bytes = replay::encode(&world);
    assert_eq!(word(&bytes, AFTER_HEADER), LONG_END_MONTH);
    assert_eq!(word(&bytes, AFTER_HEADER + 4), PSYCHE_LEVEL);
    let (back, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, Fidelity::Verified);
    assert_eq!(back.end_month(), LONG_END_MONTH);
    assert_eq!(replay::encode(&back), bytes);
}

#[test]
fn a_bad_second_word_or_level_is_refused() {
    let bytes = replay::encode(&live(new_game(7, ON), 1));
    assert!(replay::restore(&bytes).is_ok());
    for bit in 1..32 {
        let forged = with_word(&bytes, SECOND, 1 | 1 << bit);
        assert_eq!(replay::restore(&forged).err(), Some(OTHER_VERSION), "{bit}");
    }
    // The first word promises a second one that says nothing: no game writes that.
    let empty = with_word(&bytes, SECOND, 0);
    assert_eq!(replay::restore(&empty).err(), Some(OTHER_VERSION));
    for level in [0, 2, u32::MAX] {
        let forged = with_word(&bytes, AFTER_HEADER, level);
        assert_eq!(replay::restore(&forged).err(), Some(OTHER_LEVEL), "{level}");
    }
}

/// A header cut short at any of its optional words is refused, not read past its end.
#[test]
fn a_header_cut_short_is_refused() {
    let bytes = replay::encode(&live(new_game(7, ON), 1));
    for end in [AFTER_HEADER - 4, AFTER_HEADER, AFTER_HEADER + 3] {
        let cut = sealed(bytes[..end].to_vec());
        assert_eq!(replay::restore(&cut).err(), Some(INVALID), "{end}");
    }
}

#[test]
fn without_the_layer_nobody_has_a_mind() {
    let world = game(3, 1, CampaignOptions::GAME);
    let campaign = world.campaign().unwrap();
    assert!(world.people().all(|(id, _)| campaign.mind(id).is_none()));
}

/// Founders from the first day, and every child as soon as it is born.
#[test]
fn everyone_has_a_mind_from_their_first_day() {
    let mut world = new_game(5, ON);
    let founders = world.people().count();
    assert_eq!(founders, 1_100);
    for day in 0..2 * DAYS {
        let campaign = world.campaign().unwrap();
        for (id, _) in world.people() {
            assert!(campaign.mind(id).is_some(), "person {id}, day {day}");
        }
        assert!(campaign.mind(founders + world.births() as usize).is_none());
        world.advance_day();
    }
    assert!(world.births() > 0);
    let world = live(world, 28 * DAYS);
    let campaign = world.campaign().unwrap();
    for (id, _) in world.people() {
        let mind = campaign.mind(id).unwrap();
        // Only faith moves, when God is blamed or thanked; memories and stress come later.
        for disposition in Disposition::ALL {
            let (born, now) = (
                mind.born[disposition as usize],
                mind.character[disposition as usize],
            );
            match disposition {
                Disposition::Devotion | Disposition::Doubt => assert!(now >= born),
                _ => assert_eq!(now, born, "{}", disposition.key()),
            }
        }
        assert_eq!(mind.stress, 0);
        assert!(mind.memories.is_empty());
    }
    let felt = |feeling: Feeling| {
        let of = |id| campaign.mind(id).unwrap().feelings[feeling as usize];
        world.people().filter(|&(id, _)| of(id) > 0).count()
    };
    for feeling in [Feeling::Joy, Feeling::Grief, Feeling::Fear, Feeling::Hope] {
        assert!(felt(feeling) > 0, "nobody feels {}", feeling.key());
    }
}

/// A chartered town's people come from the towns that exist: they bring their minds with them.
#[test]
fn the_people_of_a_chartered_town_have_a_mind() {
    let mut world = new_game(
        42,
        CampaignOptions {
            charters: true,
            ..ON
        },
    );
    while world.campaign().unwrap().charters().is_empty() {
        assert!(!world.finished(), "no charter in a century");
        world.advance_day();
    }
    let world = live(world, DAYS);
    let campaign = world.campaign().unwrap();
    let town = campaign.charters()[0].town;
    assert!(world.people().any(|(_, person)| person.town == town));
    for (id, _) in world.people() {
        assert!(campaign.mind(id).is_some(), "person {id}");
    }
}

/// Neither a character nor a judgement is a dice roll: the layer changes nobody's life.
#[test]
fn the_layer_rolls_no_dice() {
    let (with, without) = (game(9, 5, ON), game(9, 5, CampaignOptions::GAME));
    assert_eq!(replay::state_digest(&with), replay::state_digest(&without));
    for (id, _) in without.people() {
        assert_eq!(
            with.campaign().unwrap().life(id),
            without.campaign().unwrap().life(id)
        );
    }
}

#[test]
fn people_are_born_different() {
    let world = new_game(5, ON);
    let campaign = world.campaign().unwrap();
    for disposition in Disposition::ALL {
        let of = |id| campaign.mind(id).unwrap().born[disposition as usize];
        let levels = || world.people().map(|(id, _)| of(id));
        let (low, high) = (levels().min().unwrap(), levels().max().unwrap());
        assert!(
            low < 100 && high > 156,
            "{}: {low}-{high}",
            disposition.key()
        );
    }
}

#[test]
fn dispositions_and_feelings_have_a_key_and_a_spanish_name() {
    assert_eq!(Disposition::SelfEsteem.key(), "selfEsteem");
    assert_eq!(
        Disposition::ALL.map(Disposition::name)[..3],
        ["ambición", "amor propio", "disciplina"]
    );
    assert_eq!(Disposition::Honour.name(), "honra");
    assert_eq!(Feeling::Loneliness.key(), "loneliness");
    assert_eq!(
        Feeling::ALL.map(Feeling::name)[..3],
        ["alegría", "duelo", "miedo"]
    );
    assert_eq!(Feeling::Loneliness.name(), "soledad");
}

#[test]
fn the_data_file_is_listed() {
    assert!(rule_files::FILES
        .iter()
        .any(|(name, _)| *name == "data/people/psyche.json"));
}
