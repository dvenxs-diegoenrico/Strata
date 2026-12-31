//! What the disasters have done to each town, read from the simulation: which of its houses
//! burn, smoke or stand charred, how much of its fields and woods the fire took, and how much
//! of its land lies under ash. The simulation says that a disaster struck, on which day and how
//! many houses it cost (`Campaign::town_damage`, `Dwelling::fallen`, the event that says it
//! destroyed them); nothing here is made up beyond that.
use strata_sim::campaign::{Campaign, Dwelling, EventKind, Fall};
use strata_sim::demo_world::World;

/// How many days a house burns before only its walls are left, and how many it goes on smoking.
pub const BURNS: u32 = 10;
pub const SMOKES: u32 = 40;
/// The simulation counts the houses a disaster took once a week, so they fall up to this many
/// days after it.
const COUNTED: u32 = 7;
/// How long a house that was patched up in time still shows the soot.
const SOOTY: u32 = 168;
/// How far back the disasters are looked up: an eruption's ash lies for years.
pub const TRACED: u32 = 3 * 336;
/// How long the trees a fire took stand black before they are stumps like the rest.
pub const SINGED: u32 = 336;

/// What a fire or an eruption has made of a house.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Blow {
    /// Nothing: it stands, or something else brought it down.
    #[default]
    None,
    Burning,
    /// It never fell, and was patched up in days: black with soot for some months.
    Sooty,
    /// Burnt out, and still smoking.
    Smoking,
    /// Burnt out and cold.
    Charred,
    /// Being put up again after it: it shows its works, as any other.
    Rising,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Fire,
    Flood,
    Eruption,
}

/// One disaster that hit a town.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Struck {
    pub town: usize,
    pub day: u32,
    pub kind: Kind,
    /// How many places to live it destroyed.
    pub homes: u32,
}

/// The disasters that have hit a town in the last `days`, the newest first.
pub fn struck(campaign: &Campaign, days: u32) -> Vec<Struck> {
    let today = campaign.day();
    campaign
        .events()
        .rev()
        .take_while(|event| event.day + days >= today)
        .filter_map(|event| {
            let kind = match event.kind {
                EventKind::Fire => Kind::Fire,
                EventKind::Flood => Kind::Flood,
                EventKind::Volcano => Kind::Eruption,
                _ => return None,
            };
            // The same kind tells of warnings and of false alarms: only a blow destroys.
            let (_, after) = event.text.split_once(" destruye ")?;
            Some(Struck {
                town: event.town?,
                day: event.day,
                kind,
                homes: after.split(' ').next()?.parse().ok()?,
            })
        })
        .collect()
}

/// How many of a town's houses that many places come to: the share the simulation itself uses
/// when it counts the fallen, from all the places there were.
fn doomed(built: usize, capacity: u32, homes: u32) -> usize {
    let all = u64::from(capacity.max(homes));
    if all == 0 {
        return 0;
    }
    (built as u64 * u64::from(homes)).div_ceil(all) as usize
}

