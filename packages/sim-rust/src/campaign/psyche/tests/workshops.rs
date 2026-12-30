//! What a workshop is to whoever buys, inherits or loses it, and to those who work in one that closes.
//! What work under its boss does is `work.rs`.
use super::view::name;
use super::work::{mill, Mill};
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

/// What everybody thinks of everybody.
fn opinions(world: &World) -> Vec<Vec<(usize, i8)>> {
    let lives = world.campaign().unwrap().lives.iter();
    lives.map(|life| life.opinions.clone()).collect()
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
    let thought = opinions(&world);
    day_ends(&mut world);
    assert_eq!(opinions(&world), thought, "nobody is to be thanked");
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
    let thought = opinions(&world);
    day_ends(&mut world);
    assert_eq!(opinions(&world), thought, "nobody is to blame");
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
    // The workshops move no opinion for it: this layer does, once, and only of the heir.
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.opinion(heir, master), Some(10));
    assert_eq!(campaign.opinion(master, heir), None);
}

/// Everybody in the home of the mill's owner is in bed, and somebody who works there takes over.
fn taken_over(mill: &mut Mill) -> usize {
    let boss = mill.boss;
    with(&mut mill.world, |campaign, world| {
        let home = &campaign.homes[campaign.lives[boss].household];
        for id in home.members.clone() {
            campaign.lives[id].condition = Some(Condition::Fever);
        }
        campaign.name_bosses(world, 0);
    });
    let event = mill.world.campaign().unwrap().events.last().unwrap();
    assert!(event.text.contains(" se hace cargo de"), "{}", event.text);
    event.id
}

/// The owner leaves it to somebody who learnt there.
fn left_to(mill: &mut Mill, heir: usize) {
    let boss = mill.boss;
    with(&mut mill.world, |campaign, world| {
        assert_eq!(campaign.test_leaves_mill(world, boss, heir), Some(heir));
    });
}

#[test]
fn whoever_takes_over_a_workshop_has_earned_it() {
    let mut plain = mill(50);
    let mut ready = plain.clone();
    let event = taken_over(&mut plain);
    let new = plain.world.campaign().unwrap().events[event].actors[1];
    let mate = housemate(&plain.world, new);
    let thought = opinions(&plain.world);
    day_ends(&mut plain.world);
    assert_eq!(plain.heart(new), [(Feeling::Joy, 35)]);
    assert_eq!(plain.heart(mate), [(Feeling::Joy, 10)]);
    assert_eq!(plain.heart(plain.boss), [], "in bed, and not to be thanked");
    assert_eq!(opinions(&plain.world), thought, "their own merit");
    // The words, for whom it is enough to be remembered.
    for id in [new, mate] {
        campaign(&mut ready.world).lives[id].traits[4] = 250;
    }
    taken_over(&mut ready);
    day_ends(&mut ready.world);
    let said = "por hacerse cargo del taller";
    let home = format!(
        "por el nuevo cargo de {} en el taller",
        name(&ready.world, new)
    );
    assert_eq!(why(&ready.world, new), said);
    let campaign = ready.world.campaign().unwrap();
    let told = Memory {
        event,
        ..mind(&ready.world, new).memories.last().unwrap().clone()
    };
    assert_eq!(campaign.about(&ready.world, mate, &told, true), home);
    dies(&mut ready.world, new, DeathCause::OldAge, None);
    assert_eq!(why(&ready.world, new), said);
}

/// Left to whoever runs it from that same day: one good thing and not two, whichever is told first.
#[test]
fn whoever_inherits_and_takes_over_the_same_day_feels_it_once() {
    let plain = mill(50);
    let mut first = plain.clone();
    let event = taken_over(&mut first);
    let new = first.world.campaign().unwrap().events[event].actors[1];
    left_to(&mut first, new);
    let mut last = plain;
    left_to(&mut last, new);
    taken_over(&mut last);
    for mut mill in [first, last] {
        day_ends(&mut mill.world);
        assert_eq!(mill.heart(new), [(Feeling::Gratitude, 80)]);
        let mate = housemate(&mill.world, new);
        assert_eq!(mill.heart(mate), [(Feeling::Joy, 30)]);
    }
}
