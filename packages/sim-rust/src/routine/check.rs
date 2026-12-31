//! What every planned day must hold, whoever it belongs to. The tests of the simulation and of
//! the game both ask [`faults`], so a plan that could not be lived or that points at nothing
//! fails in one place.
use super::ground::Ground;
use super::{now, Because, Doing, Now, Place, Stop, TownDay, DAY_MINUTES};
use crate::demo_world::World;

/// A stop that somebody working in a place makes there: they are inside whatever the hours.
fn at_work(because: Because) -> bool {
    matches!(
        because,
        Because::Job { .. }
            | Because::Hands(_)
            | Because::Heads(_)
            | Because::Rules
            | Because::Hired(_)
            | Because::Keeps(_)
            // Carried in by whoever minds them.
            | Because::With(_)
    )
}

/// Everything wrong with a town's day, in words. Empty when it can be lived.
pub fn faults(world: &World, day: &TownDay, ground: &dyn Ground) -> Vec<String> {
    let mut faults = Vec::new();
    let Some(campaign) = world.campaign() else {
        return faults;
    };
    let alive = |id: usize| world.try_person(id).is_some_and(|p| p.died.is_none());
    let known = |id: usize| world.try_person(id).is_some();
    let place_at = |person: usize, minute: u16| -> Option<Place> {
        match now(day.of(person)?, minute)? {
            Now::At(stop) => Some(stop.place),
            Now::Between { .. } => None,
        }
    };
    let kept = |place: Place| {
        day.openings.iter().any(|open| open.place == place)
            || day.closed.iter().any(|closed| closed.place == place)
    };

    for (id, stops) in day.people.iter().chain(&day.visitors) {
        let mut fault = |text: String| faults.push(format!("person {id}: {text}"));
        if !alive(*id) {
            fault("is planned and not alive".into());
        }
        let (Some(first), Some(last)) = (stops.first(), stops.last()) else {
            fault("has an empty day".into());
            continue;
        };
        if first.from != 0 || last.until != DAY_MINUTES {
            fault(format!("day runs from {} to {}", first.from, last.until));
        }
        if first.place != last.place {
            fault("the night begins and ends in different places".into());
        }
        for stop in stops {
            if stop.from >= stop.until {
                fault(format!("a stop from {} until {}", stop.from, stop.until));
            }
        }
        for pair in stops.windows(2) {
            let (a, b): (&Stop, &Stop) = (&pair[0], &pair[1]);
            if a.until > b.from {
                fault(format!("in two places at minute {}", b.from));
                continue;
            }
            // (Whoever is late hurries: a walk can be made in less, never in less than that.)
            let walk = super::build::hurried(ground.minutes(a.place, b.place));
            if b.from - a.until < walk {
                fault(format!(
                    "{} minutes to walk {walk} at minute {}",
                    b.from - a.until,
                    a.until
                ));
            }
            if a.place == b.place && a.until != b.from {
                fault(format!("vanishes from a place at minute {}", a.until));
            }
        }
        for stop in stops {
            // Whoever they are with is real, and there.
            if let Some(with) = stop.with {
                if !known(with) {
                    fault(format!("is with nobody ({with})"));
                } else if day.of(with).is_some() {
                    let middle = stop.from + (stop.until - stop.from) / 2;
                    if place_at(with, middle) != Some(stop.place) {
                        fault(format!("is with {with} at {}, who is elsewhere", middle));
                    }
                }
            }
            // The reason points at something the world holds.
            let real = match stop.because {
                Because::With(person)
                | Because::Friend(person)
                | Because::Rival(person)
                | Because::Tends(person) => alive(person),
                Because::Mourns(person) => known(person) && !alive(person),
                Because::Rumor { event, from } => campaign.event(event).is_some() && known(from),
                Because::Event(event) => campaign.event(event).is_some(),
                Because::Opens { keeper, at } => day.open(stop.place, at) == Some(keeper),
                Because::LockedIn { keeper, until, .. } => {
                    day.open(stop.place, until) == Some(keeper) && stop.until == until
                }
                Because::ShutDoor { place, .. } => {
                    !day.openings.iter().any(|open| {
                        open.place == place && open.from <= stop.from && stop.from < open.until
                    }) || day.closed.iter().any(|closed| closed.place == place)
                }
                Because::Keeps(place) => kept(place),
                Because::Owes(home) | Because::Lends(home) => campaign.household(home).is_some(),
                Because::Handover(at) => at < day.handovers.len(),
                Because::Fends { way, dearth } => campaign.fend_seen().any(|seen| {
                    let theirs = seen.town == day.town && seen.person == *id;
                    theirs && seen.way == way && seen.dearth == dearth
                }),
                Because::Gives(asker) => campaign.fend_seen().any(|seen| {
                    let home = campaign.life(*id).map(|life| life.household);
                    let theirs = seen.town == day.town && seen.person == asker && seen.won;
                    theirs && seen.giver.is_some() && seen.giver == home
                }),
                Because::FishRoad { home, landing } => {
                    let trips = campaign.fish_trips(home);
                    trips
                        .iter()
                        .any(|trip| trip.carrier == *id && trip.to == landing)
                        && (day.town == home || day.town == landing)
                }
                Because::MakesUp(owner) => {
                    let home = campaign.life(owner).map(|life| Place::Home(life.household));
                    campaign.works_for(*id) == Some(owner) && home == Some(stop.place)
                }
                Because::Ill(_) => campaign.life(*id).is_some_and(|l| l.condition.is_some()),
                Because::Job { track, rank } => campaign
                    .job(*id)
                    .is_some_and(|job| job.track == track && job.rank == rank),
                Because::Week(activity) => {
                    campaign.life(*id).is_some_and(|l| l.activity == activity)
                }
                Because::Ration => campaign.life(*id).is_some_and(|_| true),
                _ => true,
            };
            if !real {
                fault(format!("a reason points at nothing: {:?}", stop.because));
            }
            // Nobody is inside a kept place while it is shut, unless locked in or at the door.
            let visiting = kept(stop.place)
                && !at_work(stop.because)
                // (Whoever works there eats there.)
                && !matches!(stop.doing, Doing::Wait | Doing::Locked | Doing::Eat);
            if visiting {
                let inside = day.openings.iter().any(|open| {
                    open.place == stop.place && open.from <= stop.from && stop.until <= open.until
                });
                if !inside {
                    fault(format!(
                        "inside {:?} from {} until {} while it is shut",
                        stop.place, stop.from, stop.until
                    ));
                }
            }
        }
    }

    for open in &day.openings {
        let there = day.of(open.keeper).is_some_and(|stops| {
            let mut at = open.from;
            for stop in stops {
                if stop.place == open.place && stop.from <= at && at < stop.until {
                    at = stop.until;
                }
            }
            at >= open.until
        });
        if !alive(open.keeper) || !there {
            faults.push(format!(
                "{:?} is open from {} until {} without its keeper {}",
                open.place, open.from, open.until, open.keeper
            ));
        }
    }
    for closed in &day.closed {
        if day.openings.iter().any(|open| open.place == closed.place) {
            faults.push(format!("{:?} is both shut and open", closed.place));
        }
        if closed.keeper.is_some_and(|keeper| !known(keeper)) {
            faults.push(format!("{:?} was kept by nobody", closed.place));
        }
    }

    for (at, handover) in day.handovers.iter().enumerate() {
        for end in [handover.from, handover.to] {
            if place_at(end, handover.minute) != Some(handover.place) {
                faults.push(format!(
                    "handover {at} of {:?} at {}: {end} is not at {:?}",
                    handover.good, handover.minute, handover.place
                ));
            }
        }
        if handover.from == handover.to {
            faults.push(format!("handover {at} is from somebody to themselves"));
        }
        if handover.source.is_some_and(|source| source >= at) {
            faults.push(format!("handover {at} comes from a later one"));
        }
        if at > 0 && day.handovers[at - 1].minute > handover.minute {
            faults.push(format!("handover {at} is out of order"));
        }
    }
    faults
}
