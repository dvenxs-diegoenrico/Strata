//! Whoever swears never to forgive: over what, against whom, and when they do not.
use super::super::mourning::Course;
use super::breaks::{at, breaks, burden, mourner, wronged};
use super::crises::crisis;
use super::mourning::{born, griefs, pair, rises};
use super::stress::{feel, week};
use super::*;

fn later(world: &mut World, days: u32) {
    campaign(world).day += days;
}

#[test]
fn the_proud_swear_against_who_wronged_them_over_a_heavier_grief() {
    let pride = at(Crisis::Vow, Disposition::Pride);
    let felt = rules().crises.felt_from;
    for (pride, anger, alive, expected) in [
        (pride, felt + 20, true, Crisis::Vow),
        (pride - 1, felt + 20, true, Crisis::Collapse),
        // It no longer angers them.
        (pride, 0, true, Crisis::Collapse),
        (pride, felt + 20, false, Crisis::Collapse),
    ] {
        let mut world = island(1_100);
        let (person, foe, loss) = mourner(&mut world);
        let wrong = wronged(&mut world, person, foe);
        make(&mut world, person, Disposition::Pride, pride);
        feel(&mut world, person, Feeling::Anger, anger);
        // From the best opinion, too.
        campaign(&mut world).lives[person].opinions = vec![(foe, 100)];
        if !alive {
            world.people[foe].died = Some(0);
        }
        let (kind, cause, with) = breaks(&mut world, person);
        assert_eq!(kind, expected, "{pride} {anger} {alive}");
        let vow = kind == Crisis::Vow;
        assert_eq!(cause, if vow { wrong } else { loss });
        assert_eq!(with, if vow { vec![foe] } else { vec![] });
        let grudge = &mind(&world, person).memories[1];
        assert_eq!(grudge.formative, vow);
        if vow {
            let [name, other] = [person, foe].map(|id| world.people[id].name(id));
            let told = &crisis(&world, person).unwrap().1.text;
            assert_eq!(told, &format!("{name} juró no perdonar a {other}."));
            let campaign = world.campaign().unwrap();
            assert_eq!(campaign.opinion(person, foe), Some(-100));
            assert_eq!(campaign.opinion_reason(person, foe), Some(wrong));
        }
    }
}

/// While a loss is fresh there is no place for less: neither for a grudge nor for an ambition. And
/// a trifle that is all but forgotten is nothing to swear over, however old the loss.
#[test]
fn nothing_small_outranks_a_fresh_loss() {
    let keep = rules().memory.keep_from;
    for (weight, fresh, expected) in [
        (keep, 0, true),
        (keep - 1, 0, false),
        (120, 110, true),
        (120, 130, false),
    ] {
        for crisis in [Crisis::Vow, Crisis::GivingUp] {
            let mut world = island(1_100);
            let (person, foe, _) = mourner(&mut world);
            if crisis == Crisis::Vow {
                wronged(&mut world, person, foe);
                make(&mut world, person, Disposition::Pride, 255);
                feel(&mut world, person, Feeling::Anger, 200);
            } else {
                let shame = (Feeling::Shame, 60, Blame::Myself, Role::Subject);
                burden(&mut world, person, EventKind::Career, &[person], shame);
                make(&mut world, person, Disposition::Ambition, 200);
            }
            campaign(&mut world).psyche.minds[person].memories[1].weight = weight;
            if fresh > 0 {
                let grief = (Feeling::Grief, fresh, Blame::Nobody, Role::Partner);
                burden(&mut world, person, EventKind::Death, &[], grief);
            }
            let (kind, ..) = breaks(&mut world, person);
            assert_eq!(kind == crisis, expected, "{crisis:?} {weight} {fresh}");
        }
    }
}

