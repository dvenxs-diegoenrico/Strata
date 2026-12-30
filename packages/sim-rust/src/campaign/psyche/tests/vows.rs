//! Whoever swears never to forgive: over what, against whom, and when they do not.
use super::breaks::{at, breaks, burden, mourner, wronged};
use super::crises::crisis;
use super::stress::feel;
use super::*;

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