/// What has become of each of a town's houses, in the simulation's own order. `struck` is the
/// island's (`struck`); empty when no fire nor eruption has hit the town in the last months.
///
/// The simulation takes the newest houses first and has the town pay for the repairs: a small
/// fire is mended within the week, before any house is counted as fallen, and a great one leaves
/// ruins for some weeks until the works begin. So the houses a fire took are the newest ones that
/// stood by that week's count, and what is seen of each is what the simulation says of it since.
pub fn houses(world: &World, campaign: &Campaign, town: usize, struck: &[Struck]) -> Vec<Blow> {
    let today = campaign.day();
    let last = struck.iter().find(|s| {
        s.town == town && s.kind != Kind::Flood && s.homes > 0 && today < s.day + 2 * SOOTY
    });
    let Some(hit) = last else {
        return Vec::new();
    };
    let homes = campaign.dwellings(town);
    let age = today.saturating_sub(hit.day);
    let kept = |house: &Dwelling| !matches!(house.fallen, Some(Fall::Abandoned(_)));
    let capacity = world.towns()[town].capacity() + campaign.town_damage(town).homes_missing;
    let built = homes.iter().filter(|house| kept(house)).count();
    let mut left = doomed(built, capacity, hit.homes);
    let mut out = vec![Blow::None; homes.len()];
    for (house, blow) in homes.iter().zip(&mut out).rev() {
        // Fallen to it, or put up again since; else it stood that day and never fell.
        let fell = match house.fallen {
            Some(Fall::Disaster(day)) => hit.day <= day && day <= hit.day + COUNTED,
            _ => false,
        };
        let redone = house.fallen.is_none()
            && house.rebuilt > 0
            && (hit.day..hit.day + 2 * SOOTY).contains(&house.started);
        // One finished before that week's count falls with the rest: it burns with them too.
        let counted = hit.day.next_multiple_of(COUNTED);
        let stood = house.fallen.is_none() && house.finished <= counted;
        if !(fell || redone || stood) {
            continue;
        }
        if left == 0 && !fell {
            continue;
        }
        left = left.saturating_sub(1);
        let span = house.finished.saturating_sub(house.started);
        let begun = redone && today >= house.started + span / 4;
        *blow = match age {
            _ if begun && age >= BURNS && today < house.finished => Blow::Rising,
            _ if begun && age >= BURNS => Blow::None,
            0..BURNS => Blow::Burning,
            BURNS..SMOKES if fell || redone => Blow::Smoking,
            _ if fell || redone => Blow::Charred,
            BURNS..SOOTY => Blow::Sooty,
            _ => Blow::None,
        };
    }
    out
}

/// How much of a town's land lies under ash, in percent, from the state of its soil: an
/// eruption leaves it at its worst and the simulation washes it clean over the years.
pub fn ash(campaign: &Campaign, town: usize) -> u8 {
    ash_of(campaign.soil(town))
}

fn ash_of(soil: i32) -> u8 {
    (soil.min(0).unsigned_abs() * 5 / 2).min(100) as u8
}

/// How much of a town's crop the last fire burnt, in percent, while its fields are lost.
pub fn scorched(campaign: &Campaign, town: usize, struck: &[Struck]) -> u8 {
    let damage = campaign.town_damage(town);
    let last = struck.iter().find(|s| s.town == town);
    let burnt = last.is_some_and(|s| s.kind == Kind::Fire);
    if burnt && campaign.day() < damage.fields_until {
        damage.fields_lost.min(100) as u8
    } else {
        0
    }
}

/// How much of a town's woods stands black, in percent: what the simulation burns of them for
/// each point of a fire's severity is one in a hundred.
pub fn singed(campaign: &Campaign, town: usize, struck: &[Struck]) -> u8 {
    let today = campaign.day();
    struck
        .iter()
        .filter(|s| s.town == town && s.kind == Kind::Fire && s.day + SINGED > today)
        .map(|s| severity(campaign, s))
        .sum::<u32>()
        .min(100) as u8
}

