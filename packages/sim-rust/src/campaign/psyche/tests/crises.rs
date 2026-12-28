//! What breaks people, each in their own way, and what is left afterwards.
use super::stress::{carry, feel, week};
use super::*;

/// Someone of thirty who has lost one of their own and can carry no more.
fn broken(world: &mut World, sides: &[(Disposition, u8)], blame: Blame) -> (usize, usize) {
    let person = neighbours(world, 0, 1)[0];
    aged(world, person, 30);
    for &(side, level) in sides {
        make(world, person, side, level);
    }
    let mut remember = |feeling, weight, blame| {
        let event = tell(world, EventKind::Death, 0, &[]);
        let mind = &mut campaign(world).psyche.minds[person];
        mind.memories.push(Memory {
            event,
            day: 0,
            feeling,
            weight,
            blame,
            formative: false,
            kind: EventKind::Death,
            reopened: None,
        });
        mind.tally();
        event
    };
    remember(Feeling::Fear, 90, Blame::Nobody);
    let worst = remember(Feeling::Grief, 140, blame);
    // A happy day weighs more, and breaks nobody.
    remember(Feeling::Joy, 200, Blame::God);
    carry(world, person, 1_000);
    (person, worst)
}

fn crisis(world: &World, person: usize) -> Option<(Crisis, &Event)> {
    let campaign = world.campaign().unwrap();
    let (crisis, event) = mind(world, person).crisis?;
    Some((crisis, &campaign.events[event]))
}

#[test]
fn the_devout_doubter_loses_faith_and_the_proud_swears() {
    use Disposition::*;
    // [disposition, before, after]
    type Left = [(Disposition, u8)];
    let cases: [(Crisis, &Left, Blame, &Left, &str); 5] = [
        (
            Crisis::LossOfFaith,
            &[(Devotion, 150), (Doubt, 150)],
            Blame::God,
            &[(Devotion, 90), (Doubt, 190)],
            "perdió la fe.",
        ),
        (
            Crisis::TurnToGod,
            &[(Devotion, 150), (Doubt, 150)],
            Blame::Nobody,
            &[(Devotion, 200), (Doubt, 130)],
            "se volvió hacia Dios.",
        ),
        (
            Crisis::SecondWind,
            &[(Resilience, 170), (Discipline, 200)],
            Blame::God,
            &[(Resilience, 185), (Courage, 138)],
            "salió más fuerte.",
        ),
        (
            Crisis::Collapse,
            &[(Resilience, 169), (Discipline, 200)],
            Blame::God,
            &[(SelfEsteem, 113), (Resilience, 169)],
            "se vino abajo.",
        ),
        (
            // Devout enough to turn to God, but they bury themselves in work.
            Crisis::Collapse,
            &[
                (Devotion, 110),
                (Discipline, 111),
                (Belonging, 200),
                (Pride, 149),
            ],
            Blame::God,
            &[(SelfEsteem, 113), (Devotion, 110)],
            "se vino abajo.",
        ),
    ];
    for (expected, sides, blame, left, text) in cases {
        let mut world = island(1_100);
        let (person, worst) = broken(&mut world, sides, blame);
        week(&mut world, person);
        let (kind, event) = crisis(&world, person).expect("a crisis");
        assert_eq!(kind, expected);
        assert_eq!(event.kind, EventKind::Feeling);
        assert_eq!(event.cause, Some(worst));
        assert_eq!(&*event.actors, &[person][..]);
        assert_eq!(
            event.text,
            format!("{} {text}", world.people[person].name(person))
        );
        for &(side, level) in left {
            assert_eq!(is(&world, person, side), level, "{expected:?} {side:?}");
        }
        // 992 when they broke; whoever comes out stronger leaves it all behind.
        let stress = if kind == Crisis::SecondWind { 0 } else { 496 };
        assert_eq!(mind(&world, person).stress, stress);
    }
}

