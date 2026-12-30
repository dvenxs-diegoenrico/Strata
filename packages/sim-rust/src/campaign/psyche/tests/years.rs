//! What time and a life do to a long mourning: living for blame does not deepen it, only coming to
//! terms ends it among all the ways to break, it takes years to fade, and no end goes untold.
use super::super::crises::Over;
use super::super::extremes::Extreme;
use super::super::mourning::Course;
use super::breaks::burden;
use super::mourning::{born, griefs, long_mourning, pair, rises};
use super::stress::week;
use super::view::{lines, name};
use super::worst::at_the_edge;
use super::*;

fn weeks(world: &mut World, person: usize, count: u32) {
    for _ in 0..count {
        campaign(world).day += DAYS_PER_WEEK;
        week(world, person);
    }
}

/// Nothing in them leads to an extreme, and somebody they think well of keeps loneliness away.
fn plain(world: &mut World, person: usize) {
    make(world, person, Disposition::Belonging, 200);
    make(world, person, Disposition::Pride, 100);
    make(world, person, Disposition::Discipline, 100);
    let friend = neighbours(world, 0, 9)[7];
    let opinions = &mut campaign(world).lives[person].opinions;
    opinions.push((friend, 60));
}

fn ends(world: &World, person: usize, extreme: Extreme) -> Vec<(u32, Option<usize>)> {
    let end = &rules().mourning.extremes[extreme as usize].end;
    let end = end.replace("{nombre}", &name(world, person));
    let end = end.split("{otro}").next().unwrap().to_owned();
    let events = world.campaign().unwrap().events.iter();
    let told = events.filter(|event| event.text.starts_with(&end));
    told.map(|event| (event.day, event.cause)).collect()
}

/// The anger of whoever lives for it is fed, and what is fed is not turned into grief.
#[test]
fn living_for_blame_does_not_deepen_the_grief() {
    let mut world = island(1_100);
    let rebel = neighbours(&world, 0, 9)[8];
    let (person, other) = pair(&mut world);
    born(&mut world, person, Disposition::Resilience, 60);
    born(&mut world, person, Disposition::Belonging, 200);
    make(&mut world, person, Disposition::Resilience, 60);
    plain(&mut world, person);
    make(&mut world, person, Disposition::Pride, 200);
    let war = rises(&mut world, rebel);
    dies(&mut world, other, DeathCause::War, Some(war));
    day_ends(&mut world);
    weeks(&mut world, person, 48);
    assert_eq!(griefs(&world, person)[0].extreme.unwrap().0, Extreme::Blame);
    let grief = |world: &World| feels(world, person, Feeling::Grief);
    let begun = grief(&world);
    for _ in 0..5 * 48 {
        weeks(&mut world, person, 1);
        assert!(grief(&world) <= begun, "{} {begun}", grief(&world));
        assert!(feels(&world, person, Feeling::Anger) >= rules().mourning.anger);
    }
}

/// Whoever breaks goes on mourning, unless they come to terms with that death.
#[test]
fn only_coming_to_terms_lifts_a_mourning() {
    for (crisis, ended, lifts) in [
        (Crisis::Acceptance, false, true),
        (Crisis::SecondWind, false, true),
        (Crisis::TurnToGod, false, true),
        (Crisis::Hardening, false, false),
        (Crisis::Collapse, false, false),
        (Crisis::Vow, false, false),
        (Crisis::LossOfFaith, false, false),
        (Crisis::GivingUp, false, false),
        // Nor when their story of collapses had ended, and nothing they carry weighs.
        (Crisis::Collapse, true, false),
        (Crisis::Vow, true, false),
        (Crisis::LossOfFaith, true, false),
        (Crisis::GivingUp, true, false),
        (Crisis::Acceptance, true, true),
    ] {
        let mut world = island(1_100);
        let foe = neighbours(&world, 0, 9)[8];
        let breaks = |world: &mut World, person: usize, crisis: Crisis, event: usize| {
            let other = (crisis == Crisis::Vow).then_some(foe);
            let over = Over {
                memory: Some(0),
                event,
                other,
                ..NOBODY
            };
            with(world, |campaign, world| {
                campaign.go_through(world, person, crisis, &over)
            })
        };
        if ended {
            let person = neighbours(&world, 0, 1)[0];
            let fear = (Feeling::Fear, 90, Blame::Nobody, Role::Subject);
            let past = burden(&mut world, person, EventKind::Fire, &[person], fear);
            breaks(&mut world, person, Crisis::Acceptance, past);
            campaign(&mut world).psyche.minds[person].memories.clear();
        }
        let (person, _, death) = long_mourning(&mut world);
        breaks(&mut world, person, crisis, death);
        let lifted = !griefs(&world, person)[0].is_long();
        assert_eq!(lifted, lifts, "{crisis:?} {ended}");
    }
}

