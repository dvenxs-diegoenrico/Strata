//! What people remember, for how long, and what they come to think of others.
use super::*;

/// Lets weeks pass on a person's own weekday, with nothing happening. Start on that weekday.
fn weeks_pass(world: &mut World, weeks: u32) {
    for _ in 0..weeks {
        campaign(world).day += DAYS_PER_WEEK;
        day_ends(world);
    }
}

/// Puts the calendar on a person's weekday.
pub(super) fn on_the_day_of(world: &mut World, person: usize) {
    let campaign = campaign(world);
    campaign.day = campaign.lives[person].offset;
}

pub(super) fn weights(world: &World, person: usize) -> Vec<u8> {
    let memories = mind(world, person).memories.iter();
    memories.map(|memory| memory.weight).collect()
}

pub(super) fn memory(event: usize, weight: u8, formative: bool) -> Memory {
    Memory {
        event,
        day: 0,
        feeling: Feeling::Envy,
        weight,
        blame: Blame::Nobody,
        formative,
        young: false,
        role: Role::Subject,
        dear: None,
        apart: 0,
        kind: EventKind::Weather,
        settled: false,
        sworn: None,
        reopened: None,
        latest: Latest {
            event,
            day: 0,
            blame: Blame::Nobody,
            ruler: None,
            amount: weight,
            role: Role::Subject,
            tone: 0,
        },
        then: Then::default(),
        first: true,
    }
}

#[test]
fn a_child_who_starved_remembers_it_for_life() {
    let mut world = island(1_100);
    let child = neighbours(&world, 0, 1)[0];
    aged(&mut world, child, 8);
    campaign(&mut world).lives[child].traits[4] = 80;
    on_the_day_of(&mut world, child);
    let hunger = tell(&mut world, EventKind::Hunger, 0, &[child]);
    day_ends(&mut world);
    let kept = mind(&world, child).memories.clone();
    assert_eq!(kept.len(), 1);
    assert_eq!((kept[0].event, kept[0].weight), (hunger, 117));
    assert!(kept[0].formative);
    weeks_pass(&mut world, 60 * 48);
    assert_eq!(mind(&world, child).memories, kept);
}

/// At thirteen, or for less than a hundred, it is a memory like any other.
#[test]
fn only_a_heavy_memory_of_a_child_is_for_life() {
    for (years, nerves, formative) in [(12, 80, true), (13, 80, false), (12, 50, false)] {
        let mut world = island(1_100);
        let person = neighbours(&world, 0, 1)[0];
        aged(&mut world, person, years);
        campaign(&mut world).lives[person].traits[4] = nerves;
        tell(&mut world, EventKind::Hunger, 0, &[person]);
        day_ends(&mut world);
        assert_eq!(mind(&world, person).memories[0].formative, formative);
    }
}

#[test]
fn an_adult_forgets_a_small_thing() {
    let mut world = island(1_100);
    let person = neighbours(&world, 0, 1)[0];
    let mate = housemate(&world, person);
    aged(&mut world, person, 30);
    on_the_day_of(&mut world, person);
    tell(&mut world, EventKind::Illness, 0, &[mate]);
    day_ends(&mut world);
    assert_eq!(weights(&world, person), [40]);
    weeks_pass(&mut world, 7);
    assert_eq!(weights(&world, person), [40]);
    weeks_pass(&mut world, 1);
    assert_eq!(weights(&world, person), [39]);
    weeks_pass(&mut world, 40 * 8 - 9);
    assert_eq!(weights(&world, person), [1]);
    weeks_pass(&mut world, 1);
    assert!(weights(&world, person).is_empty());
}

#[test]
fn a_light_blow_is_not_remembered() {
    let mut world = island(1_100);
    let person = neighbours(&world, 0, 1)[0];
    let mate = housemate(&world, person);
    campaign(&mut world).lives[person].traits[4] = 48;
    tell(&mut world, EventKind::Illness, 0, &[mate]);
    day_ends(&mut world);
    assert_eq!(feels(&world, person, Feeling::Fear), 39);
    assert!(weights(&world, person).is_empty());
}

#[test]
fn twelve_memories_and_the_lightest_goes() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    let (person, other) = (people[0], people[1]);
    let old = tell(&mut world, EventKind::Weather, 0, &[]);
    campaign(&mut world).psyche.minds[person].memories =
        (0..12).map(|i| memory(old, 40 + i, i == 0)).collect();
    campaign(&mut world).psyche.minds[other].memories = vec![memory(old, 200, true); 12].into();
    // 60 of fear: the 41 gives way, for the 40 is for life.
    for sick in [person, other] {
        tell(&mut world, EventKind::Illness, 0, &[sick]);
    }
    day_ends(&mut world);
    let mut expected: Vec<u8> = (40..52).filter(|&weight| weight != 41).collect();
    expected.push(60);
    assert_eq!(weights(&world, person), expected);
    assert_eq!(weights(&world, other), [200; 12], "all for life");
    // And what is no heavier than the lightest finds no room.
    campaign(&mut world).psyche.minds[person].memories = vec![memory(old, 60, false); 12].into();
    campaign(&mut world).psyche.minds[person].habits = Default::default();
    tell(&mut world, EventKind::Illness, 0, &[person]);
    day_ends(&mut world);
    assert!(mind(&world, person)
        .memories
        .iter()
        .all(|memory| memory.event == old));
}

