//! Land careers (`data/world/careers_land.json`): five ladders beside the four base ones, chosen
//! with the town's terrain, with farming and fishing skill raising food.
use strata_sim::campaign::{all_track_count, track_count, track_name, CampaignOptions, Difficulty};
use strata_sim::demo_world::{World, TOWN_COUNT};
use strata_sim::replay;

const DAYS: u32 = 336;
/// Every rule but the careers of the land and of the town, and what they teach.
const PLAIN: CampaignOptions = CampaignOptions {
    land: false,
    offices: false,
    lore: false,
    survival: false,
    refuge: false,
    ..CampaignOptions::ALL
};
const LAND: CampaignOptions = CampaignOptions {
    land: true,
    ..PLAIN
};

fn run(seed: u32, days: u32, options: CampaignOptions) -> World {
    let mut world = World::new_campaign_with_options(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..days {
        world.advance_day();
    }
    world
}

#[test]
fn the_data_adds_five_land_ladders_after_the_base_four() {
    assert_eq!(track_count(), 4);
    assert_eq!(all_track_count(), 19);
    let names: Vec<_> = (4..9).map(track_name).collect();
    assert_eq!(
        names,
        ["Labranza", "Pastoreo", "Pesca", "Bosque", "Minería"]
    );
}

#[test]
fn without_the_layer_a_game_only_knows_the_base_ladders() {
    let world = run(7, 2 * DAYS, PLAIN);
    let campaign = world.campaign().unwrap();
    assert!(!campaign.land_enabled());
    assert_eq!(campaign.track_total(), 4);
    assert_eq!(campaign.rank_histogram().len(), 4);
    let (harvest, catch) = campaign.land_food(&world);
    assert_eq!(harvest[..TOWN_COUNT], [1_000; TOWN_COUNT]);
    assert_eq!(catch[..TOWN_COUNT], [1_000; TOWN_COUNT]);
    let anyone = world
        .people()
        .find(|&(id, p)| p.died.is_none() && campaign.job(id).is_some_and(|job| job.rank == 1))
        .map(|(id, _)| id)
        .unwrap();
    let mut world = world;
    assert_eq!(world.choose_track(anyone, 4), Err("Oficio desconocido."));
}

#[test]
fn with_the_layer_many_adults_work_the_land_and_food_rises() {
    let world = run(11, 10 * DAYS, LAND);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.track_total(), 9);
    let histogram = campaign.rank_histogram();
    let members: Vec<u32> = histogram.iter().map(|row| row.iter().sum()).collect();
    let land: u32 = members[4..].iter().sum();
    let all: u32 = members.iter().sum();
    assert!(
        land * 10 >= all * 3,
        "land ladders hold at least 30 %: {members:?}"
    );
    assert_eq!(
        (4..9).max_by_key(|&t| members[t]),
        Some(4),
        "farming is the largest land ladder: {members:?}"
    );
    assert!(
        members[4] > 0 && members[2..4].iter().all(|&m| m > 0),
        "{members:?}"
    );
    // Every land ladder with members has the pyramid shape at its foot.
    for (track, row) in histogram.iter().enumerate().skip(4) {
        if members[track] >= 20 {
            assert!(row[0] >= row[1] && row[1] >= row[2], "{track}: {row:?}");
        }
    }
    let (harvest, _) = campaign.land_food(&world);
    assert!(harvest.iter().any(|&h| h > 1_000), "{harvest:?}");
    assert!(harvest.iter().all(|&h| (1_000..=1_080).contains(&h)));
}

#[test]
fn land_careers_never_mint_or_burn_money() {
    let start = World::new_campaign_with_options(4, 1_100, Difficulty::Gentle, LAND)
        .campaign()
        .unwrap()
        .total_coins();
    let world = run(4, 20 * DAYS, LAND);
    assert_eq!(world.campaign().unwrap().total_coins(), start);
}

#[test]
fn a_land_game_replays_exactly_with_a_choice_of_the_ninth_ladder() {
    let mut world = run(42, 60, LAND);
    let person = world
        .people()
        .find(|&(id, p)| {
            p.died.is_none()
                && world
                    .campaign()
                    .unwrap()
                    .job(id)
                    .is_some_and(|job| job.rank == 1 && job.track != 8)
        })
        .map(|(id, _)| id)
        .unwrap();
    world.choose_track(person, 8).unwrap();
    for _ in 0..400 {
        world.advance_day();
    }
    let bytes = replay::encode(&world);
    let restored = replay::restore(&bytes).unwrap();
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(b.land_enabled());
    assert_eq!(a.rank_histogram(), b.rank_histogram());
    assert_eq!(a.job(person), b.job(person));
    assert!(a.events().eq(b.events()));
    assert_eq!(replay::encode(&restored), bytes);
}

#[test]
fn the_layer_changes_history_only_when_it_is_on() {
    let plain = run(9, DAYS, PLAIN);
    let land = run(9, DAYS, LAND);
    assert_ne!(
        plain.campaign().unwrap().rank_histogram().len(),
        land.campaign().unwrap().rank_histogram().len()
    );
    // A save without the layer reads back without it.
    let restored = replay::restore(&replay::encode(&plain)).unwrap();
    assert!(!restored.campaign().unwrap().land_enabled());
}