#[test]
fn the_proud_swear_to_whoever_they_blame() {
    use Disposition::*;
    for (pride, alive, before, expected) in [
        (150, true, None, Crisis::Vow),
        (150, true, Some(100), Crisis::Vow),
        (149, true, None, Crisis::Collapse),
        (150, false, None, Crisis::Collapse),
    ] {
        let mut world = island(1_100);
        let foe = neighbours(&world, 0, 2)[1];
        let sides = [(Pride, pride), (Discipline, 200)];
        let (person, worst) = broken(&mut world, &sides, Blame::Person(foe));
        campaign(&mut world).lives[person].opinions =
            before.map(|now| (foe, now)).into_iter().collect();
        if !alive {
            world.people[foe].died = Some(0);
        }
        week(&mut world, person);
        let (kind, event) = crisis(&world, person).expect("a crisis");
        assert_eq!(kind, expected, "{pride} {alive}");
        assert_eq!(event.cause, Some(worst));
        let grudge = mind(&world, person)
            .memories
            .iter()
            .find(|memory| memory.event == worst)
            .unwrap();
        assert_eq!(grudge.formative, kind == Crisis::Vow);
        if kind == Crisis::Vow {
            let [name, other] = [person, foe].map(|id| world.people[id].name(id));
            assert_eq!(event.text, format!("{name} juró no perdonar a {other}."));
            assert_eq!(&*event.actors, &[person, foe][..]);
            let campaign = world.campaign().unwrap();
            assert_eq!(campaign.opinion(person, foe), Some(-100));
            assert_eq!(campaign.opinion_reason(person, foe), Some(worst));
        }
    }
}

/// 500 and twice the resilience, and a sorrow to name: without one nobody breaks.
#[test]
fn each_breaks_at_their_own_point() {
    let breaks = |resilience, stress: u16, remembers: bool| {
        let mut world = island(1_100);
        let sides = [(Disposition::Resilience, resilience)];
        let (person, _) = broken(&mut world, &sides, Blame::Nobody);
        // A week without news takes 8.
        carry(&mut world, person, stress + 8);
        if !remembers {
            campaign(&mut world).psyche.minds[person]
                .memories
                .retain(|memory| memory.feeling == Feeling::Joy);
        }
        week(&mut world, person);
        crisis(&world, person).is_some()
    };
    assert!(breaks(128, 756, true) && !breaks(128, 755, true));
    assert!(breaks(60, 620, true) && !breaks(60, 619, true));
    assert!(!breaks(128, 900, false));
}

#[test]
fn a_collapse_is_twelve_weeks_of_rest() {
    let mut world = island(1_100);
    let (person, _) = broken(&mut world, &[(Disposition::Discipline, 200)], Blame::Nobody);
    // Even for someone who always does the second best thing (quirk 10).
    campaign(&mut world).lives[person].quirks = [Some(10), None, None];
    world.living = vec![person];
    let mut done = Vec::new();
    for _ in 0..40 {
        let offset = world.campaign().unwrap().lives[person].offset;
        campaign(&mut world).day = 7 * (done.len() as u32 + 1) + offset;
        with(&mut world, |campaign, world| campaign.make_decisions(world));
        done.push(world.campaign().unwrap().lives[person].activity);
    }
    assert_eq!(crisis(&world, person).unwrap().0, Crisis::Collapse);
    assert_eq!(done[..12], [Activity::Rest; 12]);
    assert!(done[12..]
        .iter()
        .any(|&activity| activity != Activity::Rest));
}

#[test]
fn one_crisis_then_two_quiet_years() {
    let mut world = island(1_100);
    let (person, _) = broken(&mut world, &[(Disposition::Discipline, 200)], Blame::Nobody);
    let mut days = Vec::new();
    for _ in 0..3 * 2 * 48 {
        campaign(&mut world).day += DAYS_PER_WEEK;
        carry(&mut world, person, 1_000);
        week(&mut world, person);
        let day = crisis(&world, person).unwrap().1.day;
        if days.last() != Some(&day) {
            days.push(day);
        }
    }
    assert_eq!(days, [7, 7 + 672, 7 + 2 * 672]);
}

/// What a crisis changed is told by the crisis: the next small thing is not said to have done it.
#[test]
fn a_crisis_is_not_told_twice() {
    let mut world = island(1_100);
    let sides = [(Disposition::Devotion, 160), (Disposition::Doubt, 160)];
    let (person, _) = broken(&mut world, &sides, Blame::God);
    campaign(&mut world).psyche.minds[person].born = mind(&world, person).character;
    week(&mut world, person);
    assert_eq!(crisis(&world, person).unwrap().0, Crisis::LossOfFaith);
    let told = world.campaign().unwrap().events.len();
    tell(&mut world, EventKind::Hunger, 0, &[person]);
    day_ends(&mut world);
    let events = &world.campaign().unwrap().events[told..];
    assert!(events.iter().all(|event| event.kind != EventKind::Feeling));
}

