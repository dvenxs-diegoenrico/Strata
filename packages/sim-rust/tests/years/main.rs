//! The year plan (`data/people/years.json`, option `choices`): the page a followed life gets each
//! birthday, and how what the player picks fills its weeks.
use strata_sim::campaign::{Activity, CampaignOptions, Difficulty};
use strata_sim::demo_world::World;
use strata_sim::replay;

mod page;
mod saves;

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions {
    choices: true,
    // The page alone. Childhood adds one leaning of its own (`childhood.rs`), and with the other layers
    // of decisions the adult of these islands does not live long enough.
    surprises: false,
    promotions: false,
    childhood: false,
    childhood_surprises: false,
    ..CampaignOptions::GAME
};

fn game(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

/// The first living person who fits, on the day of their birthday and with the page open. Moves the
/// world on a month at a time until there is one.
fn birthday(world: &mut World, fits: impl Fn(&World, usize) -> bool) -> usize {
    for _ in 0..60 {
        let month = world.month();
        let found = world
            .people()
            .find(|&(id, person)| {
                person.died.is_none() && (month as i32 - person.born) % 12 == 0 && fits(world, id)
            })
            .map(|(id, _)| id);
        if let Some(id) = found {
            world.follow(id).unwrap();
            return id;
        }
        for _ in 0..28 {
            world.advance_day();
        }
    }
    panic!("nobody fits in five years");
}

fn small_children(world: &World, id: usize) -> usize {
    let people = |id: usize| world.person(id);
    world
        .campaign()
        .unwrap()
        .life(id)
        .unwrap()
        .children
        .iter()
        .filter(|&&child| people(child).died.is_none() && people(child).age(world.month()) < 5)
        .count()
}

fn age(world: &World, id: usize) -> u32 {
    world.person(id).age(world.month())
}

fn coins(world: &World, id: usize) -> u64 {
    let campaign = world.campaign().unwrap();
    campaign
        .household(campaign.life(id).unwrap().household)
        .unwrap()
        .coins
}

fn labels(world: &World, id: usize) -> Vec<&'static str> {
    let page = world.year_page(id).unwrap();
    page.options.iter().map(|option| option.label).collect()
}

fn leaning(world: &World, id: usize, label: &str) -> strata_sim::campaign::LeaningOption {
    let page = world.year_page(id).unwrap();
    page.options
        .into_iter()
        .find(|option| option.label == label)
        .unwrap()
}

/// A prime adult on their birthday who will be fed and well for the whole year.
fn healthy_adult() -> (World, usize) {
    for seed in 1..20 {
        let mut world = game(seed, 0, ON);
        let id = birthday(&mut world, |world, id| {
            (30..45).contains(&age(world, id)) && small_children(world, id) == 0
        });
        let mut trial = replay::restore(&replay::encode(&world)).unwrap();
        let study = leaning(&trial, id, "Estudiar").index;
        trial.lean(id, study, true).unwrap();
        trial.begin_year(id).unwrap();
        let well = (0..DAYS - 1).all(|_| {
            trial.advance_day();
            let life = trial.campaign().unwrap().life(id).unwrap();
            life.hunger == 0 && life.condition.is_none() && life.died_day.is_none()
        });
        if well {
            return (world, id);
        }
    }
    panic!("nobody has a good year");
}

/// The days of the coming year on which a week of `label` is lived.
fn days_lived(world: &mut World, id: usize, label: &str) -> Vec<u32> {
    let mut days = Vec::new();
    for day in 1..DAYS {
        let before = leaning(world, id, label).lived;
        world.advance_day();
        if leaning(world, id, label).lived > before {
            days.push(day);
        }
    }
    days
}

#[test]
fn a_year_of_study_is_a_year_of_study() {
    let (mut world, id) = healthy_adult();
    let study = leaning(&world, id, "Estudiar").index;
    assert!(world.year_due(id));
    world.lean(id, study, true).unwrap();
    assert!(world.year_due(id), "a picked year still waits to begin");
    world.begin_year(id).unwrap();
    assert!(!world.year_due(id));
    let days = days_lived(&mut world, id, "Estudiar").len();
    // Whose weekly turn falls on the birthday itself lives their last week that day, and the count
    // of the new page starts at zero.
    let doing = |world: &World| world.campaign().unwrap().life(id).unwrap().activity;
    let before = doing(&world);
    world.advance_day();
    let last = before != Activity::Study && doing(&world) == Activity::Study;
    assert_eq!(days + usize::from(last), 10);
    assert!(world.year_due(id), "the birthday brings the next page");
    assert!(!leaning(&world, id, "Estudiar").chosen);
}

#[test]
fn weeks_are_spread_not_bunched() {
    let (mut world, id) = healthy_adult();
    let study = leaning(&world, id, "Estudiar").index;
    world.lean(id, study, true).unwrap();
    world.begin_year(id).unwrap();
    let days = days_lived(&mut world, id, "Estudiar");
    for window in days.windows(3) {
        assert!(window[2] - window[0] >= 28, "{days:?}");
    }
}

#[test]
fn nothing_fills_a_year_that_has_not_begun() {
    let (mut world, id) = healthy_adult();
    let study = leaning(&world, id, "Estudiar").index;
    world.lean(id, study, true).unwrap();
    assert_eq!(days_lived(&mut world, id, "Estudiar"), Vec::<u32>::new());
}

