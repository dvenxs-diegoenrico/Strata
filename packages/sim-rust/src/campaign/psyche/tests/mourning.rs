//! The course a loss takes in each, what lifts a long one, and the mark each collapse leaves.
use super::super::mourning::{Course, Grief};
use super::breaks::breaks;
use super::stress::week;
use super::*;

/// Someone grown who lives with one other person, whom they think well of.
pub(super) fn pair(world: &mut World) -> (usize, usize) {
    let person = neighbours(world, 0, 1)[0];
    let other = housemate(world, person);
    let spare = neighbours(world, 0, 9)[8];
    aged(world, person, 40);
    aged(world, other, 40);
    let campaign = campaign(world);
    let (home, away) = (
        campaign.lives[person].household,
        campaign.lives[spare].household,
    );
    // The others of the house go to live elsewhere, and are nobody to them.
    let rest: Vec<usize> = campaign.homes[home].members.clone();
    campaign.homes[home].members = vec![person, other];
    for id in rest.into_iter().filter(|id| ![person, other].contains(id)) {
        campaign.homes[away].members.push(id);
        campaign.lives[id].household = away;
        campaign.lives[person].opinions.push((id, -100));
    }
    campaign.lives[person].opinions.push((other, 40));
    world.people[person].partner = Some(other);
    world.people[other].partner = Some(person);
    (person, other)
}

pub(super) fn born(world: &mut World, person: usize, side: Disposition, level: u8) {
    campaign(world).psyche.minds[person].born[side as usize] = level;
}

pub(super) fn griefs(world: &World, person: usize) -> &[Grief] {
    &mind(world, person).griefs
}

/// They lose whom they live with, and it is a long mourning.
pub(super) fn long_mourning(world: &mut World) -> (usize, usize, usize) {
    let (person, other) = pair(world);
    born(world, person, Disposition::Resilience, 60);
    born(world, person, Disposition::Belonging, 200);
    let death = dies(world, other, DeathCause::OldAge, None);
    day_ends(world);
    assert_eq!(griefs(world, person)[0].course, Course::Long);
    (person, other, death)
}

/// Somebody raises the town, and it is told by their name.
pub(super) fn rises(world: &mut World, by: usize) -> usize {
    let told = format!("{} levanta el pueblo.", world.people[by].name(by));
    let war = tell(world, EventKind::War, 0, &[by]);
    campaign(world).events[war].text = told;
    war
}

fn course(set: impl FnOnce(&mut World, usize, usize)) -> Option<Course> {
    let mut world = island(1_100);
    let (person, other) = pair(&mut world);
    set(&mut world, person, other);
    dies(&mut world, other, DeathCause::OldAge, None);
    day_ends(&mut world);
    griefs(&world, person).last().map(|grief| grief.course)
}

#[test]
fn the_same_death_takes_three_courses_in_three_people() {
    use Disposition::{Belonging, Resilience};
    for (resilience, belonging, expected) in [
        (200, 80, Course::HoldsUp),
        (128, 128, Course::Recovers),
        (60, 200, Course::Long),
    ] {
        let taken = course(|world, person, _| {
            born(world, person, Resilience, resilience);
            born(world, person, Belonging, belonging);
        });
        assert_eq!(taken, Some(expected), "{resilience} {belonging}");
    }
    // It is who they were born, not what life has made of them.
    let taken = course(|world, person, _| make(world, person, Resilience, 60));
    assert_eq!(taken, Some(Course::Recovers));
}

