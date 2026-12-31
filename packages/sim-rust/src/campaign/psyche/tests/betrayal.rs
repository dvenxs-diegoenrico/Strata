//! Betrayals: the same blow, from a stranger and from somebody dear, and from somebody nobody named.
use super::view::{lines, name};
use super::*;

const FRIEND: i8 = 70;

/// Two people of different homes, of thirty; the first is quick to blame another and thinks this of
/// the second.
fn pair(world: &mut World, opinion: i8) -> [usize; 2] {
    let people = neighbours(world, 0, 2);
    for &person in &people {
        aged(world, person, 30);
    }
    make(world, people[0], Disposition::Pride, 150);
    make(world, people[0], Disposition::Resilience, 100);
    campaign(world).lives[people[0]].opinions = vec![(people[1], opinion)];
    [people[0], people[1]]
}

/// What a blow by the second person leaves in the first: the anger, the memory, the trust and what
/// they think of them now against what they did.
fn after(blow: &dyn Fn(&mut World, usize, usize), opinion: i8) -> (u8, u8, u8, i32) {
    let mut world = island(1_100);
    let [person, other] = pair(&mut world, opinion);
    blow(&mut world, person, other);
    day_ends(&mut world);
    let anger = feels(&world, person, Feeling::Anger);
    let mut kept = mind(&world, person).memories.iter();
    let kept = kept.find(|memory| memory.blame == Blame::Person(other));
    let trust = is(&world, person, Disposition::Trust);
    let thinks = world.campaign().unwrap().opinion(person, other).unwrap();
    let less = i32::from(opinion) - i32::from(thinks);
    (anger, kept.map_or(0, |memory| memory.weight), trust, less)
}

fn say(world: &mut World, kind: EventKind, tone: i8, actors: &[usize]) {
    let event = tell(world, kind, 0, actors);
    campaign(world).psyche_tone(event, tone);
}

#[test]
fn the_same_blow_is_worse_from_a_friend() {
    type Hurt = fn(&mut World, usize, usize);
    let blows: [(&str, Hurt); 8] = [
        ("a theft seen", |world, person, thief| {
            say(world, EventKind::Justice, -1, &[thief, person]);
        }),
        ("an accusation", |world, person, accuser| {
            say(world, EventKind::Rumor, 0, &[accuser, person]);
        }),
        ("a debt", |world, person, debtor| {
            say(world, EventKind::Default, -1, &[debtor, person]);
        }),
        ("a seat for another", |world, person, judge| {
            say(world, EventKind::Career, -2, &[person, judge]);
        }),
        ("a post for another", |world, person, ruler| {
            let chosen = neighbours(world, 0, 3)[2];
            say(world, EventKind::Politics, -2, &[person, chosen, ruler]);
        }),
        ("a post taken back", |world, person, ruler| {
            say(world, EventKind::Politics, -1, &[person, ruler]);
        }),
        ("a plea refused", |world, person, asked| {
            say(world, EventKind::Choice, -1, &[asked, person]);
        }),
        ("the other side", |world, person, rebel| {
            let event = tell(world, EventKind::Choice, 0, &[rebel]);
            campaign(world).psyche_tone(event, -2);
            campaign(world).psyche_befell(event, vec![person]);
        }),
    ];
    for (what, blow) in &blows {
        let stranger = after(blow, 0);
        let friend = after(blow, FRIEND);
        assert!(stranger.0 > 0, "{what}: {stranger:?}");
        assert!(friend.0 > stranger.0, "{what}: {friend:?} {stranger:?}");
        assert!(friend.1 > stranger.1, "{what}: {friend:?} {stranger:?}");
        assert!(friend.2 < stranger.2, "{what}: {friend:?} {stranger:?}");
        assert!(friend.3 > stranger.3, "{what}: {friend:?} {stranger:?}");
    }
}

/// Kin are dear too, unless they were already thought ill of.
#[test]
fn a_blow_from_ones_own_family_is_a_betrayal() {
    let felt = |opinion: i8, kin: bool| {
        let mut world = island(1_100);
        let [person, mother] = pair(&mut world, opinion);
        if kin {
            world.people[person].parents = Some([mother, mother]);
        }
        say(&mut world, EventKind::Rumor, 0, &[mother, person]);
        day_ends(&mut world);
        feels(&world, person, Feeling::Anger)
    };
    assert!(felt(0, true) > felt(0, false));
    assert_eq!(felt(-60, true), felt(-60, false));
}

/// Other rules take their part of the opinion the same day: what counts is what there was before.
#[test]
fn they_were_a_friend_until_that_day() {
    let blow = |world: &mut World, person: usize, thief: usize| {
        say(world, EventKind::Justice, -1, &[thief, person]);
    };
    let lost = |world: &mut World, person: usize, thief: usize| {
        blow(world, person, thief);
        campaign(world).move_opinion(person, thief, -40);
    };
    assert_eq!(after(&blow, FRIEND).0, after(&lost, FRIEND).0);
    // The next day they are not one any more.
    let mut world = island(1_100);
    let [person, thief] = pair(&mut world, FRIEND);
    campaign(&mut world).move_opinion(person, thief, -40);
    day_ends(&mut world);
    blow(&mut world, person, thief);
    day_ends(&mut world);
    assert_eq!(feels(&world, person, Feeling::Anger), after(&blow, 0).0);
}