const NOBODY: Over = Over {
    memory: None,
    event: 0,
    other: None,
    mourned: None,
};

/// Little of it is left long before it is over: not until three years have gone by.
#[test]
fn it_is_the_years_that_lift_it_and_the_page_says_so() {
    let mut world = island(1_100);
    let (person, other, _) = long_mourning(&mut world);
    plain(&mut world, person);
    let least = 3 * DAYS_PER_YEAR;
    for days in [DAYS_PER_YEAR, least - 1, least] {
        campaign(&mut world).day = griefs(&world, person)[0].day + days;
        campaign(&mut world).psyche.minds[person].feelings = [0; 10];
        week(&mut world, person);
        assert_eq!(griefs(&world, person)[0].is_long(), days < least, "{days}");
    }
    let lines = lines(&world, person);
    let line = lines.iter().find(|line| line.starts_with("Duelo: "));
    let said = format!(
        "Duelo: Va saliendo del duelo por {}, con los años.",
        name(&world, other)
    );
    assert_eq!(line, Some(&said));
}

/// Whoever goes to bury somebody else is consoled as anyone is, and comes home to their own.
#[test]
fn a_later_funeral_ends_no_mourning() {
    let mut world = island(1_100);
    let (person, ..) = long_mourning(&mut world);
    plain(&mut world, person);
    let felt = |world: &mut World, feeling: Feeling, level: u8| {
        campaign(world).psyche.minds[person].feelings[feeling as usize] = level;
    };
    for _ in 0..4 {
        campaign(&mut world).day += DAYS_PER_YEAR / 2;
        felt(&mut world, Feeling::Grief, rules().mourning.settles_at);
        tell(&mut world, EventKind::Funeral, 0, &[person]);
        day_ends(&mut world);
        let left = feels(&world, person, Feeling::Grief);
        assert_eq!(left, rules().mourning.settles_at);
        week(&mut world, person);
        assert!(griefs(&world, person)[0].is_long());
    }
    // What is over that eases as in anyone.
    felt(&mut world, Feeling::Grief, 200);
    tell(&mut world, EventKind::Funeral, 0, &[person]);
    day_ends(&mut world);
    assert!(feels(&world, person, Feeling::Grief) < 200);
}

/// A loss that hardly touched them is no long mourning, whatever its sum: it is counted for what
/// it was. And so is one that a crisis got them over within the year.
#[test]
fn courses_are_counted_as_they_went() {
    let mut world = island(1_100);
    let (person, other) = pair(&mut world);
    born(&mut world, person, Disposition::Resilience, 0);
    born(&mut world, person, Disposition::Belonging, 255);
    // So calm, and so little to do with each other, that there is little to feel.
    campaign(&mut world).lives[person].traits[4] = 0;
    let mut opinions = campaign(&mut world).lives[person].opinions.iter_mut();
    opinions.find(|(peer, _)| *peer == other).unwrap().1 = -60;
    dies(&mut world, other, DeathCause::War, None);
    day_ends(&mut world);
    let felt = feels(&world, person, Feeling::Grief);
    assert!(felt > 0);
    assert!(felt < rules().mourning.faded_under, "{felt}");
    assert_ne!(griefs(&world, person)[0].course, Course::Long);

    let mut world = island(1_100);
    let (person, _, death) = long_mourning(&mut world);
    let counted = |world: &World| world.campaign().unwrap().mourning_totals().courses;
    let before = counted(&world);
    let over = Over {
        memory: Some(0),
        event: death,
        ..NOBODY
    };
    with(&mut world, |campaign, world| {
        campaign.go_through(world, person, Crisis::SecondWind, &over)
    });
    let after = counted(&world);
    let (recovers, long) = (Course::Recovers as usize, Course::Long as usize);
    assert_eq!(after[recovers], before[recovers] + 1);
    assert_eq!(after[long], before[long] - 1);
}

