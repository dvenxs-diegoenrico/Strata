//! What a save says of the inner life, and which are refused.
use super::*;
use std::fs;
use std::path::Path;
use strata_sim::demo_world::LONG_END_MONTH;
use strata_sim::hash::Hasher;
use strata_sim::replay::PSYCHE_LEVEL;

/// The first flag word, and the end of the twelve words of every save, where the optional ones
/// begin: the last month of a long game, the second flag word and the level of this layer.
const EXTRA: usize = 28;
const OPTIONAL: usize = 8 + 12 * 4;
const MORE: u32 = 1 << 31;
/// Bits of the second flag word.
const NECESSITY: u32 = 1;
const HANDS: u32 = 1 << 1;
const POSTS: u32 = 1 << 2;
const HOLDINGS: u32 = 1 << 3;
const GOODS: u32 = 1 << 4;
const PSYCHE: u32 = 1 << 5;
const PROMOTIONS: u32 = 1 << 6;
const SURPRISES: u32 = 1 << 7;
const CHILDHOOD: u32 = 1 << 8;
const DRIVE: u32 = 1 << 9;
const ERA_STEPS: u32 = 1 << 10;
const TEMPER: u32 = 1 << 13;
const PROVISION: u32 = 1 << 11;
/// What every new game carries in that word.
const GAME: u32 = NECESSITY
    | HOLDINGS
    | POSTS
    | HANDS
    | GOODS
    | DRIVE
    | ERA_STEPS
    | TEMPER
    | PROVISION
    | PROMOTIONS
    | SURPRISES
    | CHILDHOOD
    | CHILDHOOD_SURPRISES
    | TIES
    | LORE
    | DEALS
    | LANDLORDS
    | SURVIVAL
    | REFUGE
    | REMEMBRANCE
    | CUSTOMS
    | BOSSES
    | DAILY_BREAD
    | LODGERS;
const CHILDHOOD_SURPRISES: u32 = 1 << 12;
const TIES: u32 = 1 << 14;
const LORE: u32 = 1 << 15;
const DEALS: u32 = 1 << 16;
const LANDLORDS: u32 = 1 << 17;
const SURVIVAL: u32 = 1 << 18;
const REFUGE: u32 = 1 << 19;
const REMEMBRANCE: u32 = 1 << 20;
const CUSTOMS: u32 = 1 << 21;
const BOSSES: u32 = 1 << 22;
const DAILY_BREAD: u32 = 1 << 24;
const LODGERS: u32 = 1 << 26;

const OTHER_VERSION: &str = "La partida pertenece a otra versión de la simulación.";
const OTHER_LEVEL: &str = "La partida usa otra versión de la mente de los vecinos.";
const INVALID: &str = "Archivo de partida inválido.";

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

/// `game_one_flag_word.save` was written before any save had a second word of flags.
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
    // The game itself needs the word.
    assert_eq!(word(&bytes, OPTIONAL), GAME | PSYCHE);
    assert_eq!(word(&bytes, OPTIONAL + 4), PSYCHE_LEVEL);
    let (back, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, Fidelity::Verified);
    assert!(back.campaign().unwrap().psyche_enabled());
    assert_eq!(replay::state_digest(&back), replay::state_digest(&world));
    assert_eq!(replay::encode(&back), bytes);
}

/// The length of a long game, the second flag word and the level of the layer are all optional:
/// together they keep their order, every layer of the flag word shares it, and the commands after
/// them are still read.
#[test]
fn a_long_game_with_the_layer_round_trips() {
    let mut world = new_game(
        7,
        CampaignOptions {
            necessity: true,
            hands: true,
            posts: true,
            goods: true,
            promotions: true,
            choices: true,
            surprises: true,
            childhood: true,
            childhood_surprises: true,
            drive: true,
            era_steps: true,
            holdings: true,
            ties: true,
            ..ON
        },
    );
    world.use_end_month(LONG_END_MONTH).unwrap();
    let mut world = live(world, 30);
    let person = world.people().next().unwrap().0;
    world.follow(person).unwrap();
    let world = live(world, 1);
    let bytes = replay::encode(&world);
    assert_eq!(word(&bytes, OPTIONAL), LONG_END_MONTH);
    let all = GAME | POSTS | HOLDINGS | PSYCHE;
    assert_eq!(word(&bytes, OPTIONAL + 4), all);
    assert_eq!(word(&bytes, OPTIONAL + 8), PSYCHE_LEVEL);
    let (back, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, Fidelity::Verified);
    assert_eq!(back.end_month(), LONG_END_MONTH);
    let campaign = back.campaign().unwrap();
    assert!(campaign.necessity_enabled() && campaign.psyche_enabled());
    assert!(campaign.goods_enabled() && campaign.surprises_enabled());
    assert!(campaign.childhood_enabled() && campaign.childhood_surprises_enabled());
    assert_eq!(replay::encode(&back), bytes);
}

