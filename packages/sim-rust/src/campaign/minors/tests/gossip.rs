//! What people say of the young: anybody can be suspected, and age says how far a tale goes.
use super::*;
use crate::demo_world::campaign::rumors::Tale;

/// Twelve grown neighbours who know each other, and a tale about somebody else: the first one was
/// robbed, and tells it.
struct Talk {
    world: World,
    folk: Vec<usize>,
    subject: usize,
}

fn talk(age: u32) -> Talk {
    let mut case = case();
    let (child, town) = (case.child, case.world.people[case.child].town);
    case.aged(child, age);
    let world = &case.world;
    let folk: Vec<usize> = (world.living.iter().copied())
        .filter(|&id| world.people[id].town == town && id != child && world.people[id].age(0) >= 20)
        .take(12)
        .collect();
    let campaign = case.campaign();
    for &id in &folk {
        let peers = folk.iter().filter(|&&peer| peer != id);
        campaign.lives[id].opinions = peers.map(|&peer| (peer, 5)).collect();
    }
    let (told, text) = ([folk[0], child], "sospecha".to_owned());
    let event = campaign.event_add(EventKind::Rumor, Some(town), &told, None, text);
    campaign.tales.push(Tale {
        subject: child,
        culprit: folk[5],
        origin: 0,
        believers: 0,
        event,
        taken: 0,
    });
    campaign.learn(folk[0], 0, 100);
    Talk {
        world: case.world,
        folk,
        subject: child,
    }
}

impl Talk {
    fn weeks(&mut self, weeks: u32) {
        let mut campaign = self.world.campaign.take().unwrap();
        for _ in 0..weeks * DAYS_PER_WEEK {
            campaign.day += 1;
            campaign.weekly_rumors(&mut self.world, Vec::new());
        }
        self.world.campaign = Some(campaign);
    }

    /// The first one tells the second: how firmly it is believed, and what it costs the name in it.
    fn told(&mut self) -> (u8, i8) {
        self.passed(0)
    }

    /// The same for the next one after so many.
    fn passed(&mut self, from: usize) -> (u8, i8) {
        let (teller, peer) = (self.folk[from], self.folk[from + 1]);
        let mut campaign = self.world.campaign.take().unwrap();
        let news = campaign.news_for(&self.world.people, teller, peer).unwrap();
        assert!(campaign.retell(&self.world.people, [teller, peer], news, 0));
        let out = (
            campaign.belief(peer, 0),
            campaign.opinion_of(peer, self.subject),
        );
        self.world.campaign = Some(campaign);
        out
    }
}

#[test]
fn a_tale_about_a_small_child_goes_no_further() {
    for (age, goes) in [(0, false), (6, false), (7, true)] {
        let mut talk = talk(age);
        talk.weeks(6);
        let campaign = talk.world.campaign().unwrap();
        assert_eq!(campaign.tales[0].believers > 1, goes, "at {age}");
    }
    // Nor does it when the player has somebody tell what they know.
    let mut talk = talk(6);
    let campaign = talk.world.campaign.take().unwrap();
    let people = &talk.world.people;
    let [teller, peer] = [talk.folk[0], talk.folk[1]];
    assert!(campaign.news_for(people, teller, peer).is_none());
}

/// Whoever holds a tale that goes no further still tells the others they know.
#[test]
fn a_small_child_does_not_silence_the_rest() {
    let mut talk = talk(6);
    let (teller, other) = (talk.folk[0], talk.folk[11]);
    let campaign = talk.world.campaign.as_mut().unwrap();
    let tale = Tale {
        subject: other,
        ..campaign.tales[0].clone()
    };
    campaign.tales.push(Tale {
        believers: 0,
        ..tale
    });
    campaign.learn(teller, 1, 90);
    talk.weeks(6);
    let campaign = talk.world.campaign().unwrap();
    assert_eq!(campaign.tales[0].believers, 1);
    assert!(campaign.tales[1].believers > 1);
}

