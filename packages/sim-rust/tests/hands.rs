//! Hands (`campaign/hands.rs`): a town's workers shared among fields, sea, woods, works and watch.
use strata_sim::campaign::{Area, CampaignOptions, Difficulty, FoodReport};
use strata_sim::demo_world::{World, LONG_END_MONTH};
use strata_sim::hash::Hasher;
use strata_sim::replay;

/// Offset of the first extra flag word in a layout-2 save, and of the first word after the header.
const EXTRA: usize = 28;
const HEADER: usize = 8 + 12 * 4;
const MORE_FLAGS: u32 = 1 << 31;
const YEAR: u32 = 336;
/// The game without hands, nor the goods that need them, nor the decisions, whose flags are in the
/// same word of a save.
const PLAIN: CampaignOptions = CampaignOptions {
    hands: false,
    posts: false,
    holdings: false,
    goods: false,
    choices: false,
    surprises: false,
    promotions: false,
    childhood: false,
    childhood_surprises: false,
    // Its level is one more word of the header, which these tests count.
    psyche: false,
    ..CampaignOptions::GAME
};
const HANDS: CampaignOptions = CampaignOptions {
    hands: true,
    ..PLAIN
};
const BOTH: CampaignOptions = CampaignOptions {
    posts: true,
    ..PLAIN
};

fn start(seed: u32, options: CampaignOptions) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

fn live(world: &mut World, days: u32) {
    for _ in 0..days {
        world.advance_day();
    }
}

