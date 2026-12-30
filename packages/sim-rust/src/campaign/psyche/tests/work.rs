//! What a workshop is to people: the place they lose or keep, the trade they learn, the business they
//! buy, inherit or see close. Of an event of work the boss is named first and it befalls the last.
use super::*;

/// A boss and somebody who works for them, of different homes.
fn pair(world: &World) -> (usize, usize) {
    let people = neighbours(world, 0, 2);
    (people[0], people[1])
}

fn told(world: &mut World, kind: EventKind, tone: i8, actors: &[usize]) -> usize {
    let event = tell(world, kind, 0, actors);
    campaign(world).psyche_tone(event, tone);
    event
}

/// What the newest memory of somebody is of, in the words of their page.
fn why(world: &World, person: usize) -> String {
    let memory = mind(world, person).memories.last().unwrap();
    world.campaign().unwrap().about(world, person, memory, true)
}

#[test]
fn losing_a_place_hurts_and_keeping_it_is_thanked() {
    let mut world = island(1_100);
    let (boss, worker) = pair(&world);
    make(&mut world, worker, Disposition::Pride, 255);
    let sacked = told(&mut world, EventKind::Work, -1, &[boss, worker]);
    let judgement = judged(&world, sacked, worker).unwrap();
    assert_eq!(judgement.feeling, Feeling::Anger, "whoever sent them home");
    assert!(judged(&world, sacked, boss).is_none());
    let mate = housemate(&world, worker);
    assert_eq!(
        judged(&world, sacked, mate).unwrap().feeling,
        Feeling::Fear,
        "one wage less at home"
    );
    day_ends(&mut world);
    assert!(why(&world, worker).ends_with("por quitarle su puesto"));

    let mut world = island(1_100);
    told(&mut world, EventKind::Work, 1, &[boss, worker]);
    day_ends(&mut world);
    assert_eq!(feels(&world, worker, Feeling::Gratitude), 50);
    assert_eq!(feels(&world, boss, Feeling::Gratitude), 0);
}

/// Nobody leaves a boss they cannot stand without anger, and the boss is ashamed of it.
#[test]
fn walking_out_is_felt_on_both_sides() {
    let mut world = island(1_100);
    let (boss, worker) = pair(&world);
    let left = told(&mut world, EventKind::Work, -2, &[boss, worker]);
    assert_eq!(
        judged(&world, left, worker).unwrap().feeling,
        Feeling::Anger
    );
    day_ends(&mut world);
    assert_eq!(feels(&world, boss, Feeling::Shame), 25);
}

#[test]
fn a_trade_begins_with_hope_and_ends_in_joy_for_two() {
    let mut world = island(1_100);
    let (master, young) = pair(&world);
    told(&mut world, EventKind::Work, 2, &[master, young]);
    day_ends(&mut world);
    assert_eq!(feels(&world, young, Feeling::Hope), 40);
    assert_eq!(feels(&world, master, Feeling::Hope), 0);
    let mut world = island(1_100);
    told(&mut world, EventKind::Work, 3, &[master, young]);
    day_ends(&mut world);
    assert_eq!(feels(&world, young, Feeling::Joy), 60);
    assert_eq!(feels(&world, master, Feeling::Joy), 25);
    assert_eq!(why(&world, young), "por haber aprendido un oficio");
}

/// A workshop of the town that somebody buys: their first, and then any other.
#[test]
fn a_first_workshop_is_an_achievement_and_the_next_is_trade() {
    let mut world = island(1_100);
    let person = neighbours(&world, 0, 1)[0];
    let home = campaign(&mut world).lives[person].household;
    campaign(&mut world).homes[home].coins += 1_000_000;
    let opens = |world: &mut World, kind| {
        let event = tell(world, EventKind::Goods, 0, &[]);
        campaign(world).own_shop(0, kind, event)
    };
    let mill = opens(&mut world, WorkshopKind::Mill);
    with(&mut world, |campaign, world| {
        campaign.test_sale(world, mill, home)
    });
    day_ends(&mut world);
    let buyer = world.campaign().unwrap().events.last().unwrap().actors[0];
    assert_eq!(why(&world, buyer), "por tener un taller propio");
    let before = mind(&world, buyer).memories.clone();
    let oven = opens(&mut world, WorkshopKind::Bakery);
    campaign(&mut world).day += 1;
    with(&mut world, |campaign, world| {
        campaign.test_sale(world, oven, home)
    });
    day_ends(&mut world);
    assert_eq!(mind(&world, buyer).memories, before);
}

/// It closes: whoever worked there fears for the bread, and whose it was has lost it.
#[test]
fn a_workshop_that_closes_is_a_loss_to_its_owner_and_a_scare_to_its_people() {
    let mut world = island(1_100);
    let (owner, worker) = pair(&world);
    let event = tell(&mut world, EventKind::Goods, 0, &[worker]);
    campaign(&mut world).shop_mourned(event, &[worker, owner], vec![owner]);
    let judgement = judged(&world, event, owner).unwrap();
    assert!(matches!(judgement.feeling, Feeling::Grief | Feeling::Guilt));
    day_ends(&mut world);
    assert_eq!(feels(&world, worker, Feeling::Fear), 40);
    assert_eq!(feels(&world, owner, Feeling::Fear), 0, "once, as an owner");
    assert!(why(&world, owner).ends_with("por el taller que perdió"));
}

#[test]
fn whoever_inherits_the_workshop_they_learnt_in_owes_it_to_their_master() {
    let mut world = island(1_100);
    let (master, heir) = pair(&world);
    told(&mut world, EventKind::Goods, 2, &[master, heir]);
    day_ends(&mut world);
    assert_eq!(feels(&world, heir, Feeling::Gratitude), 80);
    assert!(why(&world, heir).ends_with("por dejarle el taller"));
}