#[test]
fn a_tale_about_a_child_is_believed_by_halves() {
    assert_eq!(talk(20).told(), (70, -10));
    assert_eq!(talk(16).told(), (70, -10));
    for age in [7, 15] {
        assert_eq!(talk(age).told(), (35, -5), "at {age}");
    }
}

/// Only the one robbed is half believed: whoever heard it passes it on as any other tale.
#[test]
fn a_tale_about_a_child_is_halved_only_once() {
    let mut young = talk(9);
    assert_eq!([young.passed(0), young.passed(1)], [(35, -5), (24, -3)]);
    let mut grown = talk(20);
    assert_eq!([grown.passed(0), grown.passed(1)], [(70, -10), (49, -7)]);
}

/// A second-hand tale about a child is worth the turn it takes from a weaker one about an adult.
#[test]
fn a_second_hand_tale_about_a_child_still_goes_on() {
    let mut talk = talk(9);
    let (teller, listener, other) = (talk.folk[1], talk.folk[2], talk.folk[11]);
    talk.told();
    let campaign = talk.world.campaign.as_mut().unwrap();
    let weaker = Tale {
        subject: other,
        believers: 0,
        ..campaign.tales[0].clone()
    };
    campaign.tales.push(weaker);
    campaign.learn(teller, 1, 30);
    let people = &talk.world.people;
    let mut campaign = talk.world.campaign.take().unwrap();
    let mut news = || {
        let news = campaign.news_for(people, teller, listener).unwrap();
        let believed = campaign.retell(people, [teller, listener], news, 0);
        (news.tale, believed)
    };
    assert_eq!([news(), news()], [(0, true), (1, true)]);
}

/// At 58 a listener keeps 20 of what the one robbed says of a child, and at 57 only 19: then the
/// turn goes to a weaker tale about an adult, in the week's gossip and when the player asks.
#[test]
fn what_no_listener_would_keep_leaves_its_turn_to_another() {
    for (firmly, told) in [(58, 0), (57, 1)] {
        let mut talk = talk(9);
        let (robbed, listener, other) = (talk.folk[0], talk.folk[1], talk.folk[11]);
        let campaign = talk.world.campaign.as_mut().unwrap();
        let text = "sospecha".to_owned();
        let event = campaign.event_add(EventKind::Rumor, None, &[listener, other], None, text);
        let weaker = Tale {
            subject: other,
            event,
            believers: 0,
            ..campaign.tales[0].clone()
        };
        campaign.tales.push(weaker);
        campaign.learn(robbed, 1, 40);
        campaign.hearsay.get_mut(&robbed).unwrap()[0].strength = firmly;
        let news = campaign.news_for(&talk.world.people, robbed, listener);
        assert_eq!(news.unwrap().tale, told, "at {firmly}");
        // The robbed one's weekly turn.
        campaign.lives[robbed].offset = 1;
        campaign.day = 1;
        let expected = campaign.tales[told].event;
        let mut campaign = talk.world.campaign.take().unwrap();
        campaign.weekly_rumors(&mut talk.world, Vec::new());
        let mut turns = campaign.tales_seen().iter();
        let turn = turns.find(|seen| seen.teller == robbed).unwrap();
        assert_eq!(turn.tale, expected, "at {firmly}");
    }
}

#[test]
fn a_newborn_can_still_be_suspected() {
    let mut talk = talk(0);
    let (victim, newborn) = (talk.folk[3], talk.subject);
    let offence = Offence {
        thief: newborn,
        victim,
        crime: 0,
        town: talk.world.people[newborn].town,
        noticed: true,
        taken: 0,
    };
    let mut campaign = talk.world.campaign.take().unwrap();
    campaign.day = 1; // not a fading day
    campaign.weekly_rumors(&mut talk.world, vec![offence]);
    let tale = campaign.tales.last().unwrap();
    assert_eq!((tale.subject, tale.believers), (newborn, 1));
    assert_eq!(campaign.belief(victim, campaign.tales.len() - 1), 100);
}
