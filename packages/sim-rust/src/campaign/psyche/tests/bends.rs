//! What a memory does to the character of whoever forms it.
use super::*;

/// Someone of thirty, whose character keeps 78 % of a blow.
fn adult(world: &mut World) -> usize {
    let person = neighbours(world, 0, 1)[0];
    aged(world, person, 30);
    person
}

fn falls(world: &mut World, person: usize) {
    let fall = tell(world, EventKind::Career, 0, &[person]);
    campaign(world).psyche_tone(fall, -1);
    day_ends(world);
}

/// What has changed in someone who started at 128 in everything.
fn moved(world: &World, person: usize) -> Vec<(Disposition, i32)> {
    Disposition::ALL
        .into_iter()
        .map(|disposition| (disposition, i32::from(is(world, person, disposition)) - 128))
        .filter(|&(_, moved)| moved != 0)
        .collect()
}

#[test]
fn the_same_shame_breaks_one_and_drives_another() {
    let after = |pride| {
        let mut world = island(1_100);
        let person = adult(&mut world);
        make(&mut world, person, Disposition::Pride, pride);
        falls(&mut world, person);
        assert_eq!(feels(&world, person, Feeling::Shame), 120);
        [Disposition::SelfEsteem, Disposition::Ambition].map(|side| is(&world, person, side))
    };
    // Shame of 120 at 78 %: 7 of self-esteem, or 4 and as much ambition.
    assert_eq!(after(90), [121, 128]);
    assert_eq!(after(159), [121, 128]);
    assert_eq!(after(160), [124, 132]);
    assert_eq!(after(200), [124, 132]);
}

#[test]
fn a_hungry_child_changes_more_than_a_hungry_adult() {
    let after = |years| {
        let mut world = island(1_100);
        let person = neighbours(&world, 0, 1)[0];
        aged(&mut world, person, years);
        // Laid at nobody's door.
        make(&mut world, person, Disposition::Resilience, 255);
        tell(&mut world, EventKind::Hunger, 0, &[person]);
        day_ends(&mut world);
        [
            Disposition::Trust,
            Disposition::Discipline,
            Disposition::Courage,
        ]
        .map(|side| is(&world, person, side))
    };
    // 90 of fear: at eight the character keeps 150 %, at thirty 78 %.
    assert_eq!(after(8), [123, 131, 117]);
    assert_eq!(after(30), [128, 128, 122]);
}

#[test]
fn whom_they_blame_decides_what_changes() {
    // A death laid at nobody's door hardens.
    let mut world = island(1_100);
    let dead = neighbours(&world, 0, 1)[0];
    let widow = housemate(&world, dead);
    aged(&mut world, widow, 30);
    dies(&mut world, dead, DeathCause::OldAge, None);
    day_ends(&mut world);
    assert_eq!(moved(&world, widow), [(Disposition::Resilience, 20)]);
    // Hunger laid at the ruler's costs trust.
    let mut world = island(1_100);
    let person = adult(&mut world);
    let ruler = neighbours(&world, 0, 2)[1];
    seat(&mut world, 0, ruler);
    make(&mut world, person, Disposition::Trust, 100);
    tell(&mut world, EventKind::Hunger, 0, &[person]);
    day_ends(&mut world);
    // From 100, and 4 less of each.
    assert_eq!(
        moved(&world, person),
        [(Disposition::Trust, -32), (Disposition::Belonging, -4)]
    );
}

/// The third of a kind is survived, and gives courage back.
#[test]
fn whoever_has_come_through_three_is_the_braver() {
    let mut world = island(1_100);
    let person = adult(&mut world);
    campaign(&mut world).lives[person].traits[4] = 100;
    let mut courage = Vec::new();
    for _ in 0..3 {
        // Each time long after the last one: nothing of it is left.
        campaign(&mut world).psyche.minds[person].memories.clear();
        tell(&mut world, EventKind::Hunger, 0, &[person]);
        day_ends(&mut world);
        courage.push(is(&world, person, Disposition::Courage));
    }
    assert_eq!(courage, [120, 113, 141]);
}

#[test]
fn a_marked_change_is_told_once_on_each_side() {
    for (female, down, up) in [
        (true, "más insegura", "más segura de sí"),
        (false, "más inseguro", "más seguro de sí"),
    ] {
        let mut world = island(1_100);
        let person = adult(&mut world);
        world.people[person].female = female;
        // Their own doing, for better or worse.
        make(&mut world, person, Disposition::Resilience, 0);
        campaign(&mut world).psyche.minds[person].born[Disposition::Resilience as usize] = 0;
        let told = |world: &World| -> Vec<(Option<usize>, String)> {
            let campaign = world.campaign().unwrap();
            let told = campaign.events().filter(|e| e.kind == EventKind::Feeling);
            told.map(|event| {
                assert_eq!(event.actors, [person]);
                assert_eq!(event.town, Some(0));
                (event.cause, event.text.clone())
            })
            .collect()
        };
        let again = |world: &mut World, level: u8, tone: i8| {
            make(world, person, Disposition::SelfEsteem, level);
            campaign(world).psyche.minds[person].memories.clear();
            campaign(world).psyche.minds[person].habits.fill(0);
            let event = tell(world, EventKind::Career, 0, &[person]);
            campaign(world).psyche_tone(event, tone);
            day_ends(world);
            event
        };
        again(&mut world, 128, -1);
        assert!(told(&world).is_empty(), "seven are not forty");
        let fall = again(&mut world, 90, -1);
        let rise = again(&mut world, 166, 1);
        again(&mut world, 90, -1);
        let name = world.people[person].name(person);
        let expected = [(fall, down), (rise, up)]
            .map(|(event, word)| (Some(event), format!("{name} se ha vuelto {word}.")));
        assert_eq!(told(&world), expected);
        let campaign = world.campaign().unwrap();
        assert_eq!(campaign.psyche.seen, campaign.events.len());
        assert!(campaign.lives[person].history.len() > 2);
    }
}

/// Judging a day and beginning a week, with all they move, take no roll from any stream.
#[test]
fn a_day_of_judgements_rolls_no_dice() {
    let mut world = island(1_100);
    for _ in 0..30 {
        world.advance_day();
    }
    let people = neighbours(&world, 0, 3);
    tell(&mut world, EventKind::Hunger, 0, &people[..1]);
    dies(&mut world, people[1], DeathCause::Hunger, None);
    let before = world.rng.export_states();
    assert!(!before.is_empty());
    day_ends(&mut world);
    assert!(!mind(&world, people[0]).memories.is_empty());
    super::stress::carry(&mut world, people[0], 1_000);
    super::stress::week(&mut world, people[0]);
    assert!(mind(&world, people[0]).crisis.is_some());
    assert_eq!(world.rng.export_states(), before);
}