/// A game saved while somebody's card waits, on a day somebody died: whoever is left has not taken it in
/// yet, and the save has to come back to that very evening and go on from it the same.
#[test]
fn a_save_in_the_middle_of_a_day_that_waits_goes_on_the_same() {
    let mut world = live(new_game(7, ON), 20);
    let month = world.month();
    let grown = |&id: &usize| (16..30).contains(&world.person(id).age(month));
    let person = world.residents(0).find(grown).unwrap();
    world.follow(person).unwrap();
    let answer = |world: &mut World| {
        while world.waiting() {
            let id = world.campaign().unwrap().followed().unwrap();
            if world.moment(id).is_some() {
                world.answer(id, None).unwrap();
            } else {
                world.begin_year(id).unwrap();
            }
        }
    };
    let died_today = |world: &World| {
        let campaign = world.campaign().unwrap();
        let mut last = campaign.events().rev();
        last.by_ref()
            .take_while(|event| event.day == campaign.day())
            .any(|event| event.kind == EventKind::Death)
    };
    let end = world.tick() + 40 * DAYS * 24;
    loop {
        world.advance_day();
        let id = world.campaign().unwrap().followed().unwrap();
        if world.moment(id).is_some() && died_today(&world) {
            break;
        }
        assert!(world.tick() < end, "nobody died on a day that waited");
        answer(&mut world);
    }
    let bytes = replay::encode(&world);
    let (mut back, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, Fidelity::Verified);
    assert!(back.waiting());
    for _ in 0..3 {
        assert_eq!(replay::state_digest(&back), replay::state_digest(&world));
        for world in [&mut world, &mut back] {
            answer(world);
            world.advance_day();
        }
    }
    assert_eq!(replay::encode(&back), replay::encode(&world));
}

#[test]
fn a_bad_second_word_or_level_is_refused() {
    let bytes = replay::encode(&live(new_game(7, ON), 1));
    assert!(replay::restore(&bytes).is_ok());
<<<<<<< HEAD
    // From 26 on nobody has asked for a bit.
=======
    // From 27 on nobody has asked for a bit.
>>>>>>> origin/main
    for bit in 27..32 {
        let forged = with_word(&bytes, OPTIONAL, PSYCHE | 1 << bit);
        assert_eq!(replay::restore(&forged).err(), Some(OTHER_VERSION), "{bit}");
    }
    // The first word promises a second one that says nothing: no game writes that.
    let empty = with_word(&bytes, OPTIONAL, 0);
    assert_eq!(replay::restore(&empty).err(), Some(OTHER_VERSION));
    for level in [0, 1, 2, PSYCHE_LEVEL + 1, u32::MAX] {
        let forged = with_word(&bytes, OPTIONAL + 4, level);
        assert_eq!(replay::restore(&forged).err(), Some(OTHER_LEVEL), "{level}");
    }
}

/// A header cut short at any of its optional words is refused, not read past its end.
#[test]
fn a_header_cut_short_is_refused() {
    let bytes = replay::encode(&live(new_game(7, ON), 1));
    for (end, refusal) in [
        (OPTIONAL, OTHER_VERSION),
        (OPTIONAL + 3, OTHER_VERSION),
        (OPTIONAL + 4, INVALID),
        (OPTIONAL + 7, INVALID),
    ] {
        let cut = sealed(bytes[..end].to_vec());
        assert_eq!(replay::restore(&cut).err(), Some(refusal), "{end}");
    }
}
