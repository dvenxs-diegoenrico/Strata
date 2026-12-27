//! Shared decisions and the adult year: the `choices` layer (`campaign/years.rs`).
use strata_sim::campaign::{Activity, CampaignOptions, Difficulty, YearPage};
use strata_sim::demo_world::World;
use strata_sim::{lab, replay};

const DAYS: u32 = 336;

fn game(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

#[test]
fn the_layer_is_off_in_the_game() {
    const { assert!(!CampaignOptions::GAME.choices && !CampaignOptions::ALL.choices) };
}

#[test]
fn a_save_remembers_the_layer() {
    let on = CampaignOptions {
        choices: true,
        ..CampaignOptions::GAME
    };
    for options in [on, CampaignOptions::GAME] {
        let world = game(3, 1, options);
        let back = replay::restore(&replay::encode(&world)).unwrap();
        assert_eq!(back.campaign().unwrap().choices_enabled(), options.choices);
        assert_eq!(replay::state_digest(&back), replay::state_digest(&world));
    }
}

#[test]
fn the_lab_can_switch_the_layer_on_alone() {
    let options = lab::parse_rules("choices").unwrap();
    assert_eq!(options.names(), ["choices"]);
    let code = lab::share_code(3, &options);
    assert_eq!(lab::parse_share_code(&code).unwrap(), (3, options));
}

fn choices() -> World {
    let options = CampaignOptions {
        choices: true,
        ..CampaignOptions::GAME
    };
    game(3, 6, options)
}

/// Follows the first living person who fits, and opens their page.
fn page_of(world: &mut World, fits: impl Fn(&World, usize) -> bool) -> YearPage {
    let person = (0..world.population() + world.deaths() as usize)
        .find(|&id| world.person(id).died.is_none() && fits(world, id))
        .expect("someone on the island fits");
    world.follow(person).unwrap();
    world
        .year_page(person)
        .expect("the followed life has a page")
}

fn age(world: &World, id: usize) -> u32 {
    world.person(id).age(world.month())
}

fn small_children(world: &World, id: usize) -> usize {
    let life = world.campaign().unwrap().life(id).unwrap();
    life.children
        .iter()
        .filter(|&&child| world.person(child).died.is_none() && age(world, child) < 5)
        .count()
}

#[test]
fn free_days_shrink_with_small_children() {
    let mut world = choices();
    for (children, weeks) in [(0, 18), (2, 12)] {
        let page = page_of(&mut world, |world, id| {
            (30..50).contains(&age(world, id)) && small_children(world, id) == children
        });
        assert_eq!(page.free_days, weeks * 7, "{children} small children");
        assert_eq!(page.left_days, page.free_days);
        assert!(!page.begun && page.last_year.is_empty());
        assert!(page.options.iter().all(|option| !option.chosen));
    }
}

#[test]
fn a_page_offers_only_what_that_age_can_do() {
    let mut world = choices();
    let labels = |page: &YearPage| page.options.iter().map(|o| o.label).collect::<Vec<_>>();
    let adult = page_of(&mut world, |world, id| age(world, id) == 30);
    assert_eq!(adult.age, 30);
    assert!(labels(&adult).contains(&"Estudiar") && !labels(&adult).contains(&"Jugar"));
    let child = page_of(&mut world, |world, id| age(world, id) == 8);
    assert!(labels(&child).contains(&"Jugar") && !labels(&child).contains(&"Estudiar"));
    for page in [adult, child] {
        for option in page.options {
            assert_eq!(option.days % 7, 0);
            if option.days > page.left_days {
                assert!(option.blocked.is_some(), "{} does not fit", option.label);
            }
        }
    }
}

#[test]
fn nobody_else_gets_a_page() {
    let mut world = choices();
    let (mine, other) = (
        world.villager(0, None).unwrap(),
        world.villager(1, None).unwrap(),
    );
    assert!(world.year_page(mine).is_none(), "nobody is followed yet");
    world.follow(mine).unwrap();
    assert!(world.year_page(mine).is_some());
    assert!(world.year_page(other).is_none(), "not the followed life");
    assert!(world.year_page(usize::MAX).is_none());
    while world.person(mine).died.is_none() && !world.finished() {
        world.advance_day();
    }
    assert!(world.year_page(mine).is_none(), "the dead plan nothing");

    let mut off = game(3, 1, CampaignOptions::GAME);
    off.follow(mine).unwrap();
    assert!(off.year_page(mine).is_none(), "no layer, no page");
}

#[test]
fn every_leaning_names_a_real_activity() {
    let data: serde_json::Value =
        serde_json::from_str(include_str!("../../../data/people/years.json")).unwrap();
    let leanings = data["leanings"].as_array().unwrap();
    assert_eq!(leanings.len(), 13);
    for leaning in leanings {
        let key = leaning["activity"].as_str().unwrap();
        assert!(Activity::ALL.iter().any(|a| a.key() == key), "{key}");
        for text in ["label", "gives"] {
            assert!(!leaning[text].as_str().unwrap().is_empty(), "{key} {text}");
        }
    }
}
