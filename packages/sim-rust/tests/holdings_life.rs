//! Living with property (`campaign/holdings`): every household has one roof, rents move coin and
//! make none, and the houses on the map are the houses in the record.
use std::collections::BTreeMap;
use strata_sim::campaign::{CampaignOptions, Difficulty, DwellingState, HoldingKind, Owner, Roof};
use strata_sim::demo_world::World;

const ON: CampaignOptions = CampaignOptions {
    holdings: true,
    ..CampaignOptions::GAME
};

const OFF: CampaignOptions = CampaignOptions {
    holdings: false,
    ..CampaignOptions::GAME
};

fn start(seed: u32, options: CampaignOptions) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

fn households(world: &World) -> BTreeMap<usize, usize> {
    let campaign = world.campaign().unwrap();
    let mut homes = BTreeMap::new();
    for town in 0..world.town_count() {
        for id in world.residents(town) {
            homes.insert(campaign.life(id).unwrap().household, town);
        }
    }
    homes
}

/// What a week leaves: whoever says they live in a house lives in one that stands, in their town,
/// and theirs if they say so; whoever lodges does it with somebody who has one.
fn check_roofs(world: &World, seed: u32) {
    let campaign = world.campaign().unwrap();
    let day = campaign.day();
    let homes = households(world);
    let mut inside: BTreeMap<usize, usize> = BTreeMap::new();
    let house_of = |home: usize| match campaign.roof(home) {
        Roof::Own(house) | Roof::Rented(house) => Some(house),
        _ => None,
    };
    for (&home, &town) in &homes {
        let house = match campaign.roof(home) {
            Roof::Rough => continue,
            Roof::Lodging(host) => {
                assert_ne!(host, home);
                assert_eq!(
                    homes.get(&host),
                    Some(&town),
                    "seed {seed} day {day}: {home}"
                );
                house_of(host).expect("a host has a house")
            }
            Roof::Own(house) | Roof::Rented(house) => house,
        };
        *inside.entry(house).or_default() += 1;
        let holding = &campaign.holdings()[house];
        assert_eq!((holding.kind, holding.gone), (HoldingKind::House, false));
        assert_eq!(holding.town, town, "seed {seed} day {day}: {home}");
        let mine = holding.parts.iter().any(|part| match part.owner {
            Owner::Person(id) => {
                let life = campaign.life(id).unwrap();
                life.death.is_none() && life.household == home
            }
            _ => false,
        });
        match campaign.roof(home) {
            Roof::Own(_) => assert!(mine, "seed {seed} day {day}: {home} owns no part"),
            Roof::Rented(_) => assert!(!mine, "seed {seed} day {day}: {home} rents its own"),
            _ => {}
        }
    }
    assert!(
        inside.values().all(|&n| n <= 2),
        "seed {seed} day {day}: {inside:?}"
    );
}

/// Each house drawn has one record of its own, in the same town and place.
fn check_view(world: &World, seed: u32) {
    let campaign = world.campaign().unwrap();
    let mut seen = std::collections::BTreeSet::new();
    for town in 0..world.town_count() {
        for dwelling in campaign.dwellings(town) {
            let id = dwelling.holding.expect("every house is somebody's") as usize;
            assert!(seen.insert(id), "seed {seed}: two houses are {id}");
            let holding = &campaign.holdings()[id];
            assert_eq!((holding.town, holding.place), (town, dwelling.place));
            assert!(!holding.gone);
        }
    }
    let kept = campaign.holdings().iter().enumerate();
    let kept = kept.filter(|(_, h)| h.kind == HoldingKind::House && !h.gone);
    assert!(kept.map(|(id, _)| id).eq(seen.into_iter()), "seed {seed}");
}

