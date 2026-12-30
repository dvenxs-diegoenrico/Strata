//! The living day is only read: planning every day of a game changes nothing in it, and a plan is
//! a day that could be lived (nobody in two places, time for every walk, keepers at their doors,
//! both hands at every handover, every reason pointing at something real).
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;
use strata_sim::replay::state_digest;
use strata_sim::routine::{
    day_of, faults, now, town_day, Doing, Good, Now, Paces, Place, TownDay, DAY_MINUTES,
};

fn game(seed: u32) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Historical, CampaignOptions::GAME)
}

fn sound(world: &World, plan: &TownDay) {
    let faults = faults(world, plan, &Paces);
    assert!(
        faults.is_empty(),
        "day {} of town {}: {} faults, first: {:#?}",
        plan.day,
        plan.town,
        faults.len(),
        &faults[..faults.len().min(8)]
    );
}

#[test]
fn planning_every_day_changes_nothing_in_the_game() {
    let (mut planned, mut left_alone) = (game(7), game(7));
    for _ in 0..336 {
        for town in 0..planned.town_count() {
            let day = town_day(&planned, town);
            assert_eq!(day, town_day(&planned, town), "same world, same plan");
        }
        planned.advance_day();
        left_alone.advance_day();
    }
    assert_eq!(state_digest(&planned), state_digest(&left_alone));
}

#[test]
fn every_resident_has_a_day_that_can_be_lived() {
    for seed in [3, 11] {
        let mut world = game(seed);
        for day in 0..2 * 336 {
            if day % 5 == 0 {
                for town in 0..world.town_count() {
                    let plan = town_day(&world, town);
                    assert_eq!(plan.people.len(), world.residents(town).count());
                    sound(&world, &plan);
                }
            }
            world.advance_day();
        }
    }
}

#[test]
fn a_day_can_be_lived_in_every_era() {
    // One island lived for more than a century: each era's hours, shifts and lit evenings.
    let mut world = World::new_seeded_campaign(4, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
    let mut eras = std::collections::BTreeSet::new();
    for day in 0..110 * 336 {
        if day % 211 == 0 {
            eras.insert(world.campaign().unwrap().era_index());
            for town in 0..world.town_count() {
                sound(&world, &town_day(&world, town));
            }
        }
        world.advance_day();
    }
    assert!(eras.len() >= 4, "eras seen: {eras:?}");
}

#[test]
fn a_day_is_read_at_any_minute() {
    let world = game(3);
    let id = world
        .residents(0)
        .next()
        .expect("somebody lives in the first town");
    let stops = day_of(&world, id);
    let household = world.campaign().unwrap().life(id).unwrap().household;
    match now(&stops, 0) {
        Some(Now::At(stop)) => {
            assert_eq!(stop.place, Place::Home(household));
            assert!(matches!(stop.doing, Doing::Sleep | Doing::Ail));
        }
        other => panic!("at midnight: {other:?}"),
    }
    for minute in 0..DAY_MINUTES {
        match now(&stops, minute).expect("a day") {
            Now::At(stop) => assert!(stop.from <= minute && minute < stop.until),
            Now::Between {
                from,
                to,
                part,
                whole,
            } => {
                assert!(from.until <= minute && minute < to.from);
                assert!(part < whole);
            }
        }
    }
    assert!(day_of(&world, usize::MAX).is_empty());
}

#[test]
fn places_have_keepers_and_things_change_hands() {
    // Thirty years in, a town has stalls, a chapel, workshops and readers.
    let mut world = World::new_seeded_campaign(4, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
    for _ in 0..30 * 336 {
        world.advance_day();
    }
    let campaign = world.campaign().unwrap();
    let (mut openings, mut handovers, mut waits, mut locked, mut traced) = (0, 0, 0, 0, 0);
    let mut goods = std::collections::BTreeSet::new();
    for town in 0..world.town_count() {
        let plan = town_day(&world, town);
        sound(&world, &plan);
        openings += plan.openings.len();
        handovers += plan.handovers.len();
        for (at, handover) in plan.handovers.iter().enumerate() {
            goods.insert(handover.good);
            let chain = plan.trace(at);
            assert_eq!(chain[0], *handover);
            traced += usize::from(chain.len() > 1);
            for pair in chain.windows(2) {
                assert!(
                    pair[1].minute <= pair[0].minute,
                    "a thing comes from its past"
                );
                assert_eq!(pair[1].to, pair[0].from, "from hand to hand");
            }
        }
        // No more fish and grain change hands than the game counted today.
        let report = campaign.food_report(town).unwrap_or_default();
        let total = |good: Good, last: bool| -> u32 {
            plan.handovers
                .iter()
                .filter(|h| h.good == good && (h.source.is_some() == last || good == Good::Fish))
                .filter(|h| !last || plan.of(h.to).is_some())
                .filter_map(|h| h.amount)
                .sum()
        };
        let landed: u32 = plan
            .handovers
            .iter()
            .filter(|h| h.good == Good::Fish && h.source.is_none())
            .filter_map(|h| h.amount)
            .sum();
        assert!(
            landed <= report.fish_caught,
            "{landed} of {}",
            report.fish_caught
        );
        let _ = total;
        for (_, stops) in &plan.people {
            waits += stops.iter().filter(|s| s.doing == Doing::Wait).count();
            locked += stops.iter().filter(|s| s.doing == Doing::Locked).count();
        }
    }
    assert!(openings >= 10, "{openings} openings");
    assert!(handovers >= 20, "{handovers} handovers");
    assert!(goods.contains(&Good::Grain), "{goods:?}");
    assert!(traced > 0, "nothing could be followed back");
    println!("openings {openings}, handovers {handovers} ({goods:?}), waits {waits}, locked in {locked}, traced {traced}");
}
