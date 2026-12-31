//! What a long mourning comes to in a few, in whom it does not, and how it ends.
use super::super::extremes::Extreme;
use super::super::mourning::Course;
use super::mourning::{griefs, long_mourning};
use super::stress::{feel, week};
use super::*;

const LATER: u32 = DAYS_PER_YEAR;

/// In a long mourning for a year, with nothing that leads to an extreme.
fn mourning(world: &mut World) -> (usize, usize, usize) {
    let (person, other, death) = long_mourning(world);
    make(world, person, Disposition::Belonging, 200);
    make(world, person, Disposition::Pride, 100);
    make(world, person, Disposition::Discipline, 100);
    campaign(world).day += LATER;
    (person, other, death)
}

fn came_to(world: &World, person: usize) -> Option<(Extreme, usize)> {
    griefs(world, person)[0].extreme
}

fn told(world: &World, event: usize) -> &Event {
    &world.campaign().unwrap().events[event]
}

#[test]
fn each_comes_to_what_their_temper_leads_to_or_to_nothing() {
    use Disposition::{Belonging, Discipline};
    let rule = &rules().mourning;
    for (side, level, expected) in [
        (Belonging, 200, None),
        (Belonging, 121, None),
        (Belonging, 120, Some(Extreme::Shut)),
        (Discipline, 149, None),
        (Discipline, 150, Some(Extreme::Toil)),
    ] {
        let mut world = island(1_100);
        let (person, other, death) = mourning(&mut world);
        make(&mut world, person, side, level);
        week(&mut world, person);
        let found = came_to(&world, person);
        assert_eq!(
            found.map(|(extreme, _)| extreme),
            expected,
            "{side:?} {level}"
        );
        let Some((extreme, event)) = found else {
            continue;
        };
        let event = told(&world, event);
        let text = rule.extremes[extreme as usize].text.clone();
        let text = text.replace("{nombre}", &world.people[person].name(person));
        let text = text.replace("{otro}", &world.people[other].name(other));
        assert_eq!((&event.text, event.cause), (&text, Some(death)));
    }
}

#[test]
fn not_before_a_year_nor_in_a_child_nor_in_another_course() {
    for (age, days, course, expected) in [
        (40, LATER, Course::Long, true),
        (40, LATER - 1, Course::Long, false),
        (17, LATER, Course::Long, false),
        (18, LATER, Course::Long, true),
        (40, LATER, Course::Recovers, false),
        (40, LATER, Course::HoldsUp, false),
    ] {
        let mut world = island(1_100);
        let (person, ..) = long_mourning(&mut world);
        make(&mut world, person, Disposition::Discipline, 200);
        campaign(&mut world).day += days;
        aged(
            &mut world,
            person,
            age - i32::try_from(days / LATER).unwrap(),
        );
        campaign(&mut world).psyche.minds[person].griefs[0].course = course;
        week(&mut world, person);
        assert_eq!(came_to(&world, person).is_some(), expected, "{age} {days}");
    }
}

/// Whoever shuts themselves away grows cold towards those outside, and it is known why; not to
/// hating them, and not towards their own home.
#[test]
fn shut_away_they_see_nobody_and_grow_cold() {
    let mut world = island(1_100);
    let (person, ..) = mourning(&mut world);
    let people = neighbours(&world, 0, 9);
    let home = campaign(&mut world).lives[person].household;
    let mate = people[5];
    campaign(&mut world).lives[mate].household = home;
    let list = vec![
        (people[6], 60),
        (people[7], 10),
        (people[8], -20),
        (mate, 60),
    ];
    campaign(&mut world).lives[person].opinions = list;
    // The same week of whoever does not.
    make(&mut world, person, Disposition::Belonging, 200);
    let before = week(&mut world, person);
    make(&mut world, person, Disposition::Belonging, 60);
    let after = week(&mut world, person);
    let (_, event) = came_to(&world, person).unwrap();
    let campaign = world.campaign().unwrap();
    let thinks = |of: usize| campaign.opinion(person, of).unwrap_or(0);
    assert_eq!([6, 7, 8, 5].map(|i| thinks(people[i])), [30, 0, -20, 60]);
    assert_eq!(campaign.opinion_reason(person, people[6]), Some(event));
    assert_eq!(campaign.opinion_reason(person, people[8]), None);
    let of = |tilt: &[i32], what: Activity| tilt[what as usize];
    assert!(of(&after, Activity::Socialize) < of(&before, Activity::Socialize) - 50);
    assert!(of(&after, Activity::Rest) > of(&before, Activity::Rest));
}