fn word(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

/// The save with a word changed or cut, and its checksum made good again.
fn resealed(bytes: &[u8], change: impl FnOnce(&mut Vec<u8>)) -> Vec<u8> {
    let mut data = bytes[..bytes.len() - 8].to_vec();
    change(&mut data);
    for part in Hasher::default().bytes(&data).digest_parts() {
        data.extend_from_slice(&part.to_le_bytes());
    }
    data
}

#[test]
fn hands_and_posts_are_on_in_the_game() {
    const { assert!(CampaignOptions::GAME.hands && CampaignOptions::GAME.posts) };
    const { assert!(CampaignOptions::ALL.hands && CampaignOptions::ALL.posts) };
}

#[test]
fn a_save_remembers_both_layers() {
    for (options, hands, posts) in [
        (PLAIN, false, false),
        (HANDS, true, false),
        (BOTH, true, true),
    ] {
        for long in [false, true] {
            let mut world = start(42, options);
            if long {
                world.use_end_month(LONG_END_MONTH).unwrap();
            }
            live(&mut world, 40);
            let loaded = replay::restore(&replay::encode(&world)).unwrap();
            let campaign = loaded.campaign().unwrap();
            assert_eq!(campaign.hands_enabled(), hands);
            assert_eq!(campaign.posts_enabled(), posts);
            assert_eq!(loaded.end_month(), world.end_month());
            assert_eq!(replay::state_digest(&loaded), replay::state_digest(&world));
        }
    }
}

#[test]
fn hands_bring_the_layers_they_need() {
    let world = start(
        42,
        CampaignOptions {
            posts: true,
            ..CampaignOptions::NONE
        },
    );
    let campaign = world.campaign().unwrap();
    assert!(campaign.hands_enabled() && campaign.state_enabled() && campaign.justice_enabled());
    assert!(campaign.polity_enabled() && campaign.ecology_enabled());
    assert!(replay::restore(&replay::encode(&world)).is_ok());
}

#[test]
fn a_save_without_them_has_no_second_word() {
    // Necessity, drive, era steps, temper, provision, ties, lore, remembrance, daily bread and the fish with an owner, part of the game, are flags of the second word: a save
    // without that word is a game without them either.
    let plain = CampaignOptions {
        necessity: false,
        drive: false,
        era_steps: false,
        ties: false,
        survival: false,
        refuge: false,
        temper: false,
        provision: false,
        lore: false,
        remembrance: false,
        daily_bread: false,
        customs: false,
        fish_trade: false,
        ..PLAIN
    };
    let mut world = start(42, plain);
    live(&mut world, 1);
    let bytes = replay::encode(&world);
    assert_eq!(word(&bytes, EXTRA) & MORE_FLAGS, 0);
    assert_eq!(bytes.len(), HEADER + 8);
    let mut world = start(42, HANDS);
    live(&mut world, 1);
    let bytes = replay::encode(&world);
    assert_ne!(word(&bytes, EXTRA) & MORE_FLAGS, 0);
    assert_eq!(bytes.len(), HEADER + 4 + 8);
    assert_eq!(
        word(&bytes, HEADER),
1 << 24 | 1 << 23 | 1 << 21 | 1 << 20 | 1 << 19 | 1 << 18 | 1 << 15 | 1 << 14 | 1 << 13 | 1 << 11 | 1 << 10 | 1 << 9 | 2 | 1,
        "hands, and the game's necessity, drive, era steps, temper, provision, ties, lore, fending, shelter, remembrance, customs, the fish with an owner and daily bread"
    );
}

#[test]
fn a_second_word_that_makes_no_sense_is_refused() {
    let bytes = replay::encode(&start(42, HANDS));
    let with = |value: u32| {
        resealed(&bytes, |data| {
            data[HEADER..HEADER + 4].copy_from_slice(&value.to_le_bytes());
        })
    };
    assert!(replay::restore(&with(2)).is_ok());
    // An unknown layer, nothing at all, and posts without the hands they run.
    for value in [2 | 1 << 30, 0, 4] {
        assert!(replay::restore(&with(value)).is_err(), "{value}");
    }
}

#[test]
fn a_second_word_cut_short_is_refused() {
    let bytes = replay::encode(&start(42, HANDS));
    for left in 0..4 {
        let cut = resealed(&bytes, |data| data.truncate(HEADER + left));
        assert!(replay::restore(&cut).is_err(), "{left}");
    }
}

/// Everything a day leaves behind that the layer could have touched.
fn day_of(world: &World) -> (Vec<FoodReport>, Vec<u64>, u64, usize) {
    let campaign = world.campaign().unwrap();
    let towns = 0..campaign.town_count();
    (
        towns
            .clone()
            .map(|t| campaign.food_report(t).unwrap())
            .collect(),
        towns
            .flat_map(|t| [campaign.treasury(t), campaign.watch_level(t)])
            .collect(),
        campaign.total_coins(),
        campaign.events().count(),
    )
}

#[test]
fn default_shares_change_nothing() {
    for seed in 1..=4 {
        let mut plain = start(seed, PLAIN);
        let mut shared = start(seed, HANDS);
        shared.quiet_rulers(true);
        for day in 0..5 * YEAR {
            plain.advance_day();
            shared.advance_day();
            assert_eq!(day_of(&plain), day_of(&shared), "seed {seed}, day {day}");
        }
        assert_eq!(replay::state_digest(&plain), replay::state_digest(&shared));
    }
}

#[test]
fn shares_add_up_and_follow_the_coast() {
    for seed in 1..=4 {
        let world = start(seed, HANDS);
        let campaign = world.campaign().unwrap();
        for town in 0..campaign.town_count() {
            let shares = campaign.shares(town);
            assert_eq!(shares.iter().sum::<u32>(), 1_000);
            assert!(shares.iter().all(|share| share % 2 == 0));
            assert_eq!(shares, campaign.default_shares(town));
            let fish = campaign.terrain().towns[town].yields.fish;
            assert_eq!(shares[Area::Sea as usize], (fish / 45).min(15) * 10);
        }
    }
}

#[test]
fn a_town_without_sea_sends_nobody_there() {
    let (world, town) = (1..60)
        .find_map(|seed| {
            let world = start(seed, HANDS);
            let terrain = world.campaign().unwrap().terrain();
            let town = terrain.towns.iter().position(|t| t.yields.fish < 45)?;
            Some((world, town))
        })
        .expect("an inland town");
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.shares(town)[Area::Sea as usize], 0);
    assert_eq!(campaign.area_yield(town, Area::Sea), 0);
    assert_eq!(campaign.area_yield(town, Area::Fields), 1_000);
}

#[test]
fn everyone_works_somewhere() {
    let mut world = start(42, HANDS);
    live(&mut world, YEAR);
    let campaign = world.campaign().unwrap();
    for town in 0..campaign.town_count() {
        let roster = campaign.area_roster(&world, town);
        let shares = campaign.shares(town);
        for area in Area::ALL {
            let hands = roster.iter().filter(|(_, a)| *a == area).count();
            let due = roster.len() * shares[area as usize] as usize;
            assert!(
                (hands * 1_000).abs_diff(due) <= 4_000,
                "{area:?}: {hands} of {} for {}",
                roster.len(),
                shares[area as usize]
            );
        }
        for &(person, area) in roster.iter().step_by(17) {
            assert_eq!(campaign.area_of(&world, person), Some(area));
        }
    }
    let child = world
        .people()
        .find(|&(id, p)| campaign.life(id).unwrap().death.is_none() && p.age(world.month()) < 8)
        .unwrap();
    assert_eq!(campaign.area_of(&world, child.0), None);
}