#[test]
fn an_unplanned_year_is_the_same_as_no_layer_for_the_plan() {
    let (mut opened, id) = healthy_adult();
    let mut closed = replay::restore(&replay::encode(&opened)).unwrap();
    for _ in 0..3 {
        opened.begin_year(id).unwrap();
        for _ in 0..DAYS {
            opened.advance_day();
            closed.advance_day();
        }
    }
    assert_eq!(replay::state_digest(&opened), replay::state_digest(&closed));
    let texts = |world: &World| -> Vec<String> {
        let events = world.campaign().unwrap().events();
        events.map(|event| event.text.clone()).collect()
    };
    assert_eq!(texts(&opened), texts(&closed));
}

#[test]
fn too_many_leanings_are_refused() {
    let (mut world, id) = healthy_adult();
    let study = leaning(&world, id, "Estudiar").index;
    let labor = leaning(&world, id, "Trabajar más").index;
    world.lean(id, study, true).unwrap();
    let before = replay::encode(&world);
    assert_eq!(world.lean(id, labor, true), Err("No te quedan días."));
    assert!(world.lean(id, study, true).is_err(), "picked twice");
    assert!(world.lean(id, labor, false).is_err(), "never picked");
    assert!(world.lean(id, 13, true).is_err(), "no such leaning");
    let play = 10;
    assert!(world.lean(id, play, true).is_err(), "not at this age");
    assert!(world.lean(id + 1, study, true).is_err(), "someone else");
    assert!(world.begin_year(id + 1).is_err());
    assert_eq!(replay::encode(&world), before, "a refusal leaves no trace");
    world.begin_year(id).unwrap();
    assert!(world.begin_year(id).is_err(), "begun twice");
}

#[test]
fn a_leaning_turned_off_gives_back_the_weeks_not_lived() {
    let (mut world, id) = healthy_adult();
    let study = leaning(&world, id, "Estudiar").index;
    world.lean(id, study, true).unwrap();
    world.begin_year(id).unwrap();
    for _ in 0..DAYS / 4 {
        world.advance_day();
    }
    let lived = leaning(&world, id, "Estudiar").lived;
    assert!((14..=21).contains(&lived), "{lived}");
    let left = world.year_page(id).unwrap().left_days;
    world.lean(id, study, false).unwrap();
    assert_eq!(world.year_page(id).unwrap().left_days, left + 70 - lived);
}

#[test]
fn following_another_life_ends_the_plan() {
    let (mut world, id) = healthy_adult();
    let study = leaning(&world, id, "Estudiar").index;
    world.lean(id, study, true).unwrap();
    world.begin_year(id).unwrap();
    let other = world.villager(0, Some(id)).unwrap();
    world.follow(other).unwrap();
    assert!(world.year_page(id).is_none());
    assert!(world.year_due(other), "a new life gets its page at once");
    world.follow(id).unwrap();
    assert!(!leaning(&world, id, "Estudiar").chosen);
}

/// Picks what fits this year, a different start each time, and begins it.
fn plan(world: &mut World, id: usize, turn: usize) {
    for step in 0..13 {
        // Refusals are part of the point: whatever the page blocks, the command refuses.
        let index = (step * 5 + turn) % 13;
        let page = world.year_page(id).unwrap();
        let open = page
            .options
            .iter()
            .any(|option| option.index == index && !option.chosen && option.blocked.is_none());
        assert_eq!(world.lean(id, index, true).is_ok(), open);
    }
    if world.year_due(id) {
        world.begin_year(id).unwrap();
    }
}

#[test]
fn coin_is_conserved_through_ten_planned_years() {
    let (mut world, mut id) = healthy_adult();
    let coins = world.campaign().unwrap().total_coins();
    for day in 0..10 * DAYS {
        if !world.alive(id) {
            id = world.villager(0, None).unwrap();
            world.follow(id).unwrap();
        }
        if world.year_due(id) {
            plan(&mut world, id, day as usize);
        }
        world.advance_day();
        if day % 28 == 0 {
            assert_eq!(world.campaign().unwrap().total_coins(), coins, "day {day}");
        }
    }
}

#[test]
fn a_year_with_nothing_to_choose_is_not_waited_for() {
    let mut world = game(3, 0, ON);
    let infant = birthday(&mut world, |world, id| {
        world.person(id).age(world.month()) < 2
    });
    for _ in 0..2 * DAYS {
        assert!(!world.year_due(infant), "{:?}", world.year_page(infant));
        let page = world.year_page(infant).unwrap();
        assert!(page.begun);
        world.advance_day();
        if world.person(infant).died.is_some() {
            return;
        }
    }
}

#[test]
fn the_first_summary_says_since_when() {
    for whole in [false, true] {
        let mut world = game(3, 0, ON);
        let id = birthday(&mut world, |world, id| {
            (25..40).contains(&world.person(id).age(world.month()))
        });
        if !whole {
            // Someone else for a while, and back two months later.
            for _ in 0..56 {
                world.advance_day();
            }
            let other = world.residents(0).find(|&other| other != id).unwrap();
            world.follow(other).unwrap();
            world.follow(id).unwrap();
        }
        world.begin_year(id).unwrap();
        for _ in 0..DAYS {
            world.advance_day();
            if world.year_due(id) {
                break;
            }
        }
        let page = world.year_page(id).unwrap();
        assert_eq!(page.whole_year, whole);
        let coins = page
            .last_year
            .iter()
            .find(|line| line.contains("En casa hay"));
        let since = ["cuando tomaste su vida había", "hace un año había"][usize::from(whole)];
        assert!(coins.unwrap().contains(since), "{coins:?}");
    }
}
