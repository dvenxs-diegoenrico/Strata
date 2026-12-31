//! Workshops that families own and run (`data/world/bosses.json`, option `bosses`): whole games. What
//! each boss does is tested in `campaign/goods/workshops/bosses`.
use strata_sim::campaign::{CampaignOptions, Concern, Difficulty, EventKind, MomentKind, Owner};
use strata_sim::demo_world::World;
use strata_sim::replay;

const YEAR: u32 = 336;
const SEEDS: [u32; 4] = [3, 4, 5, 10];

fn game(seed: u32) -> World {
    let options = CampaignOptions {
        bosses: true,
        // The four islands were picked before customs: with them, none asks its boss about anything but how to
        // run the shop in twelve years.
        customs: false,
        // Nor had the catch an owner: with it, the boss followed on island 10 comes to rule the town, and a ruler
        // who is followed waits for the player's orders (as on island 4, below).
        fish_trade: false,
        // With the rules of 2026-12-30 one of these owners comes to rule their town, and a ruler who is
        // followed waits for the player's orders: that history is not the one without a seat.
        charters: false,
        districts: false,
        mint: false,
        era_rules: false,
        ..CampaignOptions::GAME
    };
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

/// Each island in a thread of its own.
fn each<T: Send + 'static>(live: fn(u32) -> T) -> Vec<T> {
    each_of(SEEDS, live)
}

fn each_of<T: Send + 'static>(seeds: [u32; 4], live: fn(u32) -> T) -> Vec<T> {
    let islands = seeds.map(|seed| std::thread::spawn(move || live(seed)));
    islands.map(|island| island.join().unwrap()).into()
}

/// Somebody who runs a workshop of their own family's.
fn owner(world: &World) -> Option<usize> {
    let campaign = world.campaign().unwrap();
    let mut shops = (0..world.town_count()).flat_map(|town| campaign.workshops(town));
    shops.find_map(|shop| {
        let thing = &campaign.holdings()[shop.holding?];
        let theirs = matches!(thing.parts[0].owner, Owner::Person(_));
        shop.boss
            .filter(|&id| theirs && campaign.household_part(id, shop.holding.unwrap()) > 0)
    })
}

/// Lives until a family runs a workshop.
fn until_owned(world: &mut World) -> usize {
    for _ in 0..60 * YEAR {
        world.advance_day();
        if let Some(id) = owner(world) {
            return id;
        }
    }
    panic!("no family ran a workshop in sixty years");
}

#[test]
fn whoever_runs_a_workshop_is_asked_and_the_game_replays() {
    let asked = each(|seed| {
        let mut world = game(seed);
        let coins = world.campaign().unwrap().total_coins();
        let id = until_owned(&mut world);
        world.follow(id).unwrap();
        let (mut asked, mut turn) = ([0; 4], 0);
        for _ in 0..12 * YEAR {
            if !world.alive(id) {
                break;
            }
            while let Some(kind) = world.moment_kind(id) {
                let mut option = None;
                if let Some(Concern::Shop { matter, .. }) = world.concern(id) {
                    asked[matter as usize] += 1;
                    let card = world.moment(id).unwrap();
                    for text in [&card.situation]
                        .into_iter()
                        .chain(card.options.iter().map(|option| &option.cost))
                    {
                        assert!(!text.contains(['{', '}']), "{text}");
                        assert!(
                            !text.contains(" de el ") && !text.contains(" a el "),
                            "{text}"
                        );
                    }
                    turn += 1;
                    let free: Vec<usize> = (0..card.options.len())
                        .filter(|&n| card.options[n].blocked.is_none())
                        .collect();
                    option = Some(free[turn % free.len()]);
                    assert_eq!(kind, MomentKind::Shop);
                }
                world.answer(id, option).unwrap();
            }
            if world.year_due(id) {
                world.begin_year(id).unwrap();
            }
            world.advance_day();
        }
        assert_eq!(world.campaign().unwrap().total_coins(), coins);
        let again = replay::restore(&replay::encode(&world)).unwrap();
        assert_eq!(replay::state_digest(&again), replay::state_digest(&world));
        asked
    });
    let all = asked.iter().fold([0; 4], |mut all, one| {
        all.iter_mut().zip(one).for_each(|(all, one)| *all += one);
        all
    });
    assert!(all[0] >= 4, "how to run it: {all:?}");
    assert!(
        all.iter().sum::<u32>() > all[0],
        "and something else: {all:?}"
    );
}

#[test]
fn a_workshop_left_to_character_is_run_as_by_anybody() {
    // On island 4 that boss also rules the town, and a ruler who is followed waits for the player's orders.
    each_of([3, 5, 6, 10], |seed| {
        let mut left = game(seed);
        let id = until_owned(&mut left);
        let mut none = left.clone();
        left.follow(id).unwrap();
        for kind in left.campaign().unwrap().moment_kinds() {
            left.delegate(id, kind, true).unwrap();
        }
        for _ in 0..10 * YEAR {
            left.advance_day();
            none.advance_day();
            assert!(left.moment(id).is_none());
        }
        assert_eq!(replay::state_digest(&left), replay::state_digest(&none));
        let again = replay::restore(&replay::encode(&left)).unwrap();
        assert_eq!(replay::state_digest(&again), replay::state_digest(&left));
    });
}

/// Every event of the layer names who it is about and nobody is left with a mark in the text.
#[test]
fn what_happens_at_work_is_told_with_names() {
    each(|seed| {
        let mut world = game(seed);
        for _ in 0..50 * YEAR {
            world.advance_day();
        }
        let campaign = world.campaign().unwrap();
        let told: Vec<_> = campaign
            .events()
            .filter(|event| event.kind == EventKind::Work)
            .collect();
        assert!(!told.is_empty(), "seed {seed}");
        for event in campaign.events() {
            let text = &event.text;
            assert!(
                !text.contains(" de el ") && !text.contains(" a el "),
                "{text}"
            );
        }
        for event in told {
            assert!(!event.text.contains(['{', '}']), "{}", event.text);
            assert!(!event.actors.is_empty());
        }
    });
}
