//! Districts: a town and the towns chartered out of it keep the peace, share their hazards by
//! head and pass on their laws.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::{World, TOWN_COUNT, TOWN_NAMES};
use strata_sim::replay;

const DAYS: u32 = 336;
/// The islands of these tests were chosen before ties joined the game: seed 42 is one where a
/// daughter town goes to war.
const CHARTERS: CampaignOptions = CampaignOptions {
    charters: true,
    ties: false,
    districts: false,
    ..CampaignOptions::GAME
};
const ON: CampaignOptions = CampaignOptions {
    districts: true,
    ..CHARTERS
};

fn game(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

/// The two towns named in "… declara la guerra de A a B: …".
fn war_sides(text: &str) -> Option<(usize, usize)> {
    let rest = text.split("declara la guerra de ").nth(1)?;
    let rest = rest.split(':').next()?;
    (0..TOWN_NAMES.len())
        .flat_map(|a| (0..TOWN_NAMES.len()).map(move |b| (a, b)))
        .find(|&(a, b)| rest == format!("{} a {}", TOWN_NAMES[a], TOWN_NAMES[b]))
}

#[test]
fn districts_are_in_the_game_and_need_charters() {
    // On since 2026-12-30, by the user's decision (PROGRESS).
    const { assert!(CampaignOptions::GAME.districts && CampaignOptions::ALL.districts) };
    let alone = CampaignOptions {
        charters: false,
        districts: true,
        ..CampaignOptions::GAME
    };
    let neither = CampaignOptions {
        districts: false,
        ..alone
    };
    let (with, without) = (game(42, 20, alone), game(42, 20, neither));
    assert!(!with.campaign().unwrap().districts_enabled());
    assert_eq!(with.towns(), without.towns());
    assert!(with
        .campaign()
        .unwrap()
        .events()
        .eq(without.campaign().unwrap().events()));
}

#[test]
fn no_town_makes_war_inside_its_district_and_only_mother_towns_declare() {
    let mut declared = 0;
    // Few wars are left once fields have owners: island 7 has some every century.
    for seed in [3, 42, 7] {
        let world = game(seed, 100, ON);
        let campaign = world.campaign().unwrap();
        assert!(
            world.town_count() > TOWN_COUNT,
            "seed {seed} charters towns"
        );
        for event in campaign.events().filter(|e| e.kind == EventKind::Diplomacy) {
            let Some((a, b)) = war_sides(&event.text) else {
                continue;
            };
            declared += 1;
            assert!(
                a < TOWN_COUNT,
                "{}: only a mother town declares",
                event.text
            );
            assert_ne!(campaign.district(a), campaign.district(b), "{}", event.text);
        }
    }
    assert!(declared > 0, "wars still happen between districts");
    // Without the layer, daughters do declare wars: the rule is doing something.
    let plain = game(42, 100, CHARTERS);
    let daughters = plain
        .campaign()
        .unwrap()
        .events()
        .filter_map(|e| war_sides(&e.text))
        .filter(|&(a, _)| a >= TOWN_COUNT)
        .count();
    assert!(
        daughters > 0,
        "seed 42 without districts has a daughter town at war"
    );
}

#[test]
fn a_new_towns_first_ruler_keeps_the_mother_towns_laws() {
    let mut world = World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, ON);
    let mut seated = [false; 12];
    let mut checked = 0;
    let mut before = [None; 12];
    for _ in 0..100 * DAYS {
        for (town, laws) in before.iter_mut().enumerate().take(world.town_count()) {
            *laws = world.campaign().unwrap().seat(town).map(|seat| seat.laws);
        }
        world.advance_day();
        let campaign = world.campaign().unwrap();
        for town in TOWN_COUNT..world.town_count() {
            let Some(seat) = campaign.seat(town).filter(|_| !seated[town]) else {
                continue;
            };
            seated[town] = true;
            // The ruler is seated at the month's end; if that month is the town's turn to
            // propose, its council votes the same day and the day ends with one law changed.
            // The inheritance happened: this test can only see the end of the day, so skip it.
            if campaign.events().any(|e| {
                e.kind == EventKind::Law && e.town == Some(town) && e.day == seat.since_day
            }) {
                continue;
            }
            let parent = campaign
                .parent_town(town)
                .expect("a chartered town has a mother");
            let today = campaign.seat(parent).map(|seat| seat.laws);
            assert!(
                Some(seat.laws) == before[parent] || Some(seat.laws) == today,
                "{} starts with {:?}, its mother town has {:?}",
                TOWN_NAMES[town],
                seat.laws,
                today
            );
            checked += 1;
        }
    }
    assert!(
        checked >= 3,
        "seed 42 seats several new rulers, saw {checked}"
    );
}

#[test]
fn a_blight_strikes_the_whole_district_the_same_day() {
    let mut daughters = 0;
    for seed in [3, 42, 7] {
        let world = game(seed, 100, ON);
        let campaign = world.campaign().unwrap();
        let blights: Vec<(u32, usize)> = campaign
            .events()
            .filter(|e| e.kind == EventKind::Blight)
            .map(|e| (e.day, e.town.expect("a blight is in a town")))
            .collect();
        for &(day, town) in blights.iter().filter(|&&(_, town)| town >= TOWN_COUNT) {
            daughters += 1;
            assert!(
                blights.contains(&(day, campaign.district(town))),
                "{} had a blight on day {day} without its mother town",
                TOWN_NAMES[town]
            );
        }
    }
    assert!(daughters > 0, "some chartered town saw a blight");
}

#[test]
fn a_game_with_districts_replays_exactly_and_uses_extra_flag_23() {
    let world = game(42, 80, ON);
    assert!(world.town_count() > TOWN_COUNT);
    let bytes = replay::encode(&world);
    let extra = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
    assert_eq!(extra >> 23 & 1, 1);
    let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    assert_eq!(restored.towns(), world.towns());
    assert!(world
        .campaign()
        .unwrap()
        .events()
        .eq(restored.campaign().unwrap().events()));
    let off = replay::encode(&game(42, 3, CHARTERS));
    assert_eq!(
        u32::from_le_bytes(off[28..32].try_into().unwrap()) >> 23 & 1,
        0
    );
}