/// The guards' sentence does not say who was robbed: the vow comes from the suspicion, which does.
/// With nothing that names them, nobody swears, for whoever reads it could not tell why.
#[test]
fn a_vow_comes_from_what_names_who_it_is_against() {
    // The sentence may name one of the two, and the suspicion both.
    for (named, fined) in [(true, false), (true, true), (false, false)] {
        let mut world = island(1_100);
        let (person, robbed, _) = mourner(&mut world);
        make(&mut world, person, Disposition::Pride, 255);
        feel(&mut world, person, Feeling::Anger, 255);
        let mut say = |kind, actors: &[usize], cause, text: String| {
            campaign(&mut world).event_add(kind, Some(0), actors, cause, text)
        };
        let theft = say(EventKind::Crime, &[person, robbed], None, "Un robo.".into());
        let fine = say(
            EventKind::Justice,
            &[person, robbed],
            Some(theft),
            "La guardia le impuso una multa.".into(),
        );
        let robbed_name = super::view::name(&world, robbed);
        if fined {
            campaign(&mut world).events[fine].text = format!("Una multa a {robbed_name}.");
        }
        // Somebody whose number only begins like theirs is somebody else.
        let who = if named {
            robbed_name.clone()
        } else {
            format!("{robbed_name}0")
        };
        let suspect = super::view::name(&world, person);
        let suspicion = campaign(&mut world).event_add(
            EventKind::Rumor,
            Some(0),
            &[robbed, person],
            Some(theft),
            format!("{who} sospecha de {suspect} por el hurto."),
        );
        let how = (Feeling::Anger, 60, Blame::Person(robbed), Role::Subject);
        burden(&mut world, person, EventKind::Justice, &[], how);
        let memory = &mut campaign(&mut world).psyche.minds[person].memories[1];
        (memory.event, memory.latest.event) = (fine, fine);
        let (kind, cause, with) = breaks(&mut world, person);
        assert_eq!(kind == Crisis::Vow, named, "{kind:?}");
        if named {
            assert_eq!((cause, with), (suspicion, vec![robbed]));
            let campaign = world.campaign().unwrap();
            assert_eq!(campaign.opinion_reason(person, robbed), Some(suspicion));
        }
    }
}

/// Of who robbed them they only know that they were robbed.
#[test]
fn nobody_swears_against_a_thief_they_did_not_see() {
    let mut world = island(1_100);
    let (person, thief, loss) = mourner(&mut world);
    make(&mut world, person, Disposition::Pride, 255);
    feel(&mut world, person, Feeling::Anger, 255);
    let theft = (Feeling::Anger, 90, Blame::Person(thief), Role::Subject);
    burden(
        &mut world,
        person,
        EventKind::Crime,
        &[thief, person],
        theft,
    );
    let theft = (Feeling::Anger, 90, Blame::Ruler, Role::Subject);
    burden(
        &mut world,
        person,
        EventKind::Crime,
        &[thief, person],
        theft,
    );
    let (kind, cause, with) = breaks(&mut world, person);
    assert_eq!((kind, cause, with), (Crisis::Collapse, loss, vec![]));
}

/// Two years later the same wrong still angers them, and what was sworn is sworn.
#[test]
fn nobody_swears_twice_against_the_same_one() {
    let mut world = island(1_100);
    let (person, foe, _) = mourner(&mut world);
    wronged(&mut world, person, foe);
    make(&mut world, person, Disposition::Pride, 255);
    let mut kinds = Vec::new();
    for _ in 0..3 {
        feel(&mut world, person, Feeling::Anger, 255);
        kinds.push(breaks(&mut world, person).0);
        campaign(&mut world).day += 2 * DAYS_PER_YEAR;
    }
    assert_eq!(kinds, [Crisis::Vow, Crisis::Collapse, Crisis::Collapse]);
}