/// Traits and values are what a person was born with: the layer reads them and never writes them.
#[test]
fn temperament_is_never_written() {
    let mut world = World::new_seeded_campaign(9, 1_100, Difficulty::Historical, ON);
    for _ in 0..DAYS_PER_YEAR {
        world.advance_day();
    }
    let temperaments = |world: &World| -> Vec<([u8; 7], [u8; 10])> {
        let lives = world.campaign().unwrap().lives.iter();
        lives.map(|life| (life.traits, life.values)).collect()
    };
    let before = temperaments(&world);
    let people = world.living.clone();
    let mut kinds = [0; 5];
    for (i, &person) in people.iter().enumerate() {
        // Everyone lives through something of each kind, and everyone breaks.
        for entry in &rules::rules().appraisals {
            if i % 50 == 0 {
                let event = tell(
                    &mut world,
                    entry.kind,
                    0,
                    &[person, people[(i + 1) % people.len()]],
                );
                campaign(&mut world).psyche_tone(event, entry.tone);
            }
        }
    }
    day_ends(&mut world);
    for (i, &person) in people.iter().enumerate() {
        for (j, side) in Disposition::ALL.into_iter().enumerate() {
            make(&mut world, person, side, ((i * (j + 3) * 37) % 256) as u8);
        }
        feel(&mut world, person, Feeling::Anger, 200);
        carry(&mut world, person, 1_000);
        week(&mut world, person);
        if let Some((kind, _)) = crisis(&world, person) {
            kinds[kind as usize] += 1;
        }
    }
    assert!(
        kinds.iter().filter(|&&count| count > 0).count() >= 4,
        "{kinds:?}"
    );
    assert_eq!(temperaments(&world), before);
}

/// A followed life with a plan for the year, about to break. The choices layer beside this one.
fn planned_and_broken() -> (World, usize) {
    let mut world = World::new_seeded_campaign(
        5,
        1_100,
        Difficulty::Gentle,
        CampaignOptions {
            choices: true,
            ..ON
        },
    );
    campaign(&mut world).psyche.seen = world.campaign().unwrap().events.len();
    let sides = [
        (Disposition::Discipline, 200),
        (Disposition::Resilience, 128),
    ];
    let (person, _) = broken(&mut world, &sides, Blame::Nobody);
    world.follow(person).unwrap();
    // «Trabajar más»: twelve weeks, one turn in four.
    world.lean(person, 0, true).unwrap();
    world.begin_year(person).unwrap();
    (world, person)
}

/// The next weekly turn, in good health and with bread; says what they did.
fn next_turn(world: &mut World, person: usize) -> Activity {
    let campaign = campaign(world);
    let life = &mut campaign.lives[person];
    (life.hunger, life.condition) = (0, None);
    campaign.day += 1;
    while campaign.day % DAYS_PER_WEEK != campaign.lives[person].offset {
        campaign.day += 1;
    }
    with(world, |campaign, world| campaign.make_decisions(world));
    world.campaign().unwrap().lives[person].activity
}

/// As to hunger or illness: the week is lost to the plan, and made up when they are back.
#[test]
fn a_planned_week_yields_to_a_collapse() {
    let (mut world, person) = planned_and_broken();
    for turn in 0..12 {
        assert_eq!(next_turn(&mut world, person), Activity::Rest, "{turn}");
    }
    assert_eq!(crisis(&world, person).unwrap().0, Crisis::Collapse);
    // Three were lost and wait.
    for _ in 0..3 {
        assert_eq!(next_turn(&mut world, person), Activity::Work);
    }
    // The next page says where the weeks went.
    world.month += 12;
    campaign(&mut world).day = DAYS_PER_YEAR;
    with(&mut world, |campaign, world| campaign.turn_year(world));
    let told = world.year_page(person).unwrap().last_year;
    let said = "Pasaste 12 semanas de abatimiento.";
    assert!(told.iter().any(|line| line == said), "{told:?}");
}

/// The player always decides: an order stands, collapse or not.
#[test]
fn an_order_stands_in_a_collapse() {
    let (mut world, person) = planned_and_broken();
    assert_eq!(next_turn(&mut world, person), Activity::Rest);
    world.decide(person, Activity::Socialize).unwrap();
    assert_eq!(next_turn(&mut world, person), Activity::Socialize);
    assert_eq!(next_turn(&mut world, person), Activity::Rest, "the next");
}

/// A child cannot carry what breaks an adult, and does not break: from thirteen on, they may.
#[test]
fn nobody_under_thirteen_breaks() {
    for (years, breaks) in [(12, false), (13, true)] {
        let mut world = island(1_100);
        let (person, _) = broken(&mut world, &[(Disposition::Discipline, 200)], Blame::Nobody);
        aged(&mut world, person, years);
        week(&mut world, person);
        assert_eq!(crisis(&world, person).is_some(), breaks, "{years}");
        assert_eq!(
            world
                .campaign()
                .unwrap()
                .events
                .iter()
                .any(|event| event.kind == EventKind::Feeling),
            breaks
        );
    }
}