#[test]
fn it_goes_deeper_the_more_they_loved_them_and_the_fewer_they_have() {
    let thinks = |by: i8| {
        course(move |world, person, other| {
            let mut opinions = campaign(world).lives[person].opinions.iter_mut();
            opinions.find(|(peer, _)| *peer == other).unwrap().1 = by;
        })
    };
    assert_eq!(thinks(-40), Some(Course::HoldsUp));
    assert_eq!(thinks(40), Some(Course::Recovers));
    assert_eq!(thinks(100), Some(Course::Long));
    // A child of theirs at home keeps them from the worst of it.
    let with_a_child = course(|world, person, other| {
        let child = neighbours(world, 0, 9)[7];
        campaign(world).lives[person]
            .opinions
            .iter_mut()
            .find(|(peer, _)| *peer == other)
            .unwrap()
            .1 = 100;
        world.people[child].parents = Some([person, other]);
        let home = campaign(world).lives[person].household;
        let old = campaign(world).lives[child].household;
        campaign(world).homes[old].members.retain(|&id| id != child);
        campaign(world).homes[home].members.push(child);
        campaign(world).lives[child].household = home;
    });
    assert_eq!(with_a_child, Some(Course::Recovers));
    // And two other losses within two years make it longer.
    let third = course(|world, person, other| {
        let day = campaign(world).day;
        let lost = Grief {
            dead: other,
            event: 0,
            day,
            course: Course::HoldsUp,
            feeling: Feeling::Grief,
            role: Role::Partner,
            blame: Blame::Nobody,
            ruler: None,
            lifted: None,
            extreme: None,
            guilty: None,
            most: 0,
        };
        campaign(world).psyche.minds[person].griefs = vec![lost; 2];
    });
    assert_eq!(third, Some(Course::Long));
}

/// A stranger, or a friend like any other, is grieved and that is all.
#[test]
fn only_somebody_close_is_mourned() {
    for (opinion, mourned) in [(60, false), (70, true)] {
        let mut world = island(1_100);
        let people = neighbours(&world, 0, 9);
        let (person, friend) = (people[0], people[8]);
        campaign(&mut world).lives[person].opinions = vec![(friend, opinion)];
        dies(&mut world, friend, DeathCause::OldAge, None);
        day_ends(&mut world);
        assert!(feels(&world, person, Feeling::Grief) > 0);
        assert_eq!(!griefs(&world, person).is_empty(), mourned, "{opinion}");
    }
}

/// What is left of the grief after so many weeks of whoever is born one way or the other.
#[test]
fn grief_fades_as_its_course_says_and_the_memory_stays_whole() {
    let left = |course: Course| {
        let mut world = island(1_100);
        let (person, ..) = long_mourning(&mut world);
        let mind_ = &mut campaign(&mut world).psyche.minds[person];
        mind_.griefs[0].course = course;
        mind_.feelings[Feeling::Grief as usize] = 200;
        let weight = mind_.memories[0].weight;
        for _ in 0..48 {
            campaign(&mut world).day += DAYS_PER_WEEK;
            week(&mut world, person);
        }
        assert_eq!(mind(&world, person).memories[0].weight, weight);
        feels(&world, person, Feeling::Grief)
    };
    let [holds, recovers, long] = [Course::HoldsUp, Course::Recovers, Course::Long].map(left);
    assert!(
        holds < recovers && recovers < long,
        "{holds} {recovers} {long}"
    );
    // The first blow eases, as any; what it settles at is what hardly leaves.
    let settles = i32::from(rules().mourning.settles_at);
    assert!(
        (settles - 12..=settles).contains(&i32::from(long)),
        "{long}"
    );
}

/// A long mourning weighs, and is no life of breaking: by itself nobody breaks over it in five years.
/// With something else on top they can.
#[test]
fn a_long_mourning_alone_breaks_nobody() {
    let after = |fear: u8| {
        let mut world = island(1_100);
        let (person, ..) = long_mourning(&mut world);
        // Somebody they think well of, or it would be loneliness that broke them.
        let friend = neighbours(&world, 0, 9)[8];
        campaign(&mut world).lives[person]
            .opinions
            .push((friend, 60));
        // No taste for work nor for shutting themselves away: no extreme.
        make(&mut world, person, Disposition::Discipline, 100);
        make(&mut world, person, Disposition::Belonging, 200);
        make(&mut world, person, Disposition::Resilience, 60);
        for _ in 0..5 * 48 {
            campaign(&mut world).day += DAYS_PER_WEEK;
            campaign(&mut world).lives[person].activity = Activity::Work;
            let felt = &mut campaign(&mut world).psyche.minds[person].feelings;
            felt[Feeling::Fear as usize] = felt[Feeling::Fear as usize].max(fear);
            week(&mut world, person);
        }
        assert!(griefs(&world, person)[0].is_long());
        assert!(feels(&world, person, Feeling::Grief) > 30);
        mind(&world, person).crisis
    };
    assert_eq!(after(0), None);
    assert!(after(150).is_some());
}

