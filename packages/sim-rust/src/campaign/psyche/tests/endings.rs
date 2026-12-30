//! How a story of collapses ends, and that it has ended: the same burdens never break them again.
use super::super::crises::Over;
use super::breaks::{breaks, burden, mourner};
use super::crises::crisis;
use super::mourning::long_mourning;
use super::stress::{carry, week};
use super::*;

const LATER: u32 = 2 * DAYS_PER_YEAR;

/// Someone who has collapsed twice over the loss they have mourned for years.
fn collapsed_twice(world: &mut World) -> (usize, usize) {
    let (person, _, loss) = mourner(world);
    for _ in 0..2 {
        assert_eq!(breaks(world, person).0, Crisis::Collapse);
        campaign(world).day += LATER;
    }
    (person, loss)
}

/// Whether they break in the next ten years, however much they carry.
fn breaks_again(world: &mut World, person: usize) -> bool {
    let before = mind(world, person).crisis;
    for _ in 0..10 * DAYS_PER_YEAR / DAYS_PER_WEEK {
        campaign(world).day += DAYS_PER_WEEK;
        carry(world, person, 1_000);
        week(world, person);
    }
    mind(world, person).crisis != before
}

#[test]
fn a_third_collapse_is_the_end_of_the_story_by_temper() {
    use Disposition::{Empathy, Resilience, Trust};
    let of = |side: Disposition| {
        let any = &rules().crises.kinds[Crisis::Hardening as usize].any;
        any.iter().find(|(of, _)| *of == side).unwrap().1[1]
    };
    for (side, level, expected) in [
        (Trust, 128, Crisis::Acceptance),
        (Trust, of(Trust) + 1, Crisis::Acceptance),
        (Trust, of(Trust), Crisis::Hardening),
        (Resilience, of(Resilience) + 1, Crisis::Acceptance),
        (Resilience, of(Resilience), Crisis::Hardening),
    ] {
        let mut world = island(1_100);
        let (person, loss) = collapsed_twice(&mut world);
        make(&mut world, person, side, level);
        let before = mind(&world, person).character;
        let (kind, cause, with) = breaks(&mut world, person);
        assert_eq!(
            (kind, cause, with),
            (expected, loss, vec![]),
            "{side:?} {level}"
        );
        let name = world.people[person].name(person);
        let text = match kind {
            Crisis::Acceptance => "aprendió a vivir con lo que lleva dentro",
            _ => "se endureció por dentro",
        };
        assert_eq!(
            crisis(&world, person).unwrap().1.text,
            format!("{name} {text}.")
        );
        let after = mind(&world, person);
        assert_eq!((after.stress, after.memories.len()), (0, 1), "remembered");
        let more = |side: Disposition| after.character[side as usize].cmp(&before[side as usize]);
        use std::cmp::Ordering::{Equal, Greater, Less};
        let changed = [Resilience, Empathy, Trust].map(more);
        assert_eq!(
            changed,
            match kind {
                Crisis::Acceptance => [Greater, Equal, Equal],
                _ => [Equal, Less, Less],
            }
        );
    }
}

#[test]
fn the_same_burdens_never_break_them_again_and_a_new_loss_can() {
    let ended = || {
        let mut world = island(1_100);
        let (person, _) = collapsed_twice(&mut world);
        assert_eq!(breaks(&mut world, person).0, Crisis::Acceptance);
        assert!(!breaks_again(&mut world, person));
        // What the collapses took is given back (`tests/mourning.rs`).
        campaign(&mut world).psyche.minds[person].fall.worn = 0;
        (world, person)
    };
    let heavy = rules().crises.heavy_from;
    for (weight, broken) in [(heavy, true), (heavy - 1, false)] {
        let (mut world, person) = ended();
        let grief = (Feeling::Grief, weight, Blame::Nobody, Role::Household);
        let loss = burden(&mut world, person, EventKind::Death, &[], grief);
        assert_eq!(breaks_again(&mut world, person), broken, "{weight}");
        if broken {
            // It is the new one that breaks them, not the older and heavier.
            assert_eq!(crisis(&world, person).unwrap().1.cause, Some(loss));
            assert!(mind(&world, person).memories.iter().all(|m| m.settled));
            // And so does the next: only what they had come to terms with is behind them.
            let next = burden(&mut world, person, EventKind::Death, &[], grief);
            assert!(breaks_again(&mut world, person));
            let (_, told) = crisis(&world, person).unwrap();
            assert_eq!(told.cause, Some(next));
        }
    }
    // A loss that did not break them within the year is one more they live with.
    let (mut world, person) = ended();
    let grief = (Feeling::Grief, 255, Blame::Nobody, Role::Household);
    burden(&mut world, person, EventKind::Death, &[], grief);
    campaign(&mut world).day += DAYS_PER_YEAR;
    assert!(!breaks_again(&mut world, person));
    // Nor does the news of another's death bring theirs back.
    let (mut world, person) = ended();
    let stranger = neighbours(&world, 0, 9)[8];
    dies(&mut world, stranger, DeathCause::OldAge, None);
    day_ends(&mut world);
    assert_eq!(feels(&world, person, Feeling::Grief), 0);
    // The same thing again, to them, is a new one.
    let mate = housemate(&world, person);
    dies(&mut world, mate, DeathCause::OldAge, None);
    day_ends(&mut world);
    assert!(breaks_again(&mut world, person));
}

