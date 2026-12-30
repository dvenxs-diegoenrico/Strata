//! Whom a death is held against: whoever ruled that day and nobody since, the blame of that very
//! death and of no other, and a vow that is sworn once and can be read.
use super::super::extremes::Extreme;
use super::super::mourning::Course;
use super::crises::crisis;
use super::mourning::{born, griefs, pair, rises};
use super::stress::week;
use super::view::{lines, name};
use super::*;

/// Someone who trusts nobody loses whom they live with to that death, and it is a long mourning.
/// A year later their temper leads them to nothing but blame, if there is anybody to blame.
fn bereaved(world: &mut World, kind: EventKind, cause: DeathCause, by: &[usize]) -> [usize; 3] {
    let (person, other) = pair(world);
    born(world, person, Disposition::Resilience, 60);
    born(world, person, Disposition::Belonging, 200);
    make(world, person, Disposition::Trust, 40);
    make(world, person, Disposition::Belonging, 200);
    make(world, person, Disposition::Discipline, 100);
    make(world, person, Disposition::Pride, 200);
    let behind = match by.first() {
        Some(&by) => rises(world, by),
        None => tell(world, kind, 0, by),
    };
    let death = dies(world, other, cause, Some(behind));
    day_ends(world);
    assert_eq!(griefs(world, person)[0].course, Course::Long);
    [person, other, death]
}

fn later(world: &mut World, days: u32) {
    campaign(world).day += days;
}

fn came_to(world: &World, person: usize) -> Vec<Option<(Extreme, usize)>> {
    griefs(world, person).iter().map(|of| of.extreme).collect()
}

fn text(world: &World, event: usize) -> &str {
    &world.campaign().unwrap().events[event].text
}

/// The page's line of whom they mourn.
fn mourns(world: &World, person: usize) -> String {
    let lines = lines(world, person);
    let line = lines.iter().find(|line| line.starts_with("Duelo: Lleva"));
    line.expect("a mourning").clone()
}

#[test]
fn the_ruler_of_that_day_is_blamed_and_never_the_next() {
    for alive in [true, false] {
        let mut world = island(1_100);
        let people = neighbours(&world, 0, 9);
        let (then, now) = (people[6], people[7]);
        seat(&mut world, 0, then);
        let [person, other, death] =
            bereaved(&mut world, EventKind::Hunger, DeathCause::Hunger, &[]);
        if !alive {
            dies(&mut world, then, DeathCause::OldAge, None);
        }
        later(&mut world, 1);
        let anger = |world: &World| lines(world, person)[0].clone();
        assert!(anger(&world).contains("contra quien gobierna"));
        seat(&mut world, 0, now);
        let said = anger(&world);
        assert!(said.contains("contra quien gobernaba entonces"), "{said}");
        campaign(&mut world).lives[person].opinions = vec![(then, 60), (now, 60)];
        later(&mut world, DAYS_PER_YEAR);
        week(&mut world, person);
        let campaign = world.campaign().unwrap();
        assert_eq!(campaign.opinion(person, now), Some(60), "no part in it");
        let Some((extreme, told)) = came_to(&world, person)[0] else {
            assert!(!alive, "whoever ruled is still there");
            continue;
        };
        assert!(alive && extreme == Extreme::Blame);
        assert_eq!(campaign.opinion(person, then), Some(30));
        assert_eq!(campaign.opinion_reason(person, then), Some(told));
        let [person_, ruler, dead] = [person, then, other].map(|id| name(&world, id));
        let line = format!("{person_} no perdona a {ruler} la muerte de {dead}.");
        assert_eq!(text(&world, told), line);
        assert_eq!(campaign.events[told].cause, Some(death));
        let line = format!("no perdona a {ruler} la muerte de {dead}");
        assert!(mourns(&world, person).contains(&line), "{line}");
    }
}

/// The grief of a death that only renewed what they remembered of another, years before.
#[test]
fn a_vow_leaves_the_story_of_an_older_death_as_it_was() {
    let mut world = island(1_100);
    let rebel = neighbours(&world, 0, 9)[8];
    let old = tell(&mut world, EventKind::Death, 0, &[]);
    let [person, ..] = bereaved(&mut world, EventKind::War, DeathCause::War, &[rebel]);
    let mind_ = &mut campaign(&mut world).psyche.minds[person];
    (mind_.memories[0].event, mind_.memories[0].blame) = (old, Blame::God);
    later(&mut world, DAYS_PER_YEAR);
    week(&mut world, person);
    assert_eq!(crisis(&world, person).unwrap().0, Crisis::Vow);
    let kept = &mind(&world, person).memories[0];
    assert_eq!((kept.event, kept.blame), (old, Blame::God));
    assert_eq!(kept.latest.blame, Blame::Person(rebel));
    assert!(mind(&world, person).has_sworn(rebel));
}

