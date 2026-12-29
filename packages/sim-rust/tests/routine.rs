//! The living day is only read: planning every day of a game changes nothing in it, and a plan is
//! a day that could be lived (nobody in two places, every stop in order, the night at home).
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;
use strata_sim::replay::state_digest;
use strata_sim::routine::{day_of, now, town_day, Doing, Now, Place, Stop, DAY_MINUTES};

fn game(seed: u32) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Historical, CampaignOptions::GAME)
}

/// What every day must hold, whoever it belongs to.
fn sound(stops: &[Stop]) -> Result<(), String> {
    let first = stops.first().ok_or("an empty day")?;
    let last = stops.last().ok_or("an empty day")?;
    if first.from != 0 || last.until != DAY_MINUTES {
        return Err(format!(
            "the day runs from {} to {}",
            first.from, last.until
        ));
    }
    if first.place != last.place {
        return Err("the night begins and ends in different places".into());
    }
    for stop in stops {
        if stop.from >= stop.until {
            return Err(format!("a stop from {} until {}", stop.from, stop.until));
        }
    }
    for pair in stops.windows(2) {
        if pair[0].until > pair[1].from {
            return Err(format!("in two places at once at minute {}", pair[1].from));
        }
        if pair[0].place != pair[1].place && pair[0].until == pair[1].from {
            return Err(format!("no time to walk at minute {}", pair[1].from));
        }
    }
    Ok(())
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
    let mut world = game(3);
    for day in 0..120 {
        if day % 7 == 0 {
            for town in 0..world.town_count() {
                let plan = town_day(&world, town);
                assert_eq!(plan.people.len(), world.residents(town).count());
                for (id, stops) in &plan.people {
                    sound(stops).unwrap_or_else(|fault| panic!("day {day}, person {id}: {fault}"));
                    assert_eq!(stops, &day_of(&world, *id));
                }
            }
        }
        world.advance_day();
    }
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
            assert_eq!(
                (stop.place, stop.doing),
                (Place::Home(household), Doing::Sleep)
            );
        }
        other => panic!("at midnight: {other:?}"),
    }
    // Every minute is either at a stop or between two, and the walk is counted in whole minutes.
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