#[test]
fn the_same_again_renews_the_memory_there_is() {
    let mut world = island(1_100);
    let person = neighbours(&world, 0, 1)[0];
    let first = tell(&mut world, EventKind::Illness, 0, &[person]);
    tell(&mut world, EventKind::Illness, 0, &[person]);
    tell(&mut world, EventKind::Hunger, 0, &[person]);
    day_ends(&mut world);
    // 60, and half of 48; hunger is another kind.
    assert_eq!(weights(&world, person), [84, 90]);
    assert_eq!(mind(&world, person).memories[0].event, first);
}

/// What lets most people be passed over agrees with a count of their memories, made here on its own.
/// Says how many wounds and names there are.
pub(super) fn counts_agree(mind: &Mind, when: &str) -> [u32; 2] {
    let (mut wounds, mut names) = (0, 0);
    for memory in mind.memories.iter() {
        // What they have come to terms with is no wound.
        if memory.weight >= 150 && !memory.settled {
            wounds |= super::super::memory::bit(memory.kind);
        }
        let blamed = matches!(memory.blame, Blame::Person(_));
        names += u8::from(blamed || memory.sworn.is_some());
    }
    assert_eq!(mind.memories.counts(), (wounds, names), "{when}");
    for kind in mind.memories.iter().map(|memory| memory.kind) {
        assert!(mind.memories.may_have(kind), "{when}");
    }
    let whom = |memory: &Memory| match memory.blame {
        Blame::Person(peer) if memory.sworn != Some(peer) => [memory.sworn, Some(peer)],
        _ => [memory.sworn, None],
    };
    let whom: Vec<usize> = mind.memories.iter().flat_map(whom).flatten().collect();
    assert_eq!(mind.memories.named(), whom, "{when}");
    // From the very day of the newest, when one from before it may be about to fade.
    let memories = || mind.memories.iter();
    let last = memories().map(|memory| memory.day).max().unwrap_or(0);
    let fades = |day: u32| {
        memories().any(|memory| {
            let weeks = (day - memory.day) / DAYS_PER_WEEK;
            !memory.formative && weeks > 0 && weeks.is_multiple_of(rules().memory.fade_weeks)
        })
    };
    for day in last..last + DAYS_PER_WEEK {
        assert!(
            !fades(day) || mind.memories.may_fade(day),
            "{when}, day {day}, a new one"
        );
    }
    // The weeks in which one of them loses weight, over a whole turn of them; and the days they came
    // are not among those: none has begun to fade yet.
    for day in last + DAYS_PER_WEEK..last + (1 + rules().memory.fade_weeks) * DAYS_PER_WEEK {
        assert_eq!(mind.memories.may_fade(day), fades(day), "{when}, day {day}");
    }
    [wounds.count_ones(), names.into()]
}

#[test]
fn the_counts_of_a_mind_agree_with_its_memories() {
    for seed in [2, 3, 9, 17] {
        let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Historical, ON);
        let (mut found, mut settled) = ([0; 2], 0);
        for half in 0..24 {
            for _ in 0..DAYS_PER_YEAR / 2 {
                world.advance_day();
            }
            let campaign = world.campaign().unwrap();
            for mind in &campaign.psyche.minds {
                let counts = counts_agree(mind, &format!("seed {seed}, half year {half}"));
                found = [found[0] + counts[0], found[1] + counts[1]];
                for memory in mind.memories.iter() {
                    assert_eq!(memory.kind, campaign.events[memory.event].kind);
                    settled += u32::from(memory.weight >= 150 && memory.settled);
                }
            }
        }
        assert!(found[0] > 0 && found[1] > 0 && settled > 0, "seed {seed}");
    }
}

/// A long life marks people many times. Past six for life, the lightest that did not mark them as a
/// child is a memory like any other: there is always room for what comes next.
#[test]
fn a_full_life_keeps_room_for_what_comes_next() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 4);
    let (person, child, other) = (people[0], people[1], people[2]);
    let old = tell(&mut world, EventKind::Weather, 0, &[]);
    let as_child = |weight: u8| Memory {
        young: true,
        ..memory(old, weight, true)
    };
    for someone in [person, child] {
        aged(&mut world, someone, 30);
    }
    // Six for life, the lightest of when they were a child, and six that are not.
    let mut kept: Vec<Memory> = (0..5).map(|i| memory(old, 130 + i, true)).collect();
    kept.push(as_child(100));
    kept.extend((0..6).map(|i| memory(old, 60 + i, false)));
    campaign(&mut world).psyche.minds[person].memories = kept.into();
    // Whoever had a childhood of nothing else keeps it whole.
    campaign(&mut world).psyche.minds[child].memories = vec![as_child(100); 12].into();
    for someone in [person, child] {
        tell(&mut world, EventKind::Marriage, 0, &[someone, other]);
        day_ends(&mut world);
        campaign(&mut world).day += 1;
    }
    let memories = &mind(&world, person).memories;
    assert_eq!(memories.len(), 12);
    let wed = |memory: &&Memory| memory.kind == EventKind::Marriage;
    assert!(memories.iter().find(wed).unwrap().formative);
    let lasting = |mind: &Mind| mind.memories.iter().filter(|m| m.formative).count();
    assert_eq!(lasting(mind(&world, person)), 6);
    // What gave way is still remembered, and will fade: not the child's, though it is the lightest.
    let of = |weight: u8| memories.iter().find(|m| m.weight == weight).unwrap();
    assert!(!of(130).formative && of(100).formative);
    assert_eq!(lasting(mind(&world, child)), 12);
    // Nothing of it was kept, and it bent them all the same, as much as it did the other.
    assert!(mind(&world, child).memories.iter().all(|m| m.event == old));
    let trust = |person| is(&world, person, Disposition::Trust);
    assert!(trust(child) > 128);
    assert_eq!(trust(child), trust(person));
}
