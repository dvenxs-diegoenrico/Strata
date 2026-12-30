//! Old wounds: when they open again, and how whoever carries one still comes back from it.
use super::memory::{memory, weights};
use super::stress::week;
use super::*;

#[test]
fn a_wound_opens_when_its_kind_strikes_the_town() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 3);
    let [burnt, singed, stranger] = people[..] else {
        unreachable!()
    };
    let old = tell(&mut world, EventKind::Fire, 0, &[]);
    for (person, weight) in [(burnt, 151), (singed, 149)] {
        campaign(&mut world).psyche.minds[person].memories = vec![Memory {
            feeling: Feeling::Grief,
            kind: EventKind::Fire,
            ..memory(old, weight, false)
        }]
        .into();
        campaign(&mut world).psyche.minds[person].tally();
    }
    // The blow itself is not its own wound, nor what else comes that day.
    let same_day = tell(&mut world, EventKind::Fire, 0, &[]);
    campaign(&mut world).psyche_tone(same_day, -1);
    day_ends(&mut world);
    assert_eq!(feels(&world, burnt, Feeling::Grief), 0);
    campaign(&mut world).day += 1;
    let flood = tell(&mut world, EventKind::Flood, 0, &[]);
    campaign(&mut world).psyche_tone(flood, -1);
    day_ends(&mut world);
    assert_eq!(feels(&world, burnt, Feeling::Grief), 0, "another kind");
    // Twice in a day hurts as once.
    for _ in 0..2 {
        let fire = tell(&mut world, EventKind::Fire, 0, &[]);
        campaign(&mut world).psyche_tone(fire, -1);
    }
    day_ends(&mut world);
    let grief = [burnt, singed, stranger].map(|person| feels(&world, person, Feeling::Grief));
    assert_eq!(grief, [75, 0, 0]);
    // The strike is remembered as for anyone, and the wound itself weighs what it did.
    let kept = |person| mind(&world, person).memories.len();
    assert_eq!(kept(burnt), kept(stranger) + 1);
    assert_eq!(weights(&world, burnt)[0], 151);
    // The next day it hurts again, up to the same and not on top of what is still felt.
    for left in [10, 75, 90] {
        campaign(&mut world).day += 1;
        let mind = &mut campaign(&mut world).psyche.minds[burnt];
        mind.feelings[Feeling::Grief as usize] = left;
        let fire = tell(&mut world, EventKind::Fire, 0, &[]);
        campaign(&mut world).psyche_tone(fire, -1);
        day_ends(&mut world);
        assert_eq!(feels(&world, burnt, Feeling::Grief), left.max(75));
    }
}

/// A widow in a town where someone dies every other week: each death hurts, and she still comes back
/// from it before the next, instead of mourning at the top for years.
#[test]
fn grief_comes_down_between_blows() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    let (dead, stranger) = (people[0], people[1]);
    let widow = housemate(&world, dead);
    aged(&mut world, widow, 30);
    let weekday = world.campaign().unwrap().lives[widow].offset;
    campaign(&mut world).day = weekday;
    dies(&mut world, dead, DeathCause::OldAge, None);
    day_ends(&mut world);
    assert_eq!(feels(&world, widow, Feeling::Grief), 160);
    let mut levels = Vec::new();
    for week_no in 1..=3 * 48 {
        campaign(&mut world).day += DAYS_PER_WEEK;
        week(&mut world, widow);
        levels.push(feels(&world, widow, Feeling::Grief));
        if week_no % 2 == 0 {
            tell(&mut world, EventKind::Death, 0, &[stranger]);
        }
        day_ends(&mut world);
    }
    let falls = levels.windows(2).filter(|pair| pair[1] < pair[0]).count();
    assert!(falls >= levels.len() / 2, "{levels:?}");
    // Past the first season it is a grief one can live with.
    assert!(levels[12..].iter().all(|&grief| grief <= 130), "{levels:?}");
    assert!(levels[levels.len() - 1] < 40, "{levels:?}");
}