/// Whoever is angry over a death grieves under it, and it comes out as the anger cools.
#[test]
fn under_the_anger_there_is_grief() {
    let mut world = island(1_100);
    let (person, ..) = long_mourning(&mut world);
    let mind_ = &mut campaign(&mut world).psyche.minds[person];
    mind_.griefs[0].feeling = Feeling::Anger;
    mind_.feelings = [0; 10];
    mind_.feelings[Feeling::Anger as usize] = 200;
    for _ in 0..12 {
        campaign(&mut world).day += DAYS_PER_WEEK;
        week(&mut world, person);
    }
    let both = [Feeling::Anger, Feeling::Grief].map(|feeling| feels(&world, person, feeling));
    assert!(both[0] < 160 && both[1] > 30, "{both:?}");
    assert!((190..=200).contains(&(both[0] + both[1])), "{both:?}");
    // Then the grief settles where any long mourning does.
    for _ in 0..48 {
        campaign(&mut world).day += DAYS_PER_WEEK;
        week(&mut world, person);
    }
    assert_eq!(griefs(&world, person)[0].feeling, Feeling::Grief);
    let settles = rules().mourning.settles_at;
    assert!(feels(&world, person, Feeling::Grief) > settles - 15);
}

/// The longest rules: whoever is in one gains nothing from a lighter loss.
#[test]
fn of_several_griefs_the_longest_rules() {
    let mut world = island(1_100);
    let (person, ..) = long_mourning(&mut world);
    let mut lighter = griefs(&world, person)[0];
    lighter.course = Course::HoldsUp;
    let mind_ = &mut campaign(&mut world).psyche.minds[person];
    mind_.griefs.push(lighter);
    // What it has settled at.
    mind_.feelings[Feeling::Grief as usize] = rules().mourning.settles_at;
    let day = lighter.day;
    assert_eq!(mind_.mourns_at(Feeling::Grief, day, 10), 1);
    // And it says nothing of what else they feel.
    assert_eq!(mind_.mourns_at(Feeling::Fear, day, 10), 10);
}

#[test]
fn what_lifts_a_long_mourning_does_and_nothing_else() {
    enum News {
        Told(EventKind, i8, bool),
        Terms,
        Years,
    }
    use News::{Terms, Told, Years};
    for (name, news, lifts) in [
        ("birth", Told(EventKind::Birth, 0, true), true),
        ("wedding", Told(EventKind::Marriage, 0, true), true),
        ("friend", Told(EventKind::Bond, 1, true), true),
        ("quarrel", Told(EventKind::Bond, -1, true), false),
        ("rise", Told(EventKind::Career, 1, false), false),
        ("recovery", Told(EventKind::Recovery, 0, false), false),
        ("illness", Told(EventKind::Illness, 0, false), false),
        ("terms", Terms, true),
        ("years", Years, true),
    ] {
        let mut world = island(1_100);
        let (person, _, death) = long_mourning(&mut world);
        let friend = neighbours(&world, 0, 9)[8];
        let tell_news = |world: &mut World| match news {
            Told(kind, tone, both) => {
                let actors = [person, friend];
                let event = tell(world, kind, 0, &actors[..1 + usize::from(both)]);
                campaign(world).psyche_tone(event, tone);
                day_ends(world);
                event
            }
            Terms => {
                campaign(world).psyche.minds[person].fall = Default::default();
                make(world, person, Disposition::Resilience, 200);
                assert_eq!(breaks(world, person).0, Crisis::SecondWind);
                mind(world, person).crisis.unwrap().1
            }
            Years => {
                campaign(world).day += rules().mourning.years * DAYS_PER_YEAR;
                week(world, person);
                death
            }
        };
        if matches!(news, Told(..)) {
            // Nothing consoles anybody in the first year.
            tell_news(&mut world);
            assert!(griefs(&world, person)[0].is_long(), "{name}");
            campaign(&mut world).day += DAYS_PER_YEAR;
        }
        let why = tell_news(&mut world);
        let grief = griefs(&world, person)[0];
        assert_eq!(
            grief.lifted.map(|(_, why)| why),
            lifts.then_some(why),
            "{name}"
        );
        if lifts {
            let day = campaign(&mut world).day;
            let mind = mind(&world, person);
            assert_eq!(mind.mourns_at(Feeling::Grief, day, 10), 10, "{name}");
        }
    }
}