/// And what they made of a later death says nothing of the first: whom they blamed for it is kept
/// with the grief.
#[test]
fn a_later_death_does_not_find_a_culprit_for_the_first() {
    let mut world = island(1_100);
    let [person, ..] = bereaved(&mut world, EventKind::Illness, DeathCause::OldAge, &[]);
    make(&mut world, person, Disposition::Devotion, 200);
    let next = tell(&mut world, EventKind::Death, 0, &[]);
    let memory = &mut campaign(&mut world).psyche.minds[person].memories[0];
    memory.feeling = Feeling::Anger;
    (memory.latest.event, memory.latest.blame) = (next, Blame::God);
    later(&mut world, DAYS_PER_YEAR);
    week(&mut world, person);
    assert_eq!(came_to(&world, person), [None]);
}

/// The page says whom they are angry with as soon as they have sworn, and the vow says for whom;
/// from it one gets to the death, and from there to what names whoever was behind it.
#[test]
fn a_vow_over_a_death_can_be_read() {
    let mut world = island(1_100);
    let rebel = neighbours(&world, 0, 9)[8];
    let [person, other, death] = bereaved(&mut world, EventKind::War, DeathCause::War, &[rebel]);
    later(&mut world, DAYS_PER_YEAR);
    week(&mut world, person);
    let (kind, told) = crisis(&world, person).unwrap();
    assert_eq!((kind, told.cause), (Crisis::Vow, Some(death)));
    let [one, foe, dead] = [person, rebel, other].map(|id| name(&world, id));
    let line = format!("{one} juró no perdonar a {foe} la muerte de {dead}.");
    assert_eq!(told.text, line);
    let page = lines(&world, person);
    assert!(page[0].contains(&format!("contra {foe}")), "{}", page[0]);
    let line = format!("no perdona a {foe} la muerte de {dead}");
    assert!(mourns(&world, person).contains(&line));
    let campaign = world.campaign().unwrap();
    // Why they think the worst of them: the vow, which names them both.
    assert_eq!(campaign.opinion_reason(person, rebel), Some(told.id));
    let next = |event: &&Event| event.cause.map(|cause| &campaign.events[cause]);
    let mut chain = std::iter::successors(Some(told), next).skip(1);
    assert!(chain.any(|event| {
        event.actors.contains(&rebel) && campaign.known(person, event.id).is_some()
    }));
}

/// Without a memory of that death there is nothing to swear on: it comes back, and only one vow is
/// ever sworn against the same one. Where there is no room for it, there is none.
#[test]
fn a_vow_has_a_memory_to_be_sworn_on_and_is_sworn_once() {
    for full in [false, true] {
        let mut world = island(1_100);
        let rebel = neighbours(&world, 0, 9)[8];
        let [person, _, death] = bereaved(&mut world, EventKind::War, DeathCause::War, &[rebel]);
        let mind_ = &mut campaign(&mut world).psyche.minds[person];
        let mut other = mind_.memories.pop().unwrap();
        if full {
            (other.kind, other.formative, other.young) = (EventKind::Fire, true, true);
            (other.event, other.latest.event) = (0, 0);
            mind_.memories = vec![other; rules().memory.most].into();
        }
        later(&mut world, DAYS_PER_YEAR);
        week(&mut world, person);
        let vows = |world: &World| {
            let campaign = world.campaign().unwrap();
            let events = campaign.events.iter();
            let told = events.filter(|event| campaign.crisis_told(event.id) == Some(Crisis::Vow));
            told.count()
        };
        assert_eq!(vows(&world), usize::from(!full));
        assert_eq!(mind(&world, person).has_sworn(rebel), !full);
        if full {
            assert_eq!(came_to(&world, person), [None]);
            continue;
        }
        let kept = &mind(&world, person).memories[0];
        assert_eq!((kept.event, kept.kind), (death, EventKind::Death));
        assert!(kept.formative);
        let thinks = world.campaign().unwrap().opinion(person, rebel);
        assert_eq!(thinks, Some(-100));
        // Another of theirs falls in the same war, when that mourning is over.
        campaign(&mut world).psyche.minds[person].griefs[0].lifted = Some((0, death));
        let friend = neighbours(&world, 0, 9)[6];
        campaign(&mut world).lives[person].opinions = vec![(friend, 100), (rebel, -100)];
        let war = rises(&mut world, rebel);
        dies(&mut world, friend, DeathCause::War, Some(war));
        day_ends(&mut world);
        campaign(&mut world).psyche.minds[person].griefs[1].course = Course::Long;
        later(&mut world, 3 * DAYS_PER_YEAR);
        week(&mut world, person);
        assert_eq!(vows(&world), 1);
    }
}

/// Each long mourning can find its own culprit, though it is not the first.
#[test]
fn a_later_mourning_finds_its_culprit_too() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 9);
    let (friend, rebel) = (people[6], people[8]);
    let [person, ..] = bereaved(&mut world, EventKind::Illness, DeathCause::OldAge, &[]);
    campaign(&mut world).lives[person]
        .opinions
        .push((friend, 100));
    let war = rises(&mut world, rebel);
    dies(&mut world, friend, DeathCause::War, Some(war));
    day_ends(&mut world);
    campaign(&mut world).psyche.minds[person].griefs[1].course = Course::Long;
    later(&mut world, DAYS_PER_YEAR);
    week(&mut world, person);
    let found = came_to(&world, person);
    assert_eq!(found[0], None);
    assert_eq!(found[1].map(|(kind, _)| kind), Some(Extreme::Blame));
    assert!(mind(&world, person).has_sworn(rebel));
}