/// The week they come to terms they come to nothing worse.
#[test]
fn no_extreme_begins_on_a_mourning_that_lifts() {
    let mut world = island(1_100);
    let (person, ..) = long_mourning(&mut world);
    plain(&mut world, person);
    make(&mut world, person, Disposition::Resilience, 220);
    make(&mut world, person, Disposition::Discipline, 200);
    campaign(&mut world).day += DAYS_PER_YEAR;
    super::stress::carry(&mut world, person, 1_000);
    week(&mut world, person);
    assert_eq!(mind(&world, person).crisis.unwrap().0, Crisis::SecondWind);
    let grief = griefs(&world, person)[0];
    assert!(!grief.is_long());
    assert_eq!(grief.extreme, None);
    assert_eq!(ends(&world, person, Extreme::Toil), []);
}

/// Past the most griefs one makes room, and it is never the one that has taken them over: its end
/// is told, with what ended it.
#[test]
fn no_end_goes_untold() {
    let mut world = island(1_100);
    let (person, ..) = long_mourning(&mut world);
    plain(&mut world, person);
    make(&mut world, person, Disposition::Discipline, 200);
    campaign(&mut world).day += DAYS_PER_YEAR;
    week(&mut world, person);
    assert_eq!(griefs(&world, person)[0].extreme.unwrap().0, Extreme::Toil);
    let others: Vec<usize> = neighbours(&world, 0, 17).into_iter().skip(10).collect();
    for friend in others {
        let opinions = &mut campaign(&mut world).lives[person].opinions;
        opinions.push((friend, 100));
        dies(&mut world, friend, DeathCause::OldAge, None);
        day_ends(&mut world);
        campaign(&mut world).psyche.minds[person]
            .griefs
            .last_mut()
            .unwrap()
            .course = Course::Long;
    }
    assert!(mind(&world, person).extreme().is_some());
    let child = neighbours(&world, 0, 9)[8];
    let birth = tell(&mut world, EventKind::Birth, 0, &[child, person]);
    campaign(&mut world).day += DAYS_PER_YEAR;
    let again = tell(&mut world, EventKind::Birth, 0, &[person, child]);
    day_ends(&mut world);
    let told = ends(&world, person, Extreme::Toil);
    assert_eq!(told.len(), 1);
    assert!([Some(birth), Some(again)].contains(&told[0].1));
}

/// Whoever makes their peace with a brother, turns to God or finds new strength over something else
/// still mourns, whether or not their story of collapses had ended: only the mourning of the very
/// death they leave behind begins to lift.
#[test]
fn what_is_left_behind_lifts_its_own_mourning_and_no_other() {
    use Crisis::{Reconciliation, SecondWind, TurnToGod};
    for crisis in [SecondWind, TurnToGod, Reconciliation] {
        for (ended, over_it) in [(false, false), (true, false), (false, true), (true, true)] {
            let mut world = island(1_100);
            let brother = neighbours(&world, 0, 9)[8];
            let (person, _, death) = long_mourning(&mut world);
            campaign(&mut world).psyche.minds[person].fall.ended = ended;
            let with_him = (Feeling::Anger, 90, Blame::Person(brother), Role::Subject);
            let quarrel = burden(&mut world, person, EventKind::Bond, &[person], with_him);
            if over_it {
                let mind = &mut campaign(&mut world).psyche.minds[person];
                mind.memories[0].blame = Blame::Person(brother);
            }
            let over = Over {
                memory: Some(usize::from(!over_it)),
                event: if over_it { death } else { quarrel },
                other: (crisis == Reconciliation).then_some(brother),
                mourned: None,
            };
            with(&mut world, |campaign, world| {
                campaign.go_through(world, person, crisis, &over)
            });
            let long = griefs(&world, person)[0].is_long();
            assert_eq!(long, !over_it, "{crisis:?} {ended}");
            let page = lines(&world, person);
            let line = page
                .iter()
                .find(|line| line.starts_with("Duelo: "))
                .unwrap();
            assert_eq!(line.contains("Va saliendo"), over_it, "{line}");
        }
    }
}

