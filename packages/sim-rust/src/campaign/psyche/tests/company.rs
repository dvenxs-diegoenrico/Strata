//! Who is somebody dear, whose company counts in the worst days, and that a parting is, for the town
//! that evening, a death as any other.
use super::stress::carry;
use super::worst::{at_the_edge, weeks};
use super::*;
use crate::campaign::ties::Act;
use crate::campaign::Post;

fn stayed(world: &World) -> u32 {
    world.campaign().unwrap().mourning_totals().stayed
}

fn says_alone(world: &World, person: usize) -> bool {
    let page = world.campaign().unwrap().mind_view(world, person);
    page.unwrap().alone
}

/// Makes `other` what `tie` says to a person.
fn relate(world: &mut World, person: usize, other: usize, tie: &str) {
    let far = neighbours(world, 1, 3);
    match tie {
        "partner" => {
            world.people[person].partner = Some(other);
            world.people[other].partner = Some(person);
        }
        "child" => world.people[other].parents = Some([person, far[0]]),
        "parent" => world.people[person].parents = Some([other, far[0]]),
        "sibling" => {
            world.people[person].parents = Some([far[1], far[2]]);
            world.people[other].parents = Some([far[1], far[2]]);
        }
        "grandchild" => {
            world.people[far[1]].parents = Some([person, far[0]]);
            world.people[other].parents = Some([far[1], far[2]]);
        }
        "grandparent" => {
            world.people[far[1]].parents = Some([other, far[0]]);
            world.people[person].parents = Some([far[1], far[2]]);
        }
        _ => {}
    }
}

/// Family in town is somebody, though nobody has written down what they think. Only thinking ill of
/// the person takes them away. And while there is anybody the page does not say they are alone.
#[test]
fn family_in_town_is_somebody_unless_they_think_ill() {
    let kin = [
        "partner",
        "child",
        "parent",
        "sibling",
        "grandchild",
        "grandparent",
    ];
    for tie in kin {
        for (thinks, stays) in [(None, true), (Some(0), true), (Some(-1), false)] {
            let mut world = island(1_100);
            let (person, _) = at_the_edge(&mut world);
            let other = neighbours(&world, 0, 9)[8];
            aged(&mut world, other, 30);
            relate(&mut world, person, other, tie);
            if let Some(opinion) = thinks {
                campaign(&mut world).lives[other].opinions = vec![(person, opinion)];
            }
            // Whatever the person thinks of them.
            campaign(&mut world).lives[person].opinions = vec![(other, -60)];
            let gone = weeks(&mut world, person).is_some();
            assert_eq!(
                (gone, stayed(&world) > 0),
                (!stays, stays),
                "{tie} {thinks:?}"
            );
        }
    }
    // Somebody of theirs who comes to live here: the page no longer says it.
    let mut world = island(1_100);
    let (person, _) = at_the_edge(&mut world);
    carry(&mut world, person, 1_000);
    with(&mut world, |campaign, world| {
        campaign.worst_days(world, person)
    });
    assert!(says_alone(&world, person));
    let other = neighbours(&world, 0, 9)[8];
    aged(&mut world, other, 30);
    relate(&mut world, person, other, "sibling");
    assert!(!says_alone(&world, person));
}

/// What one neighbour who hardly knows them does in the weeks after their page says it. Says who
/// stayed, or nobody.
fn neighbour_comes(act: Act, comes: impl Fn(u32) -> bool, thinks: i8) -> Option<String> {
    let mut world = island(1_100);
    let (person, _) = at_the_edge(&mut world);
    let other = neighbours(&world, 0, 9)[8];
    aged(&mut world, other, 30);
    campaign(&mut world).lives[other].opinions = vec![(person, thinks)];
    for week in 0..20 {
        carry(&mut world, person, 1_000);
        with(&mut world, |campaign, world| {
            campaign.worst_days(world, person);
            campaign.psyche_partings(world);
        });
        if world.people[person].died.is_some() {
            return None;
        }
        if stayed(&world) > 0 {
            let events = &world.campaign().unwrap().events;
            let mut told = events
                .iter()
                .filter(|event| event.text.contains("no se apartó"));
            let told = told.next().unwrap();
            assert_eq!(told.actors, [person, other]);
            return Some(told.text.clone());
        }
        assert!(says_alone(&world, person));
        campaign(&mut world).day += 2;
        if comes(week) {
            with(&mut world, |campaign, world| {
                campaign.after(world, other, person, act, None);
                // Whatever that made of what they think: it is having been there that counts.
                for (id, peer, by) in [(other, person, thinks), (person, other, 0)] {
                    campaign.lives[id].opinions = vec![(peer, by)];
                }
            });
        }
        campaign(&mut world).day += DAYS_PER_WEEK - 2;
    }
    unreachable!("one or the other within weeks")
}