#[test]
fn a_page_says_whom_they_mourn_and_what_lifts_it() {
    let mut world = island(1_100);
    let (person, other, _) = long_mourning(&mut world);
    let name = world.people[other].name(other);
    let said = |world: &World| {
        let campaign = world.campaign().unwrap();
        let lines = campaign.mind_lines(world, person).unwrap();
        lines.into_iter().find(|line| line.starts_with("Duelo: "))
    };
    assert_eq!(
        said(&world),
        Some(format!("Duelo: Está de duelo por {name}."))
    );
    campaign(&mut world).day += DAYS_PER_YEAR;
    assert_eq!(
        said(&world),
        Some(format!("Duelo: Lleva un año de duelo por {name}."))
    );
    campaign(&mut world).day += DAYS_PER_YEAR;
    let line = format!("Duelo: Lleva 2 años de duelo por {name}.");
    assert_eq!(said(&world), Some(line));
    let friend = neighbours(&world, 0, 9)[8];
    let event = tell(&mut world, EventKind::Bond, 0, &[person, friend]);
    campaign(&mut world).psyche_tone(event, 1);
    campaign(&mut world).events[event].text = "Dos se hicieron amigos.".into();
    day_ends(&mut world);
    let line = format!("Duelo: Va saliendo del duelo por {name}, desde «Dos se hicieron amigos».");
    assert_eq!(said(&world), Some(line));
    dies(&mut world, person, DeathCause::OldAge, None);
    let line = format!("Duelo: Iba saliendo del duelo por {name}, desde «Dos se hicieron amigos».");
    assert_eq!(said(&world), Some(line));
    // Whoever holds up has no line of it.
    campaign(&mut world).psyche.minds[person].griefs[0].course = Course::HoldsUp;
    assert_eq!(said(&world), None);
}

/// However many they lose, only so many are kept, and never at the cost of one they are still in.
#[test]
fn the_griefs_kept_are_bounded() {
    let mut world = island(1_100);
    let (person, other, _) = long_mourning(&mut world);
    let people = neighbours(&world, 0, 20);
    let others: Vec<usize> = people.into_iter().skip(8).collect();
    for &friend in &others {
        campaign(&mut world).lives[person]
            .opinions
            .push((friend, 80));
        born(&mut world, person, Disposition::Resilience, 255);
        dies(&mut world, friend, DeathCause::OldAge, None);
        day_ends(&mut world);
    }
    let kept = griefs(&world, person);
    assert!(kept.len() <= 6, "{}", kept.len());
    assert!(kept.iter().any(|grief| grief.dead == other));
}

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

/// Days of an island with everything on give the same twice, and no coin is made nor lost.
#[test]
fn mourning_rolls_no_dice_and_moves_no_coin() {
    let run = || {
        let mut world = World::new_seeded_campaign(11, 1_100, Difficulty::Historical, ON);
        for _ in 0..3 * DAYS_PER_YEAR {
            world.advance_day();
        }
        let campaign = world.campaign().unwrap();
        (campaign.psyche.minds.clone(), campaign.mourning_totals())
    };
    let (one, other) = (run(), run());
    assert_eq!(one, other);
    assert!(one.1.courses.iter().all(|&count| count > 0));
}