/// A vow is a crisis: it waits for the quiet after the last one, and comes when it is over.
#[test]
fn the_quiet_after_a_crisis_holds_and_the_vow_is_not_lost() {
    let mut world = island(1_100);
    let rebel = neighbours(&world, 0, 9)[8];
    let [person, ..] = bereaved(&mut world, EventKind::War, DeathCause::War, &[rebel]);
    // Whoever has nobody to blame would bury themselves in work.
    make(&mut world, person, Disposition::Discipline, 200);
    later(&mut world, DAYS_PER_YEAR);
    let told = tell(&mut world, EventKind::Feeling, 0, &[person]);
    campaign(&mut world).psyche.minds[person].crisis = Some((Crisis::Collapse, told));
    let quiet = rules().crises.quiet_days;
    later(&mut world, quiet - 1);
    week(&mut world, person);
    assert_eq!(came_to(&world, person), [None]);
    later(&mut world, 1);
    week(&mut world, person);
    assert_eq!(crisis(&world, person).unwrap().0, Crisis::Vow);
}

/// Whoever blames God alone looks for somebody to blame, and the page of the dead is of the past.
#[test]
fn the_page_says_what_they_have_come_to_and_of_the_dead_what_they_had() {
    let ends = |world: &mut World, person: usize| {
        let before = mourns(world, person);
        dies(world, person, DeathCause::OldAge, None);
        [before, mourns(world, person)]
    };
    let mut world = island(1_100);
    let (person, _) = pair(&mut world);
    make(&mut world, person, Disposition::Pride, 200);
    make(&mut world, person, Disposition::Resilience, 60);
    // Devout, and they do not take it as God's will.
    make(&mut world, person, Disposition::Devotion, 200);
    make(&mut world, person, Disposition::Doubt, 220);
    let next = neighbours(&world, 0, 9)[6];
    campaign(&mut world).lives[person].opinions = vec![(next, 100)];
    let flood = tell(&mut world, EventKind::Flood, 0, &[]);
    dies(&mut world, next, DeathCause::Accident, Some(flood));
    day_ends(&mut world);
    assert_eq!(mind(&world, person).memories[0].blame, Blame::God);
    campaign(&mut world).psyche.minds[person].griefs[0].course = Course::Long;
    later(&mut world, DAYS_PER_YEAR);
    week(&mut world, person);
    assert_eq!(crisis(&world, person).unwrap().0, Crisis::LossOfFaith);
    let dead = name(&world, next);
    let [now, then] = ends(&mut world, person);
    let line = format!("vive buscando a quién culpar por la muerte de {dead}");
    assert!(now.contains(&line), "{now}");
    let line = format!("vivía buscando a quién culpar por la muerte de {dead}");
    assert!(then.contains(&line), "{then}");
    for (side, level, now, then) in [
        (
            Disposition::Discipline,
            200,
            "no para de trabajar",
            "no paraba de trabajar",
        ),
        (
            Disposition::Belonging,
            60,
            "no quiere ver a nadie",
            "no quería ver a nadie",
        ),
    ] {
        let mut world = island(1_100);
        let [person, ..] = bereaved(&mut world, EventKind::Illness, DeathCause::OldAge, &[]);
        make(&mut world, person, side, level);
        later(&mut world, DAYS_PER_YEAR);
        week(&mut world, person);
        let [before, after] = ends(&mut world, person);
        assert!(before.contains(now) && after.contains(then), "{after}");
    }
}

/// Whoever came to rule that same day, after it, is the next one too; and whoever ruled is who
/// rules, if they come back.
#[test]
fn a_ruler_of_the_same_day_is_not_the_one_of_that_death() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 9);
    let (then, now) = (people[6], people[7]);
    seat(&mut world, 0, then);
    let (person, other) = pair(&mut world);
    make(&mut world, person, Disposition::Trust, 0);
    let hunger = tell(&mut world, EventKind::Hunger, 0, &[]);
    dies(&mut world, other, DeathCause::Hunger, Some(hunger));
    with(&mut world, |campaign, world| {
        campaign.install(world, 0, now, 500, "", None);
    });
    day_ends(&mut world);
    // A memory lasts longer than what is kept of a mourning.
    for kept in [true, false] {
        if !kept {
            campaign(&mut world).psyche.minds[person].griefs.clear();
        }
        let said = lines(&world, person)[0].clone();
        assert!(said.contains("contra quien gobernaba entonces"), "{said}");
    }
    later(&mut world, 30);
    seat(&mut world, 0, then);
    let said = lines(&world, person)[0].clone();
    assert!(said.contains("contra quien gobierna"), "{said}");
}
