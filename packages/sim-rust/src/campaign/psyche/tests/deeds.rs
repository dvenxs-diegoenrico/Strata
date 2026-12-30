//! Achievements: one's own rise, the seat of a town, a workshop, and being chosen over others.
use super::view::lines;
use super::*;

/// What someone of thirty feels and remembers of an event of theirs.
fn kept(world: &mut World, person: usize, event: usize, tone: i8) -> (u8, u8) {
    aged(world, person, 30);
    campaign(world).psyche_tone(event, tone);
    day_ends(world);
    let memory = &mind(world, person).memories;
    (feels(world, person, Feeling::Joy), memory[0].weight)
}

fn rises(rank: u8) -> (u8, u8) {
    let mut world = island(1_100);
    let person = neighbours(&world, 0, 1)[0];
    let job = Job {
        track: 1,
        rank,
        skill: 500,
        since: 0,
    };
    campaign(&mut world).jobs.insert(person, job);
    let rise = tell(&mut world, EventKind::Career, 0, &[person]);
    kept(&mut world, person, rise, 1)
}

#[test]
fn a_rise_weighs_more_the_higher_it_is() {
    let all: Vec<_> = (2..=6).map(rises).collect();
    assert_eq!(all[0].0, 110, "the first step is no more joy than it was");
    assert!(all[0].1 > all[0].0, "and is remembered better");
    let more = |pair: &[(u8, u8)]| pair[0].0 < pair[1].0 && pair[0].1 < pair[1].1;
    assert!(all.windows(2).all(more), "{all:?}");
}

/// Mastery is not one rise more: it is its own memory, beside that of the first.
#[test]
fn mastery_is_remembered_apart() {
    let mut world = island(1_100);
    let person = neighbours(&world, 0, 1)[0];
    aged(&mut world, person, 30);
    for rank in [2, 3, 6] {
        let job = Job {
            track: 1,
            rank,
            skill: 500,
            since: 0,
        };
        campaign(&mut world).jobs.insert(person, job);
        let rise = tell(&mut world, EventKind::Career, 0, &[person]);
        campaign(&mut world).psyche_tone(rise, 1);
        day_ends(&mut world);
    }
    let memories = &mind(&world, person).memories;
    assert_eq!(memories.len(), 2);
    assert!(memories[1].weight > memories[0].weight);
}

/// The seat of a town moves whoever takes it as much as mastery, and their rivals to envy.
#[test]
fn taking_the_seat_of_a_town_is_among_the_greatest() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    let (ruler, rival) = (people[0], people[1]);
    aged(&mut world, ruler, 30);
    campaign(&mut world).lives[rival].opinions = vec![(ruler, -60)];
    with(&mut world, |campaign, world| {
        campaign.install(world, 0, ruler, 500, "", None);
    });
    day_ends(&mut world);
    let memory = &mind(&world, ruler).memories[0];
    assert!(memory.weight >= rises(5).1, "{}", memory.weight);
    assert!(feels(&world, rival, Feeling::Envy) > 0);
    let said = &lines(&world, ruler)[0];
    assert!(
        said.contains("alegría") && said.contains("por su cargo"),
        "{said}"
    );
}

#[test]
fn a_workshop_and_a_post_are_theirs_to_be_glad_of() {
    for (kind, others) in [(EventKind::Goods, 0), (EventKind::Politics, 1)] {
        let mut world = island(1_100);
        let people = neighbours(&world, 0, 3);
        let event = tell(&mut world, kind, 0, &people[..1 + others]);
        let (joy, weight) = kept(&mut world, people[0], event, 1);
        assert!(joy >= 60 && weight >= joy, "{kind:?}: {joy} {weight}");
        assert_eq!(feels(&world, people[2], Feeling::Joy), 0);
        // What is told of the town without a tone is nobody's achievement.
        let mut world = island(1_100);
        tell(&mut world, kind, 0, &people[..1]);
        day_ends(&mut world);
        assert_eq!(mind(&world, people[0]).feelings, [0; 10]);
    }
}

/// The rise of whoever was chosen comes from the event that tells who was passed over.
#[test]
fn being_chosen_over_another_is_worth_more() {
    let rise = |chosen: bool| {
        let mut world = island(1_100);
        let people = neighbours(&world, 0, 3);
        let passed = tell(&mut world, EventKind::Career, 0, &people[1..]);
        campaign(&mut world).psyche_tone(passed, -2);
        let cause = chosen.then_some(passed);
        let rise = campaign(&mut world).event_add(
            EventKind::Career,
            Some(0),
            &people[..1],
            cause,
            String::new(),
        );
        kept(&mut world, people[0], rise, 1)
    };
    let (plain, chosen) = (rise(false), rise(true));
    assert!(chosen.0 > plain.0 && chosen.1 > plain.1);
}
