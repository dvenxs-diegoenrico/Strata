//! Goods (`campaign/goods.rs`): what homes and towns learn to make, in their own time.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind, GoodsStep, WorkshopKind};
use strata_sim::demo_world::{World, LONG_END_MONTH};
use strata_sim::replay;

const MONTH: u32 = 28;
const YEAR: u32 = 336;
const GOODS: CampaignOptions = CampaignOptions::GAME;

fn start(seed: u32, options: CampaignOptions) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

fn live(world: &mut World, days: u32) {
    for _ in 0..days {
        world.advance_day();
    }
}

#[test]
fn goods_is_on_in_the_game() {
    const { assert!(CampaignOptions::GAME.goods && CampaignOptions::ALL.goods) };
    assert!(start(42, CampaignOptions::GAME)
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
        assert_eq!(campaign.posts_enabled(), GOODS.posts);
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
    // The islands this was written on, before ties and the land and office careers joined the game. Without
    // those careers a first good hand comes in year 10 or 11, and on a few islands some weeks before the
    // tenth year ends; with them (`lore`) towns learn sooner.
    let before = CampaignOptions {
        ties: false,
        land: false,
        offices: false,
        lore: false,
        ..GOODS
    };
    for seed in 1..=4 {
        let mut world = start(seed, before);
        for _ in 0..10 * YEAR / MONTH {
            live(&mut world, MONTH);
            let campaign = world.campaign().unwrap();
            for town in 0..world.town_count() {
                assert_eq!(campaign.goods_step(town), GoodsStep::Home);
            }
        }
    }
}

/// Whether a piece of news is that of a town climbing or coming down a step.
fn tells_a_step(text: &str) -> bool {
    let rules = include_str!("../../../data/world/goods_rules.json");
    let rules: serde_json::Value = serde_json::from_str(rules).unwrap();
    let steps = rules["steps"].as_array().unwrap().iter();
    let mut news = steps.flat_map(|step| [&step["rises"], &step["falls"]]);
    news.any(|told| {
        let parts = told.as_str().unwrap().split_once("{town}");
        parts.is_some_and(|(before, after)| text.starts_with(before) && text.ends_with(after))
    })
}

/// A century, checked each month; when each founding town first reached the workshops, by month.
///
/// They get there five years apart on each of these islands as they were before daily bread, and on
/// three of the four in today's game: with an inner life as well, island 2 has its towns four years
/// apart. It is the only one of the first sixteen, whose mean is twenty.
#[test]
fn towns_reach_each_step_with_its_knowledge_and_in_their_own_time() {
    let before = CampaignOptions {
        daily_bread: false,
        ..GOODS
    };
    let apart = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for (seed, options) in (1..=4).flat_map(|seed| [(seed, before), (seed, GOODS)]) {
            let apart = &apart;
            scope.spawn(move || {
                let mut world = start(seed, options);
                let mut reached = vec![None; world.town_count()];
                let mut before = vec![GoodsStep::Home; world.town_count()];
                let mut deserted = vec![false; world.town_count()];
                let mut changes = 0;
                for month in 0..1_200 {
                    live(&mut world, MONTH - 1);
                    // The step is settled on the month's last day, and people can settle later that day.
                    let eve: Vec<bool> = world.towns().iter().map(|t| t.population == 0).collect();
                    live(&mut world, 1);
                    let campaign = world.campaign().unwrap();
                    for town in 0..world.town_count() {
                        let step = campaign.goods_step(town);
                        // A hamlet that got its charter this month starts where its techniques let it.
                        if town == before.len() {
                            before.push(step);
                            deserted.push(false);
                        }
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
                        // An abandoned town goes back without news, and whoever settles it again starts at
                        // the step its techniques allow, also without news.
                        let slept = eve.get(town).copied().unwrap_or(false);
                        let empty = slept || world.towns()[town].population == 0;
                        let settled_again = deserted[town] && !empty;
                        if step > before[town] && !settled_again {
                            assert!(step as u8 == before[town] as u8 + 1, "one step at a time");
                        }
                        changes += usize::from(step != before[town] && !empty && !settled_again);
                        deserted[town] = empty;
                        before[town] = step;
                        if step == GoodsStep::Workshops && town < reached.len() {
                            reached[town].get_or_insert(month);
                        }
                    }
                }
                // A town that never gets there in the century is the last of all.
                let years: Vec<u32> = reached.iter().map(|m| m.map_or(100, |m| m / 12)).collect();
                let (first, last) = (years.iter().min().unwrap(), years.iter().max().unwrap());
                if options.daily_bread {
                    println!("today, seed {seed}: {years:?}");
                    let far = usize::from(last - first >= 5);
                    apart.fetch_add(far, std::sync::atomic::Ordering::Relaxed);
                } else {
                    assert!(last - first >= 5, "seed {seed}: {years:?}");
                }
                // Each change is told once, and a rise names the discovery behind it.
                let campaign = world.campaign().unwrap();
                let told: Vec<_> = campaign
                    .events()
                    .filter(|e| e.kind == EventKind::Goods && tells_a_step(&e.text))
                    .collect();
                assert_eq!(told.len(), changes);
                assert!(told.iter().all(|e| {
                    let cause = campaign.events().nth(e.cause.unwrap()).unwrap();
                    cause.kind == EventKind::Discovery && cause.town == e.town
                }));
            });
        }
    });
    let apart = apart.into_inner();
    assert!(apart >= 3, "{apart} islands of four in today's game");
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

/// A game where every order that can be given is given, saved and loaded.
#[test]
fn orders_replay_to_the_same_world() {
    let mut world = start(3, GOODS);
    let mut given = [0; 4];
    for month in 0..60 * YEAR / MONTH {
        live(&mut world, MONTH);
        for town in 0..world.town_count() {
            for kind in WorkshopKind::ALL {
                given[0] += u32::from(world.order_workshop(town, kind, true).is_ok());
            }
            let of = month as usize + town;
            if of.is_multiple_of(60) {
                let kind = WorkshopKind::ALL[of / 60 % 3];
                given[1] += u32::from(world.order_workshop(town, kind, false).is_ok());
            }
            if of.is_multiple_of(36) {
                given[2] += u32::from(world.ban_brewing(town, true).is_ok());
            }
            if of % 36 == 6 {
                given[3] += u32::from(world.ban_brewing(town, false).is_ok());
            }
        }
    }
    assert!(given.iter().all(|&times| times > 0), "{given:?}");
    let coins = world.campaign().unwrap().total_coins();
    let loaded = replay::restore(&replay::encode(&world)).unwrap();
    assert_eq!(replay::state_digest(&loaded), replay::state_digest(&world));
    assert_eq!(loaded.campaign().unwrap().total_coins(), coins);
}
