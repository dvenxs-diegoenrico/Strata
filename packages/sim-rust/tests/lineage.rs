use std::collections::BTreeSet;
use strata_sim::calendar::{DAYS_PER_MONTH, MONTHS_PER_YEAR};

const DAYS_PER_YEAR: u32 = DAYS_PER_MONTH * MONTHS_PER_YEAR;
use strata_sim::campaign::{Difficulty, EventKind, Relation};
use strata_sim::demo_world::World;
use strata_sim::replay;

fn aged(seed: u32, years: u32) -> World {
    let mut world = World::new_campaign(seed, 1_100, Difficulty::Gentle);
    for _ in 0..years * DAYS_PER_YEAR {
        world.advance_day();
    }
    world
}

fn dead(world: &World) -> Vec<usize> {
    world
        .people()
        .filter(|(_, person)| person.died.is_some())
        .map(|(id, _)| id)
        .collect()
}

fn has_living_child(world: &World, id: usize) -> bool {
    world
        .campaign()
        .unwrap()
        .life(id)
        .unwrap()
        .children
        .iter()
        .any(|&child| world.person(child).died.is_none())
}

#[test]
fn candidates_are_living_unique_capped_and_tiered() {
    let world = aged(42, 40);
    let order = [
        Relation::Child,
        Relation::Descendant,
        Relation::Partner,
        Relation::PartnerKin,
        Relation::Sibling,
        Relation::NieceNephew,
        Relation::House,
        Relation::Bond,
        Relation::Stranger,
    ];
    let deceased = dead(&world);
    assert!(deceased.len() > 500, "the test needs plenty of deaths");
    for id in deceased {
        let candidates = world.lineage_candidates(id);
        assert!(
            !candidates.is_empty(),
            "{id} was left with nobody to follow"
        );
        assert!(candidates.len() <= 3);
        let ids: BTreeSet<_> = candidates.iter().map(|c| c.id).collect();
        assert_eq!(ids.len(), candidates.len(), "duplicates for {id}");
        assert!(!ids.contains(&id));
        for candidate in &candidates {
            assert!(world.person(candidate.id).died.is_none());
        }
        // Adults come first; inside each group the kinship tiers keep their order.
        let month = world.month();
        let minor = |id: usize| world.person(id).age(month) < 16;
        let groups = [false, true].map(|minors| {
            candidates
                .iter()
                .filter(|c| minor(c.id) == minors)
                .map(|c| order.iter().position(|&r| r == c.relation).unwrap())
                .collect::<Vec<_>>()
        });
        for ranks in &groups {
            assert!(ranks.windows(2).all(|w| w[0] <= w[1]), "tiers out of order");
        }
        let kinds: Vec<_> = candidates.iter().map(|c| minor(c.id)).collect();
        assert!(
            kinds.windows(2).all(|w| w[0] <= w[1]),
            "a minor before an adult"
        );
        assert_eq!(
            candidates,
            world.lineage_candidates(id),
            "not deterministic"
        );
    }
}

#[test]
fn descendants_come_first() {
    let world = aged(42, 40);
    let parent = dead(&world)
        .into_iter()
        .find(|&id| has_living_child(&world, id))
        .expect("someone died leaving a living child");
    let children = &world.campaign().unwrap().life(parent).unwrap().children;
    let candidates = world.lineage_candidates(parent);
    let child = candidates
        .iter()
        .find(|c| c.relation == Relation::Child)
        .expect("a living child is always offered");
    assert!(children.contains(&child.id));
    // Only adults can rank above the child, and only when the child is a minor.
    let month = world.month();
    for other in candidates.iter().take_while(|c| c.id != child.id) {
        assert!(world.person(other.id).age(month) >= 16);
        assert!(world.person(child.id).age(month) < 16);
    }
}

#[test]
fn risk_marks_the_old_without_living_descendants() {
    let world = aged(42, 40);
    let living: Vec<_> = world
        .people()
        .filter(|(_, person)| person.died.is_none())
        .map(|(id, _)| id)
        .collect();
    let mut flagged = 0;
    for id in living {
        match world.lineage_risk(id) {
            Some(risk) => {
                flagged += 1;
                assert!(risk.age >= 50);
                assert_eq!(risk.age, world.person(id).age(world.month()));
                assert!(!has_living_child(&world, id));
            }
            None => {}
        }
        if has_living_child(&world, id) {
            assert!(world.lineage_risk(id).is_none(), "{id} has an heir");
        }
    }
    assert!(flagged > 0, "no old childless person found in 40 years");
    for id in dead(&world).into_iter().take(50) {
        assert!(world.lineage_risk(id).is_none(), "the dead are not at risk");
    }
}