const MONTH: u32 = 28;

/// A game with a ruled town, its shares and the same shares with `moved` permille taken from the
/// fields to an area.
fn ruled(seed: u32, area: Area, moved: u32) -> (World, usize, [u32; 5], [u32; 5]) {
    let mut world = start(seed, HANDS);
    world.quiet_rulers(true);
    live(&mut world, 3 * MONTH);
    let campaign = world.campaign().unwrap();
    let town = (0..campaign.town_count())
        .find(|&t| campaign.seat(t).is_some() && campaign.shares(t)[1] > 0)
        .unwrap();
    let before = campaign.shares(town);
    let mut after = before;
    after[0] -= moved;
    after[area as usize] += moved;
    (world, town, before, after)
}

#[test]
fn hands_move_slowly() {
    let (mut world, town, before, after) = ruled(1, Area::Sea, 300);
    world.set_hands(town, after).unwrap();
    assert_eq!(world.campaign().unwrap().shares(town), before);
    for month in 1..=6 {
        live(&mut world, MONTH);
        let shares = world.campaign().unwrap().shares(town);
        assert_eq!(shares.iter().sum::<u32>(), 1_000);
        assert_eq!(before[0] - shares[0], 50 * month);
    }
    live(&mut world, MONTH);
    assert_eq!(world.campaign().unwrap().shares(town), after);
}

#[test]
fn bad_orders_are_refused_and_not_recorded() {
    let (mut world, town, before, _) = ruled(1, Area::Works, 0);
    let bytes = replay::encode(&world);
    let [fields, sea, woods, works, watch] = before;
    for bad in [
        [fields - 10, sea, woods, works, watch],
        [fields - 5, sea, woods, works + 5, watch],
        [200, sea, woods, works + fields - 200, watch],
        [u32::MAX, sea, woods, works, watch],
    ] {
        assert!(world.set_hands(town, bad).is_err(), "{bad:?}");
    }
    assert!(world.set_hands(99, before).is_err());
    assert!(world.force_labour(99, true).is_err());
    assert!(world.force_labour(town, false).is_err(), "already so");
    assert_eq!(replay::encode(&world), bytes);
    let mut plain = start(1, PLAIN);
    live(&mut plain, 3 * MONTH);
    assert!(plain.set_hands(town, before).is_err());
    assert!(plain.force_labour(town, true).is_err());
}

#[test]
fn a_town_without_sea_cannot_send_hands_there() {
    let (mut world, town) = (1..60)
        .find_map(|seed| {
            let world = start(seed, HANDS);
            let terrain = world.campaign().unwrap().terrain();
            let town = terrain.towns.iter().position(|t| t.yields.fish < 45)?;
            Some((world, town))
        })
        .unwrap();
    live(&mut world, MONTH);
    let mut shares = world.campaign().unwrap().shares(town);
    shares[0] -= 10;
    shares[1] += 10;
    assert_eq!(
        world.set_hands(town, shares),
        Err("Este pueblo no tiene mar donde pescar.")
    );
}

#[test]
fn orders_replay_to_the_same_world() {
    let (mut world, town, _, after) = ruled(1, Area::Woods, 70);
    // A save knows nothing of quiet: rulers act from here on in both.
    world = replay::restore(&replay::encode(&world)).unwrap();
    world.set_hands(town, after).unwrap();
    live(&mut world, 40);
    world.force_labour(town, true).unwrap();
    live(&mut world, 60);
    world.force_labour(town, false).unwrap();
    live(&mut world, 60);
    let (loaded, fidelity) = replay::restore_checked(&replay::encode(&world)).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    let (a, b) = (world.campaign().unwrap(), loaded.campaign().unwrap());
    assert!(a.events().eq(b.events()));
    assert_eq!(a.shares(town), b.shares(town));
    assert_eq!(a.hand_orders(town), b.hand_orders(town));
}
