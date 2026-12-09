use strata_sim::{
    calendar::DAYS_PER_WEEK,
    campaign::{Difficulty, EventKind},
    demo_world::{Decree, World, TOWN_COUNT},
    replay,
};

mod common;
#[test]
fn a_relocated_home_keeps_its_members_relationships_and_coins() {
    let mut world = World::new_seeded_campaign(
        common::dry_seed(&[0, 2]),
        1_100,
        Difficulty::Gentle,
        Default::default(),
    );
    let (origin, destination) = (0, 1);
    let resident = world.villager(origin, None).unwrap();
    assert!(world.relocate_household(resident, destination).is_err());
    world.decree(origin, Decree::Drought).unwrap();
    world.decree(2, Decree::Drought).unwrap();
    for invalid in [origin, 2, TOWN_COUNT] {
        assert!(world.relocate_household(resident, invalid).is_err());
    }

    let campaign = world.campaign().unwrap();
    let home_id = campaign.life(resident).unwrap().household;
    let home = campaign.household(home_id).unwrap().clone();
    let expected_members: Vec<_> = home
        .members
        .iter()
        .map(|&id| {
            let mut expected = world.person(id).clone();
            expected.town = destination;
            (id, expected)
        })
        .collect();
    let origin_before = world.towns()[origin].clone();
    let destination_before = world.towns()[destination].clone();
    let providence = world.providence();
    let plan = world.relocate_household(resident, destination).unwrap();
    assert_eq!(plan.members as usize, home.members.len());
    let from = &world.towns()[origin];
    let to = &world.towns()[destination];
    assert_eq!(from.population, origin_before.population - plan.members);
    assert_eq!(to.population, destination_before.population + plan.members);
    assert_eq!(
        from.market.household_coins() + home.coins,
        origin_before.market.household_coins()
    );
    assert_eq!(
        to.market.household_coins(),
        destination_before.market.household_coins() + home.coins
    );
    assert_eq!(
        (from.grain, to.grain),
        (origin_before.grain, destination_before.grain)
    );
    assert_eq!(world.providence(), providence);

    let campaign = world.campaign().unwrap();
    let moved = campaign.household(home_id).unwrap();
    assert_eq!(moved.town, destination);
    assert_eq!(moved.coins, home.coins);
    assert_eq!(moved.members, home.members);
    for (id, expected) in expected_members {
        assert_eq!(world.person(id), &expected);
        assert_eq!(campaign.life(id).unwrap().household, home_id);
    }
    let entry = campaign.events().last().unwrap();
    assert_eq!(entry.kind, EventKind::Relocation);
    assert_eq!(entry.town, Some(destination));
    assert_eq!(entry.actors, home.members);
    let cause = campaign.event(entry.cause.unwrap()).unwrap();
    assert_eq!((cause.kind, cause.town), (EventKind::Decree, Some(origin)));

    let other = world.villager(origin, None).unwrap();
    assert!(world.relocation_plan(other, destination).is_err());
    world.irrigate(origin).unwrap();
    world.open_rations(destination).unwrap();
    for _ in 0..DAYS_PER_WEEK {
        world.advance_day();
    }
    assert!(world.relocation_plan(other, destination).is_ok());
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    assert_eq!(restored.towns(), world.towns());
    assert!(restored.people().eq(world.people()));
    assert!(restored
        .campaign()
        .unwrap()
        .events()
        .eq(world.campaign().unwrap().events()));
}
