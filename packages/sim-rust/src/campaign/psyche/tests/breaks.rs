//! The ways to break that look for something in particular among what someone carries: a vow, a
//! reconciliation, giving up an ambition. Whoever has nothing of the kind goes the way of the rest.
use super::crises::crisis;
use super::stress::{carry, feel, week};
use super::*;

/// A single burden, of an event of its own.
pub(super) fn burden(
    world: &mut World,
    person: usize,
    kind: EventKind,
    actors: &[usize],
    (feeling, weight, blame, role): (Feeling, u8, Blame, Role),
) -> usize {
    let event = tell(world, kind, 0, actors);
    let day = world.campaign().unwrap().day;
    let mind = &mut campaign(world).psyche.minds[person];
    let mut memory = super::memory::memory(event, weight, false);
    (memory.feeling, memory.blame, memory.role) = (feeling, blame, role);
    (memory.kind, memory.day, memory.latest.day) = (kind, day, day);
    memory.latest.blame = blame;
    mind.memories.push(memory);
    mind.tally();
    event
}

/// Someone of forty who buries themselves in work and has lost one of their own, and a neighbour.
pub(super) fn mourner(world: &mut World) -> (usize, usize, usize) {
    let people = neighbours(world, 0, 2);
    let (person, other) = (people[0], people[1]);
    aged(world, person, 40);
    make(world, person, Disposition::Discipline, 200);
    let grief = (Feeling::Grief, 200, Blame::Nobody, Role::Household);
    let loss = burden(world, person, EventKind::Death, &[], grief);
    // Long enough ago to leave place for something else.
    campaign(world).day += DAYS_PER_YEAR;
    (person, other, loss)
}

/// Breaks them this week: into what, over what and with whom.
pub(super) fn breaks(world: &mut World, person: usize) -> (Crisis, usize, Vec<usize>) {
    carry(world, person, 1_000);
    week(world, person);
    let (kind, event) = crisis(world, person).expect("a crisis");
    let said = world.campaign().unwrap().crisis_told(world, event.id);
    assert_eq!(said, Some(kind), "{}", event.text);
    (kind, event.cause.unwrap(), event.actors[1..].to_vec())
}

/// The least the data asks for, and one less.
fn at(crisis: Crisis, side: Disposition) -> u8 {
    let mut from = rules().crises.kinds[crisis as usize].from.iter();
    from.find(|(of, _)| *of == side).unwrap().1
}

/// The levels of which one is enough.
fn any(crisis: Crisis, side: Disposition) -> [u8; 2] {
    let mut any = rules().crises.kinds[crisis as usize].any.iter();
    any.find(|(of, _)| *of == side).unwrap().1
}

const WRONG: (EventKind, Feeling, u8) = (EventKind::Justice, Feeling::Anger, 60);

