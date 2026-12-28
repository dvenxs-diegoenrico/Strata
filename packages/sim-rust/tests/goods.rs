//! Goods (`campaign/goods.rs`): what homes and towns learn to make, in their own time.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind, GoodsStep};
use strata_sim::demo_world::{World, LONG_END_MONTH};
use strata_sim::replay;

const MONTH: u32 = 28;
const YEAR: u32 = 336;
const GOODS: CampaignOptions = CampaignOptions {
    goods: true,
    ..CampaignOptions::GAME
};

fn start(seed: u32, options: CampaignOptions) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

fn live(world: &mut World, days: u32) {
    for _ in 0..days {
        world.advance_day();
    }
}

#[test]
fn goods_is_off_in_the_game() {
    const { assert!(!CampaignOptions::GAME.goods && !CampaignOptions::ALL.goods) };
    assert!(!start(42, CampaignOptions::GAME)
        .campaign()
        .unwrap()
        .goods_enabled());
}

#[test]
fn a_save_remembers_goods() {
    for long in [false, true] {
        let mut world = start(42, GOODS);
        if long {
            world.use_end_month(LONG_END_MONTH).unwrap();
        }
        live(&mut world, 40);
        let loaded = replay::restore(&replay::encode(&world)).unwrap();
        let campaign = loaded.campaign().unwrap();
        assert!(campaign.goods_enabled() && campaign.hands_enabled());
        assert!(!campaign.posts_enabled());
        assert_eq!(loaded.end_month(), world.end_month());
        assert_eq!(replay::state_digest(&loaded), replay::state_digest(&world));
    }
}

#[test]
fn goods_brings_what_it_needs() {
    let only = CampaignOptions {
        goods: true,
        ..CampaignOptions::NONE
    };
    let world = start(42, only);
    let campaign = world.campaign().unwrap();
    assert!(campaign.goods_enabled() && campaign.hands_enabled());
    assert!(campaign.discoveries_enabled() && campaign.letters_enabled());
    assert!(campaign.ecology_enabled() && campaign.economy_enabled());
    assert!(replay::restore(&replay::encode(&world)).is_ok());
}

#[test]
fn nobody_sells_anything_at_the_start() {
    for seed in 1..=4 {
        let mut world = start(seed, GOODS);
        for _ in 0..10 * YEAR / MONTH {
            live(&mut world, MONTH);
            let campaign = world.campaign().unwrap();
            for town in 0..world.town_count() {
                assert_eq!(campaign.goods_step(town), GoodsStep::Home);
            }
        }
    }
}

/// A century, checked each month; when each town first reached the workshops, by month.
#[test]
fn towns_reach_each_step_with_its_knowledge_and_in_their_own_time() {
    std::thread::scope(|scope| {
        for seed in 1..=4 {
            scope.spawn(move || {
                let mut world = start(seed, GOODS);
                let mut reached = vec![None; world.town_count()];
                let mut before = vec![GoodsStep::Home; world.town_count()];
                let mut changes = 0;
                for month in 0..1_200 {
                    live(&mut world, MONTH);
                    let campaign = world.campaign().unwrap();
                    for town in 0..world.town_count() {
                        let step = campaign.goods_step(town);
                        let held = campaign.techniques(town);
                        // The year's discoveries are settled after the month's step: look the month after.
                        if month % 12 != 11 {
                            if step >= GoodsStep::GoodHand {
                                assert!(held.contains(&"agriculture.rotation"));
                            }
                            if step == GoodsStep::Workshops {
                                assert!(held.contains(&"trade.weights"));
                                assert!(held.contains(&"craft.iron_tools"));
                            }
                        }
                        if step > before[town] {
                            assert!(step as u8 == before[town] as u8 + 1, "one step at a time");
                        }
                        // An abandoned town goes back without news.
                        let empty = world.towns()[town].population == 0;
                        changes += usize::from(step != before[town] && !empty);
                        before[town] = step;
                        if step == GoodsStep::Workshops {
                            reached[town].get_or_insert(month);
                        }
                    }
                }
                // A town that never gets there in the century is the last of all.
                let years: Vec<u32> = reached.iter().map(|m| m.map_or(100, |m| m / 12)).collect();
                let (first, last) = (years.iter().min().unwrap(), years.iter().max().unwrap());
                assert!(last - first >= 5, "seed {seed}: {years:?}");
                // Each change is told once, and a rise names the discovery behind it.
                let campaign = world.campaign().unwrap();
                let told: Vec<_> = campaign
                    .events()
                    .filter(|e| {
                        e.kind == EventKind::Goods && !e.text.starts_with("El primer horno")
                    })
                    .collect();
                assert_eq!(told.len(), changes);
                assert!(told.iter().all(|e| {
                    let cause = campaign.events().nth(e.cause.unwrap()).unwrap();
                    cause.kind == EventKind::Discovery && cause.town == e.town
                }));
            });
        }
    });
}

#[test]
fn ovens_spread_slowly_and_no_coin_is_lost() {
    std::thread::scope(|scope| {
        for seed in 1..=4 {
            scope.spawn(move || {
                let mut world = start(seed, GOODS);
                let total = world.campaign().unwrap().total_coins();
                let mut share = [0; 3];
                let mut years = 0;
                for (at, until) in [5, 10, 30].into_iter().enumerate() {
                    while years < until {
                        live(&mut world, YEAR);
                        years += 1;
                        assert_eq!(world.campaign().unwrap().total_coins(), total);
                    }
                    let campaign = world.campaign().unwrap();
                    let (with, homes) = campaign.homes_with_ovens();
                    share[at] = with * 1_000 / homes;
                }
                assert!(share[0] < 100, "seed {seed}: {share:?}");
                assert!(
                    share[2] > share[1] && share[2] >= 50,
                    "seed {seed}: {share:?}"
                );
            });
        }
    });
}