/// Of two deaths, the one they leave behind, and the other goes on.
#[test]
fn each_death_is_left_behind_by_itself() {
    let mut world = island(1_100);
    let (person, ..) = long_mourning(&mut world);
    let loss = (Feeling::Grief, 100, Blame::Nobody, Role::Friend);
    let other = burden(&mut world, person, EventKind::Death, &[person], loss);
    let mind_ = &mut campaign(&mut world).psyche.minds[person];
    let mut second = mind_.griefs[0];
    second.event = other;
    mind_.griefs.push(second);
    let over = Over {
        memory: Some(1),
        event: other,
        ..NOBODY
    };
    with(&mut world, |campaign, world| {
        campaign.go_through(world, person, Crisis::SecondWind, &over)
    });
    let long: Vec<bool> = griefs(&world, person)
        .iter()
        .map(|of| of.is_long())
        .collect();
    assert_eq!(long, [true, false]);
}

/// Somebody stays with them over the loss that brought them there; one of these months goes on.
#[test]
fn company_lifts_nothing_within_the_year() {
    let year = DAYS_PER_YEAR;
    for (days, long) in [(year - 1, true), (year, false)] {
        let mut world = island(1_100);
        let (person, _) = at_the_edge(&mut world);
        let friend = neighbours(&world, 0, 9)[8];
        aged(&mut world, friend, 30);
        campaign(&mut world).lives[person].opinions = vec![(friend, 80)];
        campaign(&mut world).lives[friend].opinions = vec![(person, 80)];
        let today = campaign(&mut world).day;
        let mind_ = &mut campaign(&mut world).psyche.minds[person];
        let mut second = mind_.griefs[0];
        (second.day, second.extreme) = (today - days, None);
        mind_.griefs.push(second);
        super::stress::carry(&mut world, person, 1_000);
        with(&mut world, |campaign, world| {
            campaign.worst_days(world, person)
        });
        assert_eq!(world.campaign().unwrap().mourning_totals().stayed, 1);
        assert!(!griefs(&world, person)[0].is_long());
        assert_eq!(griefs(&world, person)[1].is_long(), long, "{days}");
    }
}

/// Another loss does deepen it, though it comes as anger: when that cools, there is grief under it.
#[test]
fn another_loss_deepens_what_an_extreme_holds() {
    for (cause, feeling) in [
        (DeathCause::OldAge, Feeling::Grief),
        (DeathCause::Hunger, Feeling::Anger),
    ] {
        let mut world = island(1_100);
        let people = neighbours(&world, 0, 9);
        let (friend, ruler) = (people[3], people[4]);
        seat(&mut world, 0, ruler);
        let (person, _, death) = long_mourning(&mut world);
        plain(&mut world, person);
        make(&mut world, person, Disposition::Trust, 0);
        make(&mut world, person, Disposition::Resilience, 60);
        weeks(&mut world, person, 20);
        let begun = feels(&world, person, Feeling::Grief);
        let grief = &mut campaign(&mut world).psyche.minds[person].griefs[0];
        (grief.extreme, grief.most) = (Some((Extreme::Toil, death)), begun);
        campaign(&mut world).lives[person]
            .opinions
            .insert(0, (friend, 100));
        let behind = (cause == DeathCause::Hunger)
            .then(|| tell(&mut world, EventKind::Hunger, 0, &[friend]));
        dies(&mut world, friend, cause, behind);
        day_ends(&mut world);
        assert_eq!(griefs(&world, person)[1].feeling, feeling);
        campaign(&mut world).psyche.minds[person].griefs[1].course = Course::Long;
        let most = griefs(&world, person)[0].most;
        assert!(most > begun + 20, "{feeling:?} {most} {begun}");
        let mut deepest = 0;
        for _ in 0..30 {
            weeks(&mut world, person, 1);
            deepest = deepest.max(feels(&world, person, Feeling::Grief));
        }
        assert!(
            (begun + 20..=most).contains(&deepest),
            "{feeling:?} {deepest}"
        );
    }
}