/// A war took the first; whoever could not go on without them was not killed by it.
#[test]
fn the_culprit_of_a_death_is_not_that_of_the_next() {
    for second in [false, true] {
        let mut world = island(1_100);
        let people = neighbours(&world, 0, 9);
        let (friend, rebel) = (people[6], people[8]);
        let (person, other) = pair(&mut world);
        born(&mut world, person, Disposition::Resilience, 60);
        born(&mut world, person, Disposition::Belonging, 200);
        make(&mut world, person, Disposition::Belonging, 200);
        make(&mut world, person, Disposition::Discipline, 100);
        make(&mut world, person, Disposition::Pride, 200);
        let mut behind = rises(&mut world, rebel);
        if second {
            behind = dies(&mut world, friend, DeathCause::War, Some(behind));
        }
        dies(&mut world, other, DeathCause::Suicide, Some(behind));
        day_ends(&mut world);
        campaign(&mut world).psyche.minds[person].griefs[0].course = Course::Long;
        later(&mut world, DAYS_PER_YEAR);
        week(&mut world, person);
        assert_eq!(griefs(&world, person)[0].extreme.is_none(), second);
        assert_eq!(mind(&world, person).has_sworn(rebel), !second);
    }
}

/// Two deaths can share a memory, and each finds its own culprit: neither vow erases the other,
/// whichever comes first. And another death does not renew what they have sworn over.
#[test]
fn a_second_vow_has_a_memory_of_its_own() {
    for later_first in [false, true] {
        let mut world = island(1_100);
        let people = neighbours(&world, 0, 9);
        let (friend, third) = (people[6], people[5]);
        let rebels = [people[7], people[8]];
        let (person, first) = pair(&mut world);
        // Two they were fond of and did not live with: a partner's death stands apart.
        campaign(&mut world).lives[person].opinions =
            [first, friend, third].map(|of| (of, 100)).into();
        (world.people[person].partner, world.people[first].partner) = (None, None);
        make(&mut world, person, Disposition::Trust, 40);
        make(&mut world, person, Disposition::Belonging, 200);
        make(&mut world, person, Disposition::Discipline, 100);
        make(&mut world, person, Disposition::Pride, 200);
        let mut falls = |who: usize, by: usize| {
            let war = rises(&mut world, by);
            let death = dies(&mut world, who, DeathCause::War, Some(war));
            day_ends(&mut world);
            later(&mut world, 1);
            death
        };
        let (death, next) = (falls(first, rebels[0]), falls(friend, rebels[1]));
        let mind_ = &mut campaign(&mut world).psyche.minds[person];
        assert_eq!(mind_.memories.len(), 1);
        let shared = (mind_.memories[0].event, mind_.memories[0].latest.event);
        assert_eq!(shared, (death, next));
        for grief in &mut mind_.griefs {
            grief.course = Course::Long;
        }
        if later_first {
            mind_.griefs.swap(0, 1);
        }
        let mut order = [(death, rebels[0]), (next, rebels[1])];
        if later_first {
            order.reverse();
        }
        later(&mut world, DAYS_PER_YEAR);
        week(&mut world, person);
        assert!(mind(&world, person).has_sworn(order[0].1));
        assert!(!mind(&world, person).has_sworn(order[1].1));
        let war = tell(&mut world, EventKind::War, 0, &[]);
        let last = dies(&mut world, third, DeathCause::War, Some(war));
        day_ends(&mut world);
        let day = campaign(&mut world).day;
        let mind_ = &mut campaign(&mut world).psyche.minds[person];
        mind_.griefs[0].lifted = Some((day, last));
        later(&mut world, 2 * DAYS_PER_YEAR);
        week(&mut world, person);
        let mind_ = mind(&world, person);
        for (death, who) in order {
            let mut sworn = mind_.memories.iter();
            let over = sworn.find(|memory| memory.sworn == Some(who));
            let over = over.expect("both vows");
            assert!(over.formative);
            assert_eq!((over.event, over.latest.event), (death, death));
            assert_eq!(over.latest.blame, Blame::Person(who));
        }
        assert!(mind_.memories.iter().any(|memory| memory.event == last));
    }
}
