use strata_sim::calendar::{DAYS_PER_MONTH, MONTHS_PER_YEAR};
use strata_sim::campaign::{CampaignOptions, DeathCause, Difficulty};
use strata_sim::demo_world::{World, TOWN_COUNT};

const DAYS_PER_YEAR: u32 = DAYS_PER_MONTH * MONTHS_PER_YEAR;

fn game(seed: u32) -> World {
    World::new_campaign_with_options(seed, 1_100, Difficulty::Gentle, CampaignOptions::ALL)
}

fn run(world: &mut World, years: u32) {
    for _ in 0..years * DAYS_PER_YEAR {
        world.advance_day();
    }
}

#[test]
fn the_series_has_one_row_per_closed_month() {
    let mut world = game(42);
    run(&mut world, 5);
    let series = world.campaign().unwrap().economy_series();
    assert_eq!(series.len(), 60);
    for (i, row) in series.iter().enumerate() {
        assert_eq!(row.month, i as u32 + 1, "rows follow the calendar");
        for town in 0..TOWN_COUNT {
            assert!(row.price[town] >= 20, "no price under the floor");
            assert!(
                row.demand[town] > 0,
                "month {} town {town} had no demand",
                row.month
            );
        }
    }
    let harvest: u64 = series[5..8].iter().flat_map(|row| row.produced).sum();
    assert!(harvest > 0, "the first harvest season produced nothing");
}

#[test]
fn reserve_days_follow_the_store_and_the_consumption() {
    let mut world = game(42);
    run(&mut world, 2);
    let row = world.campaign().unwrap().economy_series()[23];
    for town in 0..TOWN_COUNT {
        let expected = row.stock[town] * u64::from(DAYS_PER_MONTH) / row.demand[town];
        assert_eq!(row.reserve_days(town), expected);
        assert!(expected > 0);
    }
}

#[test]
fn reading_the_series_does_not_disturb_the_simulation() {
    let mut quiet = game(7);
    let mut curious = game(7);
    for day in 0..8 * DAYS_PER_YEAR {
        quiet.advance_day();
        curious.advance_day();
        if day % DAYS_PER_MONTH == 0 {
            let campaign = curious.campaign().unwrap();
            let _ = (campaign.economy_series().len(), campaign.hunger_deaths());
        }
    }
    assert_eq!(quiet.towns(), curious.towns());
    assert_eq!(
        quiet.campaign().unwrap().economy_series(),
        curious.campaign().unwrap().economy_series()
    );
    assert_eq!(
        quiet.campaign().unwrap().events().collect::<Vec<_>>(),
        curious.campaign().unwrap().events().collect::<Vec<_>>()
    );
}

#[test]
fn every_hunger_death_is_classified_once() {
    let mut world = game(42);
    run(&mut world, 40);
    let campaign = world.campaign().unwrap();
    let starved = (0..world.people().len())
        .filter(|&id| campaign.life(id).unwrap().death == Some(DeathCause::Hunger))
        .count() as u32;
    let by_town: u32 = (0..TOWN_COUNT)
        .map(|t| campaign.town_deaths(t).hunger)
        .sum();
    let classified = campaign.hunger_deaths();
    assert!(
        starved > 50,
        "the fixture needs hunger deaths (got {starved})"
    );
    assert_eq!(by_town, starved);
    assert_eq!(classified.no_grain + classified.unaffordable, starved);
}

#[test]
fn the_price_response_counts_every_town_year_at_most_once() {
    let mut world = game(42);
    run(&mut world, 30);
    let r = world.campaign().unwrap().price_response();
    assert!(r.drought_years > 0, "the fixture needs a drought");
    assert!(r.drought_rises <= r.drought_years && r.good_falls <= r.good_years);
    assert!(r.drought_years + r.good_years <= 29 * TOWN_COUNT as u32);
    assert!(r.scarce_months + r.plenty_months <= 360 * TOWN_COUNT as u32);
}

#[test]
fn the_real_wage_is_what_the_fields_gave_per_worker() {
    // Without herds: their milk and meat enter the store too, and no field worker grew them.
    let options = CampaignOptions {
        husbandry: false,
        ..CampaignOptions::ALL
    };
    let mut world = World::new_campaign_with_options(42, 1_100, Difficulty::Gentle, options);
    run(&mut world, 10);
    let campaign = world.campaign().unwrap();
    for row in campaign.economy_series() {
        for town in 0..TOWN_COUNT {
            assert!(
                row.grown[town] >= row.produced[town],
                "stored more than grew"
            );
            assert!(row.field_workers(town) > 0);
            // Between a third of a ration and ten: the scale of a hand-tilled field.
            assert!((33..1_000).contains(&row.real_wage(town)), "{row:?}");
        }
    }
}