#[test]
fn follow_validates_and_remembers() {
    let mut world = aged(42, 5);
    assert!(world.follow(usize::MAX).is_err());
    let gone = dead(&world)[0];
    assert!(world.follow(gone).is_err());
    let person = world.villager(0, None).unwrap();
    world.follow(person).unwrap();
    assert_eq!(world.campaign().unwrap().followed(), Some(person));
    let events = world.campaign().unwrap().events().count();
    world.follow(person).unwrap();
    assert_eq!(
        world.campaign().unwrap().events().count(),
        events,
        "following the same person again changes nothing"
    );
}

/// Follows the oldest living person, lets them die, then takes the first candidate.
fn succession() -> (World, usize, usize) {
    let mut world = aged(42, 20);
    let old = world
        .people()
        .filter(|(_, person)| person.died.is_none())
        .min_by_key(|(id, person)| (person.born, *id))
        .map(|(id, _)| id)
        .unwrap();
    world.follow(old).unwrap();
    while world.person(old).died.is_none() {
        assert!(!world.finished());
        world.advance_day();
    }
    let heir = world.lineage_candidates(old)[0].id;
    world.follow(heir).unwrap();
    (world, old, heir)
}

#[test]
fn a_succession_is_an_event_caused_by_the_death() {
    let (world, old, heir) = succession();
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.followed(), Some(heir));
    let event = campaign
        .events()
        .find(|event| event.kind == EventKind::Succession)
        .expect("a succession event");
    assert_eq!(event.actors, vec![heir, old]);
    let cause = campaign.event(event.cause.unwrap()).unwrap();
    assert_eq!(cause.kind, EventKind::Death);
    assert_eq!(cause.actors, vec![old]);
}

#[test]
fn the_followed_life_survives_a_replay() {
    let (mut world, _, heir) = succession();
    for _ in 0..40 {
        world.advance_day();
    }
    let bytes = replay::encode(&world);
    let version = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
    assert!(version >= 24, "a Follow command needs the lineage version");
    let restored = replay::restore(&bytes).unwrap();
    assert_eq!(restored.campaign().unwrap().followed(), Some(heir));
    assert_eq!(restored.tick(), world.tick());
    assert_eq!(
        restored.campaign().unwrap().events().collect::<Vec<_>>(),
        world.campaign().unwrap().events().collect::<Vec<_>>()
    );
    assert_eq!(replay::encode(&restored), bytes);
}

#[test]
fn games_that_never_follow_keep_their_old_version() {
    let world = aged(42, 2);
    let bytes = replay::encode(&world);
    let version = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
    assert!(version < 24, "no Follow, no version bump (got {version})");
}

#[test]
fn queries_do_not_disturb_the_simulation() {
    let mut quiet = World::new_campaign(7, 1_100, Difficulty::Gentle);
    let mut curious = World::new_campaign(7, 1_100, Difficulty::Gentle);
    for day in 0..15 * DAYS_PER_YEAR {
        quiet.advance_day();
        curious.advance_day();
        if day % 28 == 0 {
            for (id, _) in curious.people().take(200).collect::<Vec<_>>() {
                curious.lineage_candidates(id);
                curious.lineage_risk(id);
            }
        }
    }
    assert_eq!(quiet.towns(), curious.towns());
    assert_eq!(
        quiet.campaign().unwrap().events().collect::<Vec<_>>(),
        curious.campaign().unwrap().events().collect::<Vec<_>>()
    );
}

#[test]
fn a_century_of_successions_never_stalls() {
    let mut world = World::new_campaign(42, 1_100, Difficulty::Gentle);
    let mut followed = world.villager(0, None).unwrap();
    world.follow(followed).unwrap();
    let mut successions = 0;
    while !world.finished() {
        world.advance_day();
        if world.person(followed).died.is_some() && !world.finished() {
            let candidates = world.lineage_candidates(followed);
            assert!(
                !candidates.is_empty(),
                "day {}: nobody to continue with",
                world.campaign().unwrap().day()
            );
            followed = candidates[0].id;
            world.follow(followed).unwrap();
            successions += 1;
        }
    }
    assert!(
        successions >= 2,
        "only {successions} successions in a century"
    );
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    assert_eq!(restored.campaign().unwrap().followed(), Some(followed));
}