fn thirty_years(seed: u32) {
    let mut world = start(seed, ON);
    let coins = world.campaign().unwrap().total_coins();
    for day in 1..=30 * 336 {
        world.advance_day();
        if day % 28 == 0 {
            check_roofs(&world, seed);
            check_view(&world, seed);
            assert_eq!(
                world.campaign().unwrap().total_coins(),
                coins,
                "seed {seed}"
            );
        }
    }
    let campaign = world.campaign().unwrap();
    let homes = households(&world);
    let count = |test: fn(Roof) -> bool| homes.keys().filter(|&&h| test(campaign.roof(h))).count();
    let rough = count(|roof| roof == Roof::Rough);
    let rented = count(|roof| matches!(roof, Roof::Rented(_)));
    println!(
        "seed {seed}: {} households, {} own, {rented} rent, {} lodge, {rough} rough",
        homes.len(),
        count(|roof| matches!(roof, Roof::Own(_))),
        count(|roof| matches!(roof, Roof::Lodging(_))),
    );
    assert!(
        rough * 5 < homes.len(),
        "seed {seed}: {rough} of {} rough",
        homes.len()
    );
}

#[test]
fn every_household_has_exactly_one_roof_1() {
    thirty_years(1);
}

#[test]
fn every_household_has_exactly_one_roof_2() {
    thirty_years(2);
}

#[test]
fn every_household_has_exactly_one_roof_3() {
    thirty_years(3);
}

#[test]
fn every_household_has_exactly_one_roof_4() {
    thirty_years(4);
}

#[test]
fn without_the_layer_houses_are_as_before() {
    let mut world = start(1, OFF);
    for _ in 0..336 {
        world.advance_day();
    }
    let campaign = world.campaign().unwrap();
    for town in 0..world.town_count() {
        let houses = campaign.dwellings(town);
        assert!(houses.iter().all(|house| house.holding.is_none()));
        assert!(houses
            .iter()
            .any(|h| h.state(campaign.day()) == DwellingState::Standing));
    }
}

/// Sales, deaths, weddings, moves and fires for a century: no coin is lost, everything has an
/// owner, parts make a whole and land does change hands.
fn a_century(seed: u32) {
    let mut world = start(seed, ON);
    let coins = world.campaign().unwrap().total_coins();
    let fields = |world: &World| {
        let all = world.campaign().unwrap().holdings().iter();
        all.filter(|h| h.kind == HoldingKind::Field).count()
    };
    let land = fields(&world);
    for month in 1..=1_200 {
        for _ in 0..28 {
            world.advance_day();
        }
        let campaign = world.campaign().unwrap();
        assert_eq!(campaign.total_coins(), coins, "seed {seed} month {month}");
        for (id, holding) in campaign.holdings().iter().enumerate() {
            let parts = &holding.parts;
            assert!(
                (1..=4).contains(&parts.len()),
                "seed {seed} month {month}: {id}"
            );
            let whole: u32 = parts.iter().map(|part| u32::from(part.permille)).sum();
            assert_eq!(whole, 1_000, "seed {seed} month {month}: {id}");
            assert!(parts
                .windows(2)
                .all(|two| two[0].permille >= two[1].permille));
            for part in parts.iter().filter(|_| !holding.gone) {
                if let Owner::Person(owner) = part.owner {
                    let alive = campaign.life(owner).unwrap().death.is_none();
                    assert!(alive, "seed {seed} month {month}: {id} is a dead person's");
                }
            }
        }
        if month % 12 == 0 {
            check_roofs(&world, seed);
            check_view(&world, seed);
        }
    }
    assert_eq!(fields(&world), land);
    let campaign = world.campaign().unwrap();
    let told = |words: &str| campaign.events().filter(|e| e.text.contains(words)).count();
    let [sold, inherited] = ["vende un campo", "heredan"].map(told);
    println!("seed {seed}: {sold} fields sold, {inherited} estates");
    assert!(
        sold > 10 && inherited > 10,
        "seed {seed}: {sold} {inherited}"
    );
}

#[test]
fn a_century_of_property_loses_nothing_1() {
    a_century(1);
}

#[test]
fn a_century_of_property_loses_nothing_2() {
    a_century(2);
}

#[test]
fn a_century_of_property_loses_nothing_3() {
    a_century(3);
}