#[test]
fn whoever_keeps_coming_is_in_time() {
    for act in [Act::Talk, Act::Comfort, Act::Gift] {
        let told = neighbour_comes(act, |_| true, 3);
        let told = told.unwrap_or_else(|| panic!("{act:?}"));
        assert!(told.contains(" no se apartó de "), "{told}");
    }
    // Every other week is enough; from the last weeks, too.
    assert!(neighbour_comes(Act::Talk, |week| week % 2 == 0, 3).is_some());
    assert!(neighbour_comes(Act::Talk, |week| week >= 6, 3).is_some());
    // Once is not, nor now and then, nor who came and stopped coming.
    assert!(neighbour_comes(Act::Talk, |week| week == 3, 3).is_none());
    assert!(neighbour_comes(Act::Talk, |week| week % 5 == 0, 3).is_none());
    assert!(neighbour_comes(Act::Talk, |week| week < 3, 3).is_none());
    // Nor who comes to argue, nor somebody who dislikes them.
    assert!(neighbour_comes(Act::Argue, |_| true, 3).is_none());
    assert!(neighbour_comes(Act::Talk, |_| true, -1).is_none());
}

/// A player with only what a player can order: a neighbour who hardly knows them, once a week.
#[test]
fn a_player_who_comes_every_week_is_in_time_and_one_who_comes_once_is_not() {
    let lives = |visits: u32| {
        let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, ON);
        campaign(&mut world).psyche.seen = campaign(&mut world).events.len();
        let (person, _) = at_the_edge(&mut world);
        let player = neighbours(&world, 0, 9)[8];
        aged(&mut world, player, 30);
        campaign(&mut world).lives[player].opinions = vec![(person, 5)];
        campaign(&mut world).lives[person].opinions = vec![(player, 5)];
        world.follow(player).unwrap();
        world.begin_year(player).unwrap();
        let mut made = 0;
        for _ in 0..20 {
            carry(&mut world, person, 1_000);
            with(&mut world, |campaign, world| {
                campaign.worst_days(world, person);
                campaign.psyche_partings(world);
            });
            if world.people[person].died.is_some() {
                return false;
            }
            if stayed(&world) > 0 {
                return true;
            }
            if made < visits {
                // Never past what a life can owe of its weeks: they are lived in between.
                campaign(&mut world).ties.seat.owed = 0;
                world.talk(player, person, Act::Talk).unwrap();
                made += 1;
            }
            campaign(&mut world).day += DAYS_PER_WEEK;
        }
        unreachable!("one or the other within weeks");
    };
    assert!(lives(20) && !lives(1));
}

/// Everybody thinks ill of them: whoever does not is in time that very day.
fn nobody_near(world: &mut World, person: usize) {
    for life in &mut campaign(world).lives {
        life.opinions.retain(|&(peer, _)| peer != person);
        life.opinions.push((person, -100));
    }
}