/// Whoever cannot stop works, and what they carry hardly eases.
#[test]
fn they_bury_themselves_in_work_and_wear_out() {
    // How they are after two years of work, with some of another feeling all along.
    let after = |discipline: u8, fear: u8| {
        let mut world = island(1_100);
        let (person, ..) = mourning(&mut world);
        make(&mut world, person, Disposition::Discipline, discipline);
        let friend = neighbours(&world, 0, 9)[8];
        campaign(&mut world).lives[person].opinions = vec![(friend, 60)];
        super::stress::carry(&mut world, person, 300);
        for _ in 0..96 {
            campaign(&mut world).lives[person].activity = Activity::Work;
            let mind = &mut campaign(&mut world).psyche.minds[person];
            mind.feelings[Feeling::Grief as usize] = rules().mourning.settles_at;
            mind.feelings[Feeling::Fear as usize] = fear;
            week(&mut world, person);
        }
        let mind = mind(&world, person);
        (mind.stress, mind.crisis.is_some())
    };
    // The grief alone: it eases in anyone else, and stays with them.
    let ((other, _), (theirs, broken)) = (after(149, 0), after(150, 0));
    assert!(other < 50 && theirs >= 250 && !broken, "{other} {theirs}");
    // One more sorrow, and only they break.
    let (other, theirs) = (after(149, 170), after(150, 170));
    assert!(!other.1 && theirs.1, "{other:?} {theirs:?}");
}

/// A death in war, with somebody behind it.
fn killed(world: &mut World, by: usize) -> (usize, usize) {
    let (person, other) = super::mourning::pair(world);
    super::mourning::born(world, person, Disposition::Resilience, 60);
    super::mourning::born(world, person, Disposition::Belonging, 200);
    let war = super::mourning::rises(world, by);
    let death = dies(world, other, DeathCause::War, Some(war));
    day_ends(world);
    campaign(world).day += LATER;
    make(world, person, Disposition::Belonging, 200);
    make(world, person, Disposition::Discipline, 100);
    (person, death)
}

#[test]
fn the_proud_live_for_their_blame_of_whoever_was_behind_it() {
    let proud = rules().crises.kinds[Crisis::Vow as usize].from[0].1;
    for (pride, alive, consumed) in [
        (proud, true, true),
        (100, true, false),
        (proud, false, false),
    ] {
        let mut world = island(1_100);
        let rebel = neighbours(&world, 0, 9)[8];
        let (person, death) = killed(&mut world, rebel);
        make(&mut world, person, Disposition::Pride, pride);
        if !alive {
            dies(&mut world, rebel, DeathCause::OldAge, None);
            campaign(&mut world).psyche.seen = campaign(&mut world).events.len();
        }
        week(&mut world, person);
        let found = came_to(&world, person);
        assert_eq!(found.is_some(), consumed, "{pride} {alive}");
        let Some((extreme, event)) = found else {
            continue;
        };
        assert_eq!(extreme, Extreme::Blame);
        assert_eq!(told(&world, event).cause, Some(death));
        assert_eq!(told(&world, event).actors, [person, rebel]);
        assert!(mind(&world, person).has_sworn(rebel));
        // Their anger does not leave them while it lasts.
        for _ in 0..48 {
            week(&mut world, person);
        }
        assert!(feels(&world, person, Feeling::Anger) >= rules().mourning.anger);
    }
}

/// An old age is nobody's fault, and what they cannot know is not known.
#[test]
fn nobody_is_blamed_who_had_no_part() {
    let mut world = island(1_100);
    let (person, ..) = mourning(&mut world);
    make(&mut world, person, Disposition::Pride, 255);
    week(&mut world, person);
    assert_eq!(came_to(&world, person), None);
    // A theft behind it all is no hand in a death.
    let mut world = island(1_100);
    let thief = neighbours(&world, 0, 9)[8];
    let (person, other) = super::mourning::pair(&mut world);
    super::mourning::born(&mut world, person, Disposition::Resilience, 60);
    super::mourning::born(&mut world, person, Disposition::Belonging, 200);
    let theft = tell(&mut world, EventKind::Crime, 0, &[thief, other]);
    dies(&mut world, other, DeathCause::Hunger, Some(theft));
    day_ends(&mut world);
    campaign(&mut world).day += LATER;
    make(&mut world, person, Disposition::Pride, 255);
    make(&mut world, person, Disposition::Belonging, 200);
    week(&mut world, person);
    assert_eq!(came_to(&world, person), None);
}

