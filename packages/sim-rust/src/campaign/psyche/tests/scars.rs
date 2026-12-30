//! The mark that each collapse leaves, and what gives it back.
use super::breaks::breaks;
use super::stress::week;
use super::*;

#[test]
fn each_collapse_leaves_a_mark_and_calm_gives_it_back() {
    let mark = &rules().crises.mark;
    let mut world = island(1_100);
    let (person, ..) = super::breaks::mourner(&mut world);
    let whole = mind(&world, person).breaking_point();
    let mut last = whole;
    for times in 1..=2 {
        assert_eq!(breaks(&mut world, person).0, Crisis::Collapse);
        let now = mind(&world, person).breaking_point();
        // Two quiet years give a little of it back.
        let lost = (mark.collapse * times).min(mark.most);
        assert!(
            (lost - 4 * mark.dear..=lost).contains(&(whole - now)),
            "{now}"
        );
        assert!(now < last);
        last = now;
        campaign(&mut world).day += rules().crises.quiet_days;
    }
    let calm = |world: &mut World, dear: bool| {
        campaign(world).psyche.minds[person].fall.worn = 100;
        let mut mind = mind(world, person).clone();
        for week in 1..=48 {
            mind.mend(Some(week * DAYS_PER_WEEK), dear);
        }
        mind.fall.worn
    };
    let (alone, with) = (calm(&mut world, false), calm(&mut world, true));
    assert!(with < alone && alone < 100, "{with} {alone}");
    // In time, all of it, and no more than there was.
    let mut mind = mind(&world, person).clone();
    for week in 1..=48 * 40 {
        mind.mend(Some(week * DAYS_PER_WEEK), false);
    }
    assert_eq!(mind.breaking_point(), whole);
}

/// An ending settles what they carried, and gives nothing back of what the collapses took: only calm
/// does, and less to whoever hardened.
#[test]
fn no_ending_heals_and_the_hardened_heal_slower() {
    use Disposition::{Resilience, Trust};
    let after = |trust: u8, end: Crisis| {
        let mut world = island(1_100);
        let (person, ..) = super::breaks::mourner(&mut world);
        make(&mut world, person, Trust, trust);
        make(&mut world, person, Resilience, 60);
        for _ in 0..2 {
            assert_eq!(breaks(&mut world, person).0, Crisis::Collapse);
            campaign(&mut world).day += rules().crises.quiet_days;
        }
        let worn = mind(&world, person).fall.worn;
        assert_eq!(breaks(&mut world, person).0, end);
        assert!(worn - mind(&world, person).fall.worn <= rules().crises.mark.dear);
        let mut mind = mind(&world, person).clone();
        for week in 1..=240 {
            mind.mend(Some(week * DAYS_PER_WEEK), false);
        }
        (worn, mind.fall.worn)
    };
    let (terms, hard) = (after(200, Crisis::Acceptance), after(20, Crisis::Hardening));
    assert_eq!(terms.0, hard.0);
    assert!(terms.1 < hard.1 && hard.1 < hard.0, "{terms:?} {hard:?}");
}

/// What anyone would bear after a collapse is too much after two: everything weighs more on them.
#[test]
fn after_two_collapses_everything_weighs_more() {
    let load = |collapses: u16| {
        let mut world = island(1_100);
        let person = neighbours(&world, 0, 1)[0];
        let friend = neighbours(&world, 0, 9)[8];
        campaign(&mut world).lives[person].opinions = vec![(friend, 60)];
        campaign(&mut world).psyche.minds[person].fall.worn =
            rules().crises.mark.collapse * collapses;
        super::stress::carry(&mut world, person, 200);
        for _ in 0..20 {
            campaign(&mut world).lives[person].activity = Activity::Work;
            let felt = &mut campaign(&mut world).psyche.minds[person].feelings;
            *felt = [0; 10];
            felt[Feeling::Fear as usize] = 190;
            week(&mut world, person);
        }
        mind(&world, person).stress
    };
    assert_eq!(load(0), load(1));
    assert!(load(1) <= 200 && load(2) > 200, "{} {}", load(1), load(2));
    assert!(load(3) > load(2));
}

/// It takes less to break anew whoever has collapsed, but never a trifle.
#[test]
fn a_lighter_blow_breaks_whoever_is_worn() {
    let heavy = rules().crises.heavy_from;
    for (worn, weight, struck) in [
        (0, heavy - 1, false),
        (90, heavy - 29, true),
        (90, heavy - 31, false),
        (u16::MAX / 100, rules().memory.keep_from - 1, false),
    ] {
        let mut world = island(1_100);
        let person = neighbours(&world, 0, 1)[0];
        let blow = (Feeling::Grief, weight, Blame::Nobody, Role::Friend);
        super::breaks::burden(&mut world, person, EventKind::Death, &[], blow);
        let day = campaign(&mut world).day;
        campaign(&mut world).psyche.minds[person].fall.worn = worn;
        assert_eq!(
            mind(&world, person).has_fresh_blow(day),
            struck,
            "{worn} {weight}"
        );
    }
}
