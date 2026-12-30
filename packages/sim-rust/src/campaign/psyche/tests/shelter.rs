//! What fending for oneself and being taken in leave in people.
use super::*;

/// A deed of shelter or of need as its layer tells it, judged.
fn lives(world: &mut World, kind: EventKind, tone: i8, actors: &[usize], whom: &[usize]) -> usize {
    let event = tell(world, kind, 0, actors);
    campaign(world).psyche_tone(event, tone);
    campaign(world).psyche_befell(event, whom.to_vec());
    event
}

#[test]
fn whoever_is_taken_in_thanks_who_opened_the_door_and_not_a_brother() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 3);
    let (keeper, one, two) = (people[0], people[1], people[2]);
    let event = lives(
        &mut world,
        EventKind::Refuge,
        1,
        &[keeper, one, two],
        &[one, two],
    );
    for child in [one, two] {
        let judgement = judged(&world, event, child).unwrap();
        assert_eq!(judgement.feeling, Feeling::Gratitude);
        assert_eq!(judgement.blame, Blame::Person(keeper));
        assert!(judgement.amount >= 60);
    }
    assert!(judged(&world, event, keeper).is_none());
}

#[test]
fn the_house_of_a_town_is_owed_to_who_rules_or_to_god() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 3);
    let (ruler, one, two) = (people[0], people[1], people[2]);
    seat(&mut world, 0, ruler);
    let event = lives(&mut world, EventKind::Refuge, 2, &[one, two], &[one, two]);
    for child in [one, two] {
        let judgement = judged(&world, event, child).unwrap();
        assert_eq!(judgement.feeling, Feeling::Gratitude);
        assert!(matches!(judgement.blame, Blame::Ruler | Blame::God));
    }
}

#[test]
fn nobody_wanting_them_is_lonely_and_choosing_it_is_not() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    let (left, proud) = (people[0], people[1]);
    lives(&mut world, EventKind::Refuge, -1, &[left], &[left]);
    lives(&mut world, EventKind::Refuge, 3, &[proud], &[proud]);
    // Nobody rules and nobody leans on God more than on anything: it is nobody's fault.
    make(&mut world, left, Disposition::Resilience, 255);
    day_ends(&mut world);
    assert!(feels(&world, left, Feeling::Loneliness) >= 60);
    assert_eq!(feels(&world, proud, Feeling::Loneliness), 0);
    assert!(feels(&world, proud, Feeling::Hope) > 0);
}

#[test]
fn a_child_alone_is_afraid_and_coming_through_it_is_never_small() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    let (alone, grown) = (people[0], people[1]);
    make(&mut world, alone, Disposition::Resilience, 255);
    lives(&mut world, EventKind::Survival, -1, &[alone], &[alone]);
    lives(&mut world, EventKind::Survival, 1, &[grown], &[grown]);
    day_ends(&mut world);
    assert!(feels(&world, alone, Feeling::Fear) >= 60);
    assert!(feels(&world, grown, Feeling::Joy) >= 110);
}