fn wronged(world: &mut World, person: usize, other: usize) -> usize {
    let (kind, feeling, weight) = WRONG;
    let how = (feeling, weight, Blame::Person(other), Role::Other);
    let wrong = burden(world, person, kind, &[other, person], how);
    let text = format!(
        "La guardia sorprendió a {}.",
        super::view::name(world, other)
    );
    campaign(world).events[wrong].text = text;
    wrong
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

/// Someone at odds with a relative of theirs, or with whoever else.
fn estranged(side: Disposition, level: u8, family: bool) -> (World, usize, usize, usize) {
    let mut world = island(1_100);
    let (person, other, loss) = mourner(&mut world);
    make(&mut world, person, Disposition::Pride, 128);
    make(&mut world, person, side, level);
    if family {
        world.people[person].parents = Some([other, other]);
    }
    campaign(&mut world).lives[person].opinions = vec![(other, -60)];
    (world, person, other, loss)
}

#[test]
fn the_kind_and_the_humble_make_their_peace_with_their_own() {
    use Disposition::{Empathy, Pride};
    let (kind, humble) = (
        any(Crisis::Reconciliation, Empathy)[0],
        any(Crisis::Reconciliation, Pride)[1],
    );
    for (side, level, family, expected) in [
        (Empathy, kind, true, Crisis::Reconciliation),
        (Empathy, kind - 1, true, Crisis::Collapse),
        (Pride, humble, true, Crisis::Reconciliation),
        (Pride, humble + 1, true, Crisis::Collapse),
        (Empathy, kind, false, Crisis::Collapse),
    ] {
        let (mut world, person, other, loss) = estranged(side, level, family);
        let wrong = wronged(&mut world, person, other);
        let (kind, cause, with) = breaks(&mut world, person);
        assert_eq!(kind, expected, "{side:?} {level} {family}");
        let campaign = world.campaign().unwrap();
        if kind != Crisis::Reconciliation {
            assert_eq!((cause, with), (loss, vec![]));
            assert_eq!(campaign.opinion(person, other), Some(-60));
            continue;
        }
        assert_eq!((cause, with), (wrong, vec![other]));
        let [name, relative] = [person, other].map(|id| world.people[id].name(id));
        let told = crisis(&world, person).unwrap().1;
        assert_eq!(told.text, format!("{name} hizo las paces con {relative}."));
        // What they think of them now, and why; and what it was hurts no more.
        let peace = rules().crises.peace;
        assert_eq!(campaign.opinion(person, other), Some(peace));
        assert_eq!(campaign.opinion_reason(person, other), Some(told.id));
        let settled = mind(&world, person).memories.iter().map(|m| m.settled);
        assert_eq!(settled.collect::<Vec<_>>(), [false, true]);
    }
}

/// An old friend is one of their own; the dead, whoever they think well of and whoever they swore
/// against are not to be reconciled with, nor whom they dislike for nothing they know of.
#[test]
fn peace_is_made_with_who_is_there_to_make_it() {
    let level = any(Crisis::Reconciliation, Disposition::Empathy)[0];
    let new = |family| estranged(Disposition::Empathy, level, family);
    let (mut world, person, ..) = new(true);
    assert_eq!(breaks(&mut world, person).0, Crisis::Collapse);

    let (mut world, person, other, _) = new(false);
    let friends = tell(&mut world, EventKind::Bond, 0, &[person, other]);
    super::view::remembers(
        &mut world,
        person,
        friends,
        Feeling::Joy,
        Blame::Person(other),
    );
    let wrong = wronged(&mut world, person, other);
    let expected = (Crisis::Reconciliation, wrong, vec![other]);
    assert_eq!(breaks(&mut world, person), expected);

    let (mut world, person, other, _) = new(true);
    wronged(&mut world, person, other);
    world.people[other].died = Some(0);
    assert_eq!(breaks(&mut world, person).0, Crisis::Collapse);

    let (mut world, person, other, _) = new(true);
    wronged(&mut world, person, other);
    campaign(&mut world).lives[person].opinions = vec![(other, 0)];
    assert_eq!(breaks(&mut world, person).0, Crisis::Collapse);

    let (mut world, person, other, _) = new(true);
    wronged(&mut world, person, other);
    campaign(&mut world).psyche.minds[person].memories[1].sworn = true;
    assert_eq!(breaks(&mut world, person).0, Crisis::Collapse);
}

#[test]
fn the_ambitious_give_up_what_they_failed_at() {
    use EventKind::{Career, Default, Justice, Politics, Rumor};
    use Feeling::{Anger, Shame};
    let least = at(Crisis::GivingUp, Disposition::Ambition);
    let years = rules().crises.kinds[Crisis::GivingUp as usize].from_age as i32;
    for (ambition, age, kind, feeling, role, expected) in [
        (least, years, Career, Shame, Role::Subject, Crisis::GivingUp),
        (least, years, Career, Anger, Role::Subject, Crisis::GivingUp),
        (
            least,
            years,
            Politics,
            Anger,
            Role::Subject,
            Crisis::GivingUp,
        ),
        (
            least,
            years,
            Justice,
            Shame,
            Role::Subject,
            Crisis::GivingUp,
        ),
        (
            least,
            years,
            Default,
            Shame,
            Role::Subject,
            Crisis::GivingUp,
        ),
        // What is said of them in the street is no failure of theirs.
        (least, years, Rumor, Shame, Role::Subject, Crisis::Collapse),
        (
            least - 1,
            years,
            Career,
            Shame,
            Role::Subject,
            Crisis::Collapse,
        ),
        (
            least,
            years - 1,
            Career,
            Shame,
            Role::Subject,
            Crisis::Collapse,
        ),
        // A disgrace of their home's is not a failure of theirs, nor is a wrong.
        (
            least,
            years,
            Career,
            Shame,
            Role::Household,
            Crisis::Collapse,
        ),
        (least, years, Rumor, Anger, Role::Subject, Crisis::Collapse),
    ] {
        let mut world = island(1_100);
        let (person, _, loss) = mourner(&mut world);
        // The year they have mourned is one more.
        aged(&mut world, person, age - 1);
        make(&mut world, person, Disposition::Ambition, ambition);
        let how = (feeling, 60, Blame::Nobody, role);
        let failure = burden(&mut world, person, kind, &[person], how);
        let (crisis, cause, with) = breaks(&mut world, person);
        assert_eq!(
            crisis, expected,
            "{ambition} {age} {kind:?} {feeling:?} {role:?}"
        );
        assert!(with.is_empty());
        if crisis == Crisis::GivingUp {
            assert_eq!(cause, failure);
            assert!(is(&world, person, Disposition::Ambition) < ambition - 20);
            assert_eq!(mind(&world, person).stress, 0);
            assert!(mind(&world, person).memories[1].settled);
        } else {
            assert_eq!(cause, loss);
        }
    }
}

/// One more thing that hurts, and lightly.
fn ill_again(world: &mut World, person: usize) {
    let light = (Feeling::Fear, 60, Blame::Nobody, Role::Subject);
    burden(world, person, EventKind::Illness, &[person], light);
}

/// Whoever could break the same way twice breaks another, when there is another; and whoever comes
/// out stronger leaves behind what brought them to it.
#[test]
fn nobody_breaks_the_same_way_twice_in_a_row() {
    let mut world = island(1_100);
    let (person, ..) = mourner(&mut world);
    make(&mut world, person, Disposition::Resilience, 200);
    let mut kinds = Vec::new();
    for turn in 0..4 {
        ill_again(&mut world, person);
        kinds.push(breaks(&mut world, person).0);
        if turn == 0 {
            let settled = mind(&world, person).memories.iter().map(|m| m.settled);
            assert_eq!(settled.collect::<Vec<_>>(), [true, false]);
        }
        campaign(&mut world).day += 2 * DAYS_PER_YEAR;
    }
    use Crisis::{Collapse, SecondWind};
    assert_eq!(kinds, [SecondWind, Collapse, SecondWind, Collapse]);
}

/// The devout turn to God though they bury themselves in work; and only once, unless they lose him.
#[test]
fn the_devout_turn_to_god_once() {
    let devout = rules().crises.devout_from;
    for (level, expected) in [(devout, Crisis::TurnToGod), (devout - 1, Crisis::Collapse)] {
        let mut world = island(1_100);
        let (person, ..) = mourner(&mut world);
        make(&mut world, person, Disposition::Devotion, level);
        assert_eq!(breaks(&mut world, person).0, expected);
        if expected == Crisis::Collapse {
            continue;
        }
        let mut later = Vec::new();
        for blame in [Blame::Nobody, Blame::Nobody, Blame::God, Blame::Nobody] {
            campaign(&mut world).day += 2 * DAYS_PER_YEAR;
            let mind = &mut campaign(&mut world).psyche.minds[person];
            // Each time as devout, as unsure and with a heavier loss than the last.
            mind.character[Disposition::Devotion as usize] = 200;
            mind.character[Disposition::Doubt as usize] = 200;
            let grief = (Feeling::Grief, 201 + later.len() as u8, blame, Role::Kin);
            burden(&mut world, person, EventKind::Death, &[], grief);
            later.push(breaks(&mut world, person).0);
        }
        use Crisis::{Collapse, LossOfFaith, TurnToGod};
        assert_eq!(later, [Collapse, Collapse, LossOfFaith, TurnToGod]);
    }
}

/// Every new way to break is decided by who they are and what they carry, and costs nobody a coin.
#[test]
fn no_way_to_break_rolls_dice_or_moves_coins() {
    use Disposition::{Ambition, Empathy, Pride};
    for side in [Pride, Empathy, Ambition] {
        let mut world = island(1_100);
        let (person, other, _) = mourner(&mut world);
        world.people[person].parents = Some([other, other]);
        wronged(&mut world, person, other);
        let shame = (Feeling::Shame, 60, Blame::Myself, Role::Subject);
        burden(&mut world, person, EventKind::Career, &[person], shame);
        make(&mut world, person, side, 255);
        feel(&mut world, person, Feeling::Anger, 200);
        campaign(&mut world).lives[person].opinions = vec![(other, -40)];
        let before = (
            world.rng.export_states(),
            world.campaign().unwrap().total_coins(),
        );
        for years in 0..5 {
            carry(&mut world, person, 1_000);
            week(&mut world, person);
            campaign(&mut world).day += 2 * DAYS_PER_YEAR;
            assert_eq!(world.rng.export_states(), before.0, "{side:?} {years}");
            assert_eq!(world.campaign().unwrap().total_coins(), before.1);
        }
        let told = &world.campaign().unwrap().events;
        let told = told.iter().filter(|event| event.kind == EventKind::Feeling);
        assert!(told.count() >= 3, "{side:?}");
    }
}