/// On a month's last day, who rules, holds a post, works in a workshop or is the master of a trade
/// leaves all of it the same evening, and what they had is counted where it went.
#[test]
fn whoever_parts_leaves_their_places_that_evening() {
    let mut before = World::new_seeded_campaign(5, 1_100, Difficulty::Gentle, ON);
    let at_work = |world: &World| {
        let campaign = world.campaign().unwrap();
        (0..TOWN_COUNT).find_map(|town| {
            let shops = campaign.workshops(town).iter();
            let mut hands = shops.flat_map(|shop| &shop.workers);
            hands.next().map(|&id| (town, id))
        })
    };
    let last_day = |world: &World| world.campaign().unwrap().day % DAYS_PER_MONTH == 27;
    while !last_day(&before) || at_work(&before).is_none() {
        before.advance_day();
        assert!(before.month < 60 * 12, "no workshop");
    }
    let (town, hand) = at_work(&before).unwrap();
    let campaign_ = before.campaign().unwrap();
    let holder = |post: &Post| campaign_.holder(town, *post).map(|holder| holder.person);
    let trades = campaign_.jobs.iter();
    let trades = trades.filter(|(&id, _)| before.people[id].town == town);
    let master = trades.max_by_key(|(&id, job)| (job.rank, job.skill, id));
    for (place, person) in [
        ("ruler", campaign_.seat(town).unwrap().ruler),
        ("post", Post::ALL.iter().find_map(holder).unwrap()),
        ("workshop", hand),
        ("master", *master.unwrap().0),
    ] {
        let mut world = before.clone();
        nobody_near(&mut world, person);
        let campaign_ = campaign(&mut world);
        let loss = campaign_.event_add(EventKind::Weather, Some(town), &[], None, String::new());
        campaign_.psyche.partings.push((person, loss));
        world.advance_day();
        let campaign_ = world.campaign().unwrap();
        assert_eq!(
            campaign_.lives[person].death,
            Some(DeathCause::Suicide),
            "{place}"
        );
        assert_ne!(campaign_.seat(town).unwrap().ruler, person, "{place}");
        let mut holders = Post::ALL
            .iter()
            .filter_map(|&post| campaign_.holder(town, post));
        assert!(holders.all(|holder| holder.person != person), "{place}");
        let mut shops = campaign_.workshops(town).iter();
        assert!(shops.all(|shop| !shop.workers.contains(&person)), "{place}");
        assert_eq!(campaign_.workplace(person), None, "{place}");
        assert!(!campaign_.jobs.contains_key(&person), "{place}");
    }
    // And the coins of whoever had nobody are in the town's till, for the market of the day after.
    let campaign_ = before.campaign().unwrap();
    let alone = before.living.iter().copied().find(|&id| {
        let life = &campaign_.lives[id];
        before.people[id].town == town
            && campaign_.homes[life.household].members.len() == 1
            && life.children.is_empty()
    });
    let alone = alone.unwrap();
    let till = |parts: bool| {
        let mut world = before.clone();
        let campaign_ = campaign(&mut world);
        campaign_.homes[campaign_.lives[alone].household].coins += 50_000;
        nobody_near(&mut world, alone);
        if parts {
            let loss = tell(&mut world, EventKind::Weather, town, &[]);
            campaign(&mut world).psyche.partings.push((alone, loss));
        }
        world.advance_day();
        let market = &world.towns[town].market;
        market.total_coins() - market.household_coins()
    };
    assert!(till(true) > till(false) + 10_000);
}

/// A family that lost several in months is told of with the causes that can be named, and the count
/// of that one with no name is not said either.
#[test]
fn the_story_of_a_family_does_not_name_it() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 5);
    let [one, other, ..] = people[..] else {
        unreachable!()
    };
    campaign(&mut world).lives[one].children = people[2..].to_vec();
    for &child in &people[2..] {
        world.people[child].parents = Some([one, other]);
    }
    tell(&mut world, EventKind::Marriage, 0, &[one, other]);
    dies(&mut world, one, DeathCause::Hunger, None);
    for &id in &people[1..] {
        dies(&mut world, id, DeathCause::Suicide, None);
    }
    let story = |world: &World| {
        let mut all = crate::stories::sift(world, usize::MAX).into_iter();
        all.find(|story| story.pattern == "La familia que se apagó")
            .unwrap()
    };
    let told = story(&world);
    assert_eq!(told.cast.len(), 5);
    let by = |cause: DeathCause| cause.name();
    assert!(
        told.summary.contains("murieron 5 de la familia"),
        "{}",
        told.summary
    );
    assert!(
        told.summary
            .contains(&format!("1 por {}", by(DeathCause::Hunger))),
        "{}",
        told.summary
    );
    assert!(!told.summary.contains(by(DeathCause::Suicide)));
    // With no other to name, none is.
    campaign(&mut world).lives[one].death = Some(DeathCause::Suicide);
    let told = story(&world);
    assert!(!told.summary.contains(" por "), "{}", told.summary);
    assert!(told.summary.contains("murieron 5 de la familia"));
}
