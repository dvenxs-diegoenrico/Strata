//! What an onlooker sees (`campaign/scene.rs`): houses with their building dates, the dead of
//! each disaster until they are buried, and herds with their young. No rule reads these records,
//! so they must change no outcome, and a replay must rebuild them exactly.
use strata_sim::campaign::{
    AnimalKind, CampaignOptions, DeathCause, Difficulty, DwellingState, EventKind, Fall, Hazard,
};
use strata_sim::demo_world::{World, TOWN_COUNT};
use strata_sim::replay;

const DAYS: u32 = 336;

fn game(seed: u32, years: u32) -> World {
    let mut world =
        World::new_seeded_campaign(seed, 1_100, Difficulty::Historical, CampaignOptions::GAME);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

#[test]
fn founders_arrive_to_standing_houses_one_per_household() {
    let world = game(3, 0);
    let campaign = world.campaign().unwrap();
    let mut total = 0;
    for town in 0..TOWN_COUNT {
        let houses = campaign.dwellings(town);
        assert!(houses.iter().all(|h| h.state(0) == DwellingState::Standing));
        total += houses.len();
    }
    assert!(total >= 1_100 / 4, "{total} houses for 1100 founders");
}

#[test]
fn new_houses_go_through_their_stages_before_they_stand() {
    let mut world = game(3, 0);
    let mut seen = [false; 3];
    let mut finished = 0;
    for _ in 0..30 * DAYS {
        world.advance_day();
        let campaign = world.campaign().unwrap();
        let day = campaign.day();
        for town in 0..TOWN_COUNT {
            for house in campaign.dwellings(town) {
                match house.state(day) {
                    DwellingState::Works { stage, of } => {
                        assert!(of == 3 && (1..=3).contains(&stage));
                        assert!(house.started <= day && day < house.finished);
                        seen[stage as usize - 1] = true;
                    }
                    DwellingState::Standing if house.started > 0 && house.finished == day => {
                        finished += 1;
                    }
                    _ => {}
                }
            }
        }
    }
    assert_eq!(
        seen, [true; 3],
        "every stage of the works was on the island"
    );
    assert!(finished > 0, "works end in a standing house");
    let totals = world.campaign().unwrap().scene_totals();
    assert!(totals.houses_built > 0);
}

#[test]
fn a_town_never_has_fewer_homes_than_households_for_long() {
    let world = game(5, 40);
    let campaign = world.campaign().unwrap();
    let day = campaign.day();
    for town in 0..TOWN_COUNT {
        let households = world
            .people()
            .filter(|(_, p)| p.died.is_none() && p.town == town)
            .map(|(id, _)| campaign.life(id).unwrap().household)
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        let homes = campaign
            .dwellings(town)
            .iter()
            .filter(|h| !matches!(h.fallen, Some(Fall::Abandoned(_))))
            .count();
        // Crews are few, so a growing town can be some houses short, never by much.
        assert!(
            homes + 12 >= households,
            "town {town}: {homes} homes, {households} households on day {day}"
        );
    }
}

#[test]
fn disasters_leave_ruins_that_are_rebuilt_and_dead_who_wait_for_burial() {
    let mut ruins = 0;
    let mut by_hazard = [0u32; 4];
    for seed in 1..=6 {
        let world = game(seed, 100);
        let campaign = world.campaign().unwrap();
        let totals = campaign.scene_totals();
        ruins += totals.houses_ruined;
        assert!(totals.houses_rebuilt <= totals.houses_ruined);
        for casualty in campaign.casualties() {
            by_hazard[casualty.hazard as usize] += 1;
            let life = campaign.life(casualty.person).unwrap();
            assert_eq!(life.died_day, Some(casualty.day));
            let cause = match casualty.hazard {
                Hazard::Fire | Hazard::Volcano => DeathCause::Accident,
                Hazard::Plague => DeathCause::Illness,
                Hazard::War => DeathCause::War,
            };
            assert_eq!(life.death, Some(cause));
            let event = campaign.event(casualty.event).unwrap();
            let kind = match casualty.hazard {
                Hazard::Fire => EventKind::Fire,
                Hazard::Volcano => EventKind::Volcano,
                Hazard::Plague => EventKind::Epidemic,
                Hazard::War => EventKind::War,
            };
            assert_eq!(event.kind, kind);
            // The game has funerals: the dead wait some days above ground.
            assert!(casualty
                .burial_day
                .is_some_and(|burial| burial > casualty.day));
        }
    }
    assert!(ruins > 0, "six centuries with no house in ruins");
    assert!(
        by_hazard.iter().sum::<u32>() > 0,
        "nobody died in a disaster"
    );
    assert!(by_hazard[Hazard::Fire as usize] + by_hazard[Hazard::Volcano as usize] > 0);
}

#[test]
fn the_unburied_are_listed_until_their_funeral() {
    let mut world = game(2, 0);
    let mut checked = 0;
    for _ in 0..100 * DAYS {
        world.advance_day();
        let campaign = world.campaign().unwrap();
        let day = campaign.day();
        let Some(last) = campaign.casualties().last().copied() else {
            continue;
        };
        let listed = campaign
            .unburied(last.town)
            .any(|c| c.person == last.person);
        assert_eq!(listed, last.burial_day.is_some_and(|burial| day < burial));
        checked += u32::from(listed);
    }
    assert!(checked > 0, "no dead waited for burial in a century");
}

#[test]
fn herds_bear_young_in_spring_and_shrink_in_famine() {
    let mut world = game(4, 0);
    let campaign = world.campaign().unwrap();
    for town in 0..TOWN_COUNT {
        let herd = campaign.herd(town);
        assert!(herd.iter().any(|a| a.kind == AnimalKind::Sheep));
        assert!(herd.iter().any(|a| a.kind == AnimalKind::Hen));
        assert!(
            herd.iter().all(|a| !a.young(0)),
            "founders bring grown animals"
        );
    }
    let mut young_by_month = [0u32; 12];
    for _ in 0..40 * DAYS {
        world.advance_day();
        let campaign = world.campaign().unwrap();
        let day = campaign.day();
        if day.is_multiple_of(28) {
            for town in 0..TOWN_COUNT {
                for animal in campaign.herd(town) {
                    if animal.born == day as i32 {
                        young_by_month[(day / 28 % 12) as usize] += 1;
                        assert!(animal.young(day));
                    }
                }
            }
        }
    }
    assert!(young_by_month[1] > 0, "lambs and chicks come in spring");
    assert_eq!(young_by_month.iter().sum::<u32>(), young_by_month[1]);
    let totals = world.campaign().unwrap().scene_totals();
    assert!(totals.animals_born > 0);
    assert!(
        totals.animals_culled > 0,
        "a historical island goes hungry at some point"
    );
}

#[test]
fn an_empty_town_keeps_no_herd() {
    for seed in 1..=4 {
        let world = game(seed, 60);
        let campaign = world.campaign().unwrap();
        for town in 0..TOWN_COUNT {
            if world.towns()[town].population == 0 {
                assert!(campaign.herd(town).is_empty());
            }
        }
    }
}

#[test]
fn a_replay_rebuilds_the_same_scene_and_the_scene_changes_no_outcome() {
    let world = game(6, 25);
    let bytes = replay::encode(&world);
    let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    for town in 0..TOWN_COUNT {
        assert_eq!(a.dwellings(town), b.dwellings(town));
        assert_eq!(a.herd(town), b.herd(town));
    }
    assert_eq!(a.casualties(), b.casualties());
    assert_eq!(a.scene_totals(), b.scene_totals());
}