/// Whoever remembers having made friends with someone remembers it when they fall out.
#[test]
fn a_broken_friendship_hurts_more_than_a_quarrel() {
    let broken = |friends: bool| {
        let mut world = island(1_100);
        let [person, other] = pair(&mut world, 0);
        if friends {
            say(&mut world, EventKind::Bond, 1, &[person, other]);
            day_ends(&mut world);
        }
        campaign(&mut world).lives[person].opinions = vec![(other, -50)];
        say(&mut world, EventKind::Bond, -1, &[person, other]);
        day_ends(&mut world);
        let anger = feels(&world, person, Feeling::Anger);
        (anger, lines(&world, person).join("\n"))
    };
    let ((quarrel, plain), (betrayal, told)) = (broken(false), broken(true));
    // The second bond is of a kind they are a little used to.
    assert!(betrayal > quarrel, "{betrayal} {quarrel}");
    assert!(told.contains(" era su amig") && !plain.contains(" era su amig"));
}

#[test]
fn the_memory_says_who_it_was_to_them() {
    let mut world = island(1_100);
    let [person, accuser] = pair(&mut world, FRIEND);
    world.people[accuser].female = true;
    let tale = tell(&mut world, EventKind::Rumor, 0, &[accuser, person]);
    campaign(&mut world).events[tale].text = "Corre un rumor.".into();
    day_ends(&mut world);
    let line = format!(
        "Recuerda: «Corre un rumor»; {} era su amiga (año 1).",
        name(&world, accuser)
    );
    assert_eq!(lines(&world, person).last(), Some(&line));
}

/// A friend who robs unseen is a thief like any other: nobody knows it was them. Nor does whoever
/// only suspects, rightly or not, know that they have been betrayed.
#[test]
fn an_unknown_thief_betrays_nobody() {
    let blow = |opinion: i8| {
        let mut world = island(1_100);
        let [person, thief] = pair(&mut world, opinion);
        let deed = tell(&mut world, EventKind::Choice, 0, &[thief]);
        let theft = campaign(&mut world).event_add(
            EventKind::Crime,
            Some(0),
            &[thief, person],
            Some(deed),
            "Un robo.".into(),
        );
        campaign(&mut world).event_add(
            EventKind::Rumor,
            Some(0),
            &[person, thief],
            Some(theft),
            "Una sospecha.".into(),
        );
        day_ends(&mut world);
        let page = lines(&world, person).join("\n");
        assert!(!page.contains(" era su "), "{page}");
        (
            mind(&world, person).feelings,
            is(&world, person, Disposition::Trust),
        )
    };
    assert_eq!(blow(FRIEND), blow(0));
}

/// A thief the guards caught is not betrayed by the friend they robbed.
#[test]
fn whoever_did_wrong_is_not_the_one_betrayed() {
    let blow = |world: &mut World, thief: usize, owner: usize| {
        say(world, EventKind::Justice, -1, &[thief, owner]);
    };
    assert_eq!(after(&blow, FRIEND).0, after(&blow, 0).0);
}

/// The talk of a town goes on from tale to tale, and a thief knows from whom they stole however far
/// it has come: the friend they robbed does not betray them. Whoever did nothing is betrayed.
#[test]
fn a_thief_is_not_betrayed_by_the_talk_that_follows() {
    for tales in 1..=3 {
        for guilty in [true, false] {
            let mut world = island(1_100);
            let [person, robbed] = pair(&mut world, FRIEND);
            let thief = neighbours(&world, 0, 3)[2];
            let who = if guilty { person } else { thief };
            let mut cause = tell(&mut world, EventKind::Crime, 0, &[who, robbed]);
            day_ends(&mut world);
            for _ in 0..tales {
                campaign(&mut world).day += 1;
                let text = String::from("Corre un rumor.");
                let actors = [robbed, person];
                cause = campaign(&mut world).event_add(
                    EventKind::Rumor,
                    Some(0),
                    &actors,
                    Some(cause),
                    text,
                );
                // The one judged is the last: the others only lead to it.
                campaign(&mut world).psyche.seen = cause;
            }
            day_ends(&mut world);
            let memories = &mind(&world, person).memories;
            let rumor = |memory: &&Memory| memory.kind == EventKind::Rumor;
            let kept = memories.iter().find(rumor).unwrap();
            assert_eq!(kept.event, cause);
            assert_eq!(kept.dear.is_none(), guilty, "{tales} {guilty}");
        }
    }
}

/// A child steals as they saw at home, and a friend of the robbed home's points at whoever set the
/// example. That one paid for a theft of their own, but this is not it: they are betrayed.
#[test]
fn an_old_theft_behind_another_does_not_excuse_the_accuser() {
    let blow = |thief_of_this: bool| {
        let mut world = island(1_100);
        let [person, accuser] = pair(&mut world, FRIEND);
        let child = neighbours(&world, 0, 3)[2];
        let mut cause = None;
        let thief = if thief_of_this { person } else { child };
        for (kind, who) in [
            (EventKind::Crime, person),
            (EventKind::Justice, person),
            (EventKind::Crime, thief),
        ] {
            let text = "Un robo.".into();
            let told = campaign(&mut world).event_add(kind, Some(0), &[who], cause, text);
            cause = Some(told);
        }
        campaign(&mut world).psyche_forget(&[person]);
        let who = [accuser, person];
        let text = "Una sospecha.".into();
        campaign(&mut world).event_add(EventKind::Rumor, Some(0), &who, cause, text);
        day_ends(&mut world);
        lines(&world, person).join("\n").contains(" era su amig")
    };
    assert!(blow(false), "somebody else's theft");
    assert!(!blow(true), "their own");
}
