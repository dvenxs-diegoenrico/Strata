//! Office careers (`data/world/careers_offices.json`): ten State and Force ladders after the land
//! ones, each limited to a share of a town's adults and open only with the layer it serves.
use strata_sim::campaign::{all_track_count, track_name, CampaignOptions, Difficulty};
use strata_sim::demo_world::{World, TOWN_COUNT};
use strata_sim::replay;

const DAYS: u32 = 336;
const OFFICES: CampaignOptions = CampaignOptions {
    offices: true,
    later_eras: false,
    letters: false,
    politics: false,
    learned_health: false,
    treasury: false,
    posito: false,
    hamlets: false,
    building: false,
    husbandry: false,
    wounds: false,
    price_signal: false,
    arable: false,
    ..CampaignOptions::ALL
};

fn run(seed: u32, days: u32, options: CampaignOptions) -> World {
    let mut world = World::new_campaign_with_options(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..days {
        world.advance_day();
    }
    world
}

#[test]
fn the_data_adds_ten_office_ladders_after_the_land_ones() {
    assert_eq!(all_track_count(), 19);
    assert_eq!(track_name(9), "Administración");
    assert_eq!(track_name(16), "Guardia");
    assert_eq!(track_name(18), "Espionaje");
}

#[test]
fn offices_bring_the_land_ladders_and_hold_a_small_share_of_workers() {
    let world = run(11, 10 * DAYS, OFFICES);
    let campaign = world.campaign().unwrap();
    assert!(campaign.land_enabled() && campaign.offices_enabled());
    assert_eq!(campaign.track_total(), 19);
    let members: Vec<u32> = campaign
        .rank_histogram()
        .iter()
        .map(|row| row.iter().sum())
        .collect();
    let offices: u32 = members[9..].iter().sum();
    let all: u32 = members.iter().sum();
    assert!(members[9..].iter().all(|&m| m > 0), "{members:?}");
    // The seat shares add up to 201 permille of the adults; workers are fewer than adults
    // only by those who have not chosen yet, so offices stay near a fifth.
    assert!(
        offices * 4 <= all,
        "offices hold at most a quarter: {members:?}"
    );
}

#[test]
fn an_office_without_its_layer_stays_empty() {
    // No justice: no judges and no guards. No state: no bureaucrats or tax collectors.
    let options = CampaignOptions {
        careers: true,
        offices: true,
        ..CampaignOptions::NONE
    };
    let world = run(5, 5 * DAYS, options);
    let members: Vec<u32> = world
        .campaign()
        .unwrap()
        .rank_histogram()
        .iter()
        .map(|row| row.iter().sum())
        .collect();
    assert_eq!(&members[9..], &[0; 10], "{members:?}");
}

#[test]
fn guards_raise_the_watch_and_tax_collectors_the_catch() {
    let world = run(11, 10 * DAYS, OFFICES);
    let campaign = world.campaign().unwrap();
    let bonus: Vec<[u64; 2]> = (0..TOWN_COUNT).map(|t| campaign.office_bonus(t)).collect();
    assert!(bonus.iter().any(|b| b[0] > 0), "{bonus:?}");
    assert!(bonus.iter().any(|b| b[1] > 0), "{bonus:?}");
    assert!(
        bonus.iter().all(|b| b[0] <= 150 && b[1] <= 200),
        "{bonus:?}"
    );
    let plain = run(11, 2 * DAYS, CampaignOptions::ALL);
    let plain = plain.campaign().unwrap();
    assert!((0..TOWN_COUNT).all(|t| plain.office_bonus(t) == [0, 0]));
}

#[test]
fn office_careers_never_mint_or_burn_money() {
    let start = World::new_campaign_with_options(4, 1_100, Difficulty::Gentle, OFFICES)
        .campaign()
        .unwrap()
        .total_coins();
    let world = run(4, 20 * DAYS, OFFICES);
    assert_eq!(world.campaign().unwrap().total_coins(), start);
}

#[test]
fn an_office_game_replays_exactly_with_a_choice_of_the_last_ladder() {
    let mut world = run(42, 60, OFFICES);
    let person = world
        .people()
        .find(|&(id, p)| {
            p.died.is_none()
                && world
                    .campaign()
                    .unwrap()
                    .job(id)
                    .is_some_and(|job| job.rank == 1 && job.track != 18)
        })
        .map(|(id, _)| id)
        .unwrap();
    world.choose_track(person, 18).unwrap();
    for _ in 0..400 {
        world.advance_day();
    }
    let bytes = replay::encode(&world);
    let restored = replay::restore(&bytes).unwrap();
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(b.offices_enabled() && b.land_enabled());
    assert_eq!(a.rank_histogram(), b.rank_histogram());
    assert_eq!(a.job(person), b.job(person));
    assert!(a.events().eq(b.events()));
    assert_eq!(replay::encode(&restored), bytes);
}