/// The severity of a fire, as its event tells it: 1 to 3.
fn severity(campaign: &Campaign, struck: &Struck) -> u32 {
    campaign
        .events()
        .rev()
        .skip_while(|event| event.day > struck.day)
        .take_while(|event| event.day == struck.day)
        .filter(|event| event.town == Some(struck.town) && event.kind == EventKind::Fire)
        .find_map(|event| {
            let (_, rest) = event.text.split_once("gravedad ")?;
            rest.chars().next()?.to_digit(10)
        })
        .unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Sim;

    /// The island on the first day after a fire or an eruption has struck.
    fn after_a(kind: Kind) -> (Sim, Struck) {
        for seed in 1..12 {
            let mut sim = Sim::new(seed);
            for _ in 0..40 * 336 {
                sim.skip_days(1);
                let campaign = sim.world().campaign().unwrap();
                let found = struck(campaign, 0)
                    .into_iter()
                    .find(|s| s.kind == kind && s.homes >= 20);
                if let Some(hit) = found {
                    return (sim, hit);
                }
            }
        }
        panic!("no {kind:?} in twelve islands");
    }

    #[test]
    fn a_calm_island_has_nothing_burnt() {
        let sim = Sim::new(42);
        let campaign = sim.world().campaign().unwrap();
        assert!(struck(campaign, TRACED).is_empty());
        for town in 0..campaign.town_count() {
            assert!(houses(sim.world(), campaign, town, &[]).is_empty());
            assert_eq!(ash(campaign, town), 0);
            assert_eq!(scorched(campaign, town, &[]), 0);
            assert_eq!(singed(campaign, town, &[]), 0);
        }
    }

    #[test]
    fn the_houses_a_fire_takes_burn_smoke_and_stay_black_until_they_are_rebuilt() {
        let (mut sim, hit) = after_a(Kind::Fire);
        let read = |sim: &Sim| {
            let campaign = sim.world().campaign().unwrap();
            let all = struck(campaign, TRACED);
            houses(sim.world(), campaign, hit.town, &all)
        };
        let count = |blows: &[Blow], blow| blows.iter().filter(|&&b| b == blow).count();
        let first = read(&sim);
        let alight = count(&first, Blow::Burning);
        assert!(alight > 0, "the day it strikes, houses burn");
        let campaign = sim.world().campaign().unwrap();
        let all = struck(campaign, TRACED);
        assert!(scorched(campaign, hit.town, &all) > 0);
        assert!((1..=100).contains(&singed(campaign, hit.town, &all)));
        // Only this town.
        for town in (0..campaign.town_count()).filter(|&town| town != hit.town) {
            assert_eq!(
                count(&houses(sim.world(), campaign, town, &all), Blow::Burning),
                0
            );
        }
        // The houses seen on fire are the ones the simulation then counts as fallen.
        sim.skip_days(COUNTED);
        let campaign = sim.world().campaign().unwrap();
        let fell: Vec<usize> = campaign
            .dwellings(hit.town)
            .iter()
            .enumerate()
            .filter(
                |(_, house)| matches!(house.fallen, Some(Fall::Disaster(day)) if day >= hit.day),
            )
            .map(|(n, _)| n)
            .collect();
        assert!(!fell.is_empty());
        assert!(fell.iter().all(|&n| first[n] == Blow::Burning), "{fell:?}");
        // Then nothing burns: what fell is black walls until its works are under way, and what
        // was patched in time is sooty until the months wash it.
        sim.skip_days(BURNS - COUNTED);
        let campaign = sim.world().campaign().unwrap();
        let later = read(&sim);
        assert_eq!(count(&later, Blow::Burning), 0);
        assert!(later.iter().any(|&blow| blow != Blow::None));
        for (house, blow) in campaign.dwellings(hit.town).iter().zip(&later) {
            let fell = matches!(house.fallen, Some(Fall::Disaster(_)));
            match blow {
                Blow::Sooty => assert!(house.fallen.is_none() && house.finished <= hit.day),
                Blow::Smoking | Blow::Charred => assert!(fell || house.rebuilt > 0),
                _ => assert!(!fell, "a ruin of the fire that is not black"),
            }
        }
    }

    #[test]
    fn an_eruption_leaves_ash_that_the_years_wash_away() {
        assert_eq!(
            [0, 10, -10, -20, -40, -90].map(ash_of),
            [0, 0, 25, 50, 100, 100]
        );
        let (mut sim, hit) = after_a(Kind::Eruption);
        let now = ash(sim.world().campaign().unwrap(), hit.town);
        assert!(now >= 50, "{now} %");
        // Year by year, while the volcano is quiet: it can erupt again before the second one is over.
        let (mut left, mut quiet) = (now, 0);
        for _ in 0..2 {
            sim.skip_days(336);
            let mut struck = struck(sim.world().campaign().unwrap(), 335).into_iter();
            if struck.any(|s| s.kind == Kind::Eruption) {
                break;
            }
            let later = ash(sim.world().campaign().unwrap(), hit.town);
            assert!(later < left, "{later} % after {left} %");
            (left, quiet) = (later, quiet + 1);
        }
        assert!(quiet > 0, "it erupts again within the year");
    }

    #[test]
    fn the_share_of_houses_doomed_is_the_simulations() {
        assert_eq!(doomed(100, 0, 0), 0);
        assert_eq!(doomed(100, 100, 2), 2);
        assert_eq!(doomed(30, 100, 2), 1);
        assert_eq!(doomed(10, 5, 5), 10);
    }
}