#[test]
fn whoever_blames_god_loses_the_faith_they_had() {
    for (devotion, lost) in [(130, true), (60, false)] {
        let mut world = island(1_100);
        let (person, _, _) = mourning(&mut world);
        make(&mut world, person, Disposition::Pride, 200);
        make(&mut world, person, Disposition::Devotion, devotion);
        let mind = &mut campaign(&mut world).psyche.minds[person];
        mind.memories[0].feeling = Feeling::Anger;
        mind.griefs[0].blame = Blame::God;
        mind.feelings[Feeling::Anger as usize] = 200;
        week(&mut world, person);
        let found = came_to(&world, person).map(|(extreme, _)| extreme);
        assert_eq!(found, lost.then_some(Extreme::Blame), "{devotion}");
        assert_eq!(is(&world, person, Disposition::Devotion) < devotion, lost);
    }
}

#[test]
fn it_ends_with_the_mourning_and_is_told() {
    for (side, level, extreme) in [
        (Disposition::Belonging, 60, Extreme::Shut),
        (Disposition::Discipline, 200, Extreme::Toil),
    ] {
        let mut world = island(1_100);
        let (person, other, _) = mourning(&mut world);
        make(&mut world, person, side, level);
        week(&mut world, person);
        assert_eq!(came_to(&world, person).unwrap().0, extreme);
        let friend = neighbours(&world, 0, 9)[8];
        let bond = tell(&mut world, EventKind::Bond, 0, &[person, friend]);
        campaign(&mut world).psyche_tone(bond, 1);
        day_ends(&mut world);
        assert!(mind(&world, person).extreme().is_none());
        let text = rules().mourning.extremes[extreme as usize].end.clone();
        let text = text.replace("{nombre}", &world.people[person].name(person));
        let text = text.replace("{otro}", &world.people[other].name(other));
        let after = &world.campaign().unwrap().events[bond..];
        assert!(after
            .iter()
            .any(|e| e.text == text && e.cause == Some(bond)));
        // It does not come back for the same loss.
        campaign(&mut world).day += LATER;
        week(&mut world, person);
        assert!(mind(&world, person).extreme().is_none());
    }
}

/// Two losses years apart, each half faded when the next comes, reach no further than what was felt.
#[test]
fn spaced_losses_deepen_an_extreme_no_further_than_what_is_felt() {
    for (cause, feeling) in [
        (DeathCause::OldAge, Feeling::Grief),
        (DeathCause::Hunger, Feeling::Anger),
    ] {
        let mut world = island(1_100);
        let people = neighbours(&world, 0, 9);
        seat(&mut world, 0, people[4]);
        let (person, _, death) = long_mourning(&mut world);
        make(&mut world, person, Disposition::Trust, 0);
        make(&mut world, person, Disposition::Resilience, 60);
        let grief = &mut campaign(&mut world).psyche.minds[person].griefs[0];
        (grief.extreme, grief.most) = (Some((Extreme::Toil, death)), 100);
        let mut deepest = 100;
        for friend in [people[3], people[5]] {
            feel(&mut world, person, Feeling::Grief, 60);
            campaign(&mut world).lives[person]
                .opinions
                .insert(0, (friend, 80));
            let behind = (cause == DeathCause::Hunger)
                .then(|| tell(&mut world, EventKind::Hunger, 0, &[friend]));
            dies(&mut world, friend, cause, behind);
            let events = &world.campaign().unwrap().events;
            let event = events.iter().rfind(|event| event.kind == EventKind::Death);
            let amount = judged(&world, event.unwrap().id, person).unwrap().amount;
            day_ends(&mut world);
            let griefs = &mind(&world, person).griefs;
            assert_eq!(griefs.last().unwrap().feeling, feeling);
            deepest = deepest.max(60 + amount);
            assert_eq!(griefs[0].most, deepest, "{feeling:?}");
        }
    }
}