/// A home is a home: the second to die in one counts, though they were used to it and thought
/// nothing much of them. A second friend does not.
#[test]
fn a_second_death_at_home_is_a_heavy_blow() {
    for (at_home, broken) in [(true, true), (false, false)] {
        let mut world = island(1_100);
        let (person, _) = collapsed_twice(&mut world);
        let dead = if at_home {
            housemate(&world, person)
        } else {
            let friend = neighbours(&world, 0, 9)[8];
            campaign(&mut world).lives[person].opinions = vec![(friend, 60)];
            friend
        };
        assert_eq!(breaks(&mut world, person).0, Crisis::Acceptance);
        campaign(&mut world).day += LATER;
        let role = if at_home {
            Role::Household
        } else {
            Role::Friend
        };
        let death = tell(&mut world, EventKind::Death, 0, &[dead]);
        let entry = world.campaign().unwrap().entry(death).unwrap();
        let mind = &mut campaign(&mut world).psyche.minds[person];
        mind.grow_used(entry, role);
        dies(&mut world, dead, DeathCause::OldAge, None);
        day_ends(&mut world);
        let last = &mind_of(&world, person).latest;
        assert!(last.amount < rules().crises.heavy_from, "{}", last.amount);
        assert_eq!(breaks_again(&mut world, person), broken);
    }
}

/// Their last memory.
fn mind_of(world: &World, person: usize) -> &Memory {
    mind(world, person).memories.last().unwrap()
}

/// Struck anew, it is another story: they collapse over that, and not over what they knew.
#[test]
fn a_fresh_loss_is_not_the_same_burden() {
    let mut world = island(1_100);
    let (person, _) = collapsed_twice(&mut world);
    let grief = (Feeling::Grief, 150, Blame::Nobody, Role::Household);
    let fresh = burden(&mut world, person, EventKind::Death, &[], grief);
    let (kind, cause, _) = breaks(&mut world, person);
    assert_eq!((kind, cause), (Crisis::Collapse, fresh));
}

/// Two brothers dead years apart can be one memory. Whoever leaves it behind over the first has not
/// done with the second, dead two months ago; with one dead a year or more they have.
#[test]
fn a_memory_of_two_deaths_is_left_behind_for_the_one_that_is_told() {
    let year = DAYS_PER_YEAR;
    let recent = 2 * DAYS_PER_MONTH;
    for (since, told_last, long) in [
        (recent, false, [false, true]),
        (recent, true, [false, false]),
        (year - 1, false, [false, true]),
        (year, false, [false, false]),
    ] {
        for crisis in [Crisis::SecondWind, Crisis::TurnToGod] {
            let mut world = island(1_100);
            let (person, _, first) = long_mourning(&mut world);
            campaign(&mut world).day += 6 * year;
            let last = tell(&mut world, EventKind::Death, 0, &[person]);
            let campaign_ = campaign(&mut world);
            let day = campaign_.day - since;
            let mind_ = &mut campaign_.psyche.minds[person];
            let latest = &mut mind_.memories[0].latest;
            (latest.event, latest.day) = (last, day);
            let mut second = mind_.griefs[0];
            (second.event, second.day) = (last, day);
            mind_.griefs.push(second);
            let over = Over {
                memory: Some(0),
                event: if told_last { last } else { first },
                other: None,
                mourned: None,
            };
            with(&mut world, |campaign, world| {
                campaign.go_through(world, person, crisis, &over)
            });
            let griefs = mind(&world, person).griefs.iter();
            let still: Vec<bool> = griefs.map(|grief| grief.is_long()).collect();
            assert_eq!(still, long, "{crisis:?} {since} {told_last}");
        }
    }
}
