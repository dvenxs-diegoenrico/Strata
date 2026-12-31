//! Moments (`data/people/moments.json`, option `choices`): the decisions a followed life is asked
//! about, and that everyone else takes alone.
use strata_sim::campaign::{CampaignOptions, Concern, Difficulty, EventKind, MomentKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const KINDS: [MomentKind; 2] = [MomentKind::Temptation, MomentKind::Match];

fn game(seed: u32) -> World {
    let options = CampaignOptions {
        choices: true,
        // The two kinds of `choices` alone: `decisions.rs` lives with all of them.
        surprises: false,
        promotions: false,
        childhood: false,
        childhood_surprises: false,
        deals: false,
        customs: false,
        ..CampaignOptions::GAME
    };
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

/// A young adult of the first town, followed from the first day.
fn follow_young(world: &mut World) -> usize {
    let id = world
        .residents(0)
        .find(|&id| (18..25).contains(&world.person(id).age(0)))
        .unwrap();
    world.follow(id).unwrap();
    id
}

/// Follows someone else when the followed life ended.
fn keep_following(world: &mut World, id: usize) -> usize {
    if world.alive(id) {
        return id;
    }
    let month = world.month();
    let next = world
        .residents(0)
        .find(|&id| (18..25).contains(&world.person(id).age(month)))
        .unwrap();
    world.follow(next).unwrap();
    next
}

/// Lives on until a moment with `label` among its options waits. Few are ever tempted, so it tries
/// one island after another.
fn until_asked(label: &str) -> (World, usize) {
    for seed in 1..=8 {
        let mut world = game(seed);
        let mut id = follow_young(&mut world);
        for _ in 0..40 * DAYS {
            id = keep_following(&mut world, id);
            let card = world.moment(id);
            if card.is_some_and(|card| card.options.iter().any(|option| option.label == label)) {
                return (world, id);
            }
            world.advance_day();
        }
    }
    panic!("never asked");
}

fn texts(world: &World) -> Vec<String> {
    let events = world.campaign().unwrap().events();
    events.map(|event| event.text.clone()).collect()
}

#[test]
fn with_every_kind_delegated_history_is_the_same_as_without_a_seat() {
    for seed in 1..=4 {
        let (mut seat, mut none) = (game(seed), game(seed));
        let id = follow_young(&mut seat);
        for kind in KINDS.into_iter().chain([MomentKind::Visit]) {
            seat.delegate(id, kind, true).unwrap();
        }
        for _ in 0..10 * DAYS {
            seat.advance_day();
            none.advance_day();
            assert!(seat.moment(id).is_none());
        }
        assert_eq!(replay::state_digest(&seat), replay::state_digest(&none));
        assert_eq!(texts(&seat), texts(&none), "seed {seed}");
    }
}

#[test]
fn the_player_is_tempted_as_often_as_anyone() {
    let mut asked = 0;
    for seed in 1..=4 {
        let (mut held, mut alone) = (game(seed), game(seed));
        let id = follow_young(&mut held);
        follow_young(&mut alone);
        alone.delegate(id, MomentKind::Temptation, true).unwrap();
        // Matches, visits and how a workshop is run are left to character, so nothing else tells the
        // two worlds apart (with the catch owned, the life followed on island 4 comes to run the oven).
        for world in [&mut held, &mut alone] {
            for kind in [MomentKind::Match, MomentKind::Visit, MomentKind::Shop] {
                world.delegate(id, kind, true).unwrap();
            }
        }
        for day in 0..60 * DAYS {
            if !held.alive(id) {
                break;
            }
            held.advance_day();
            alone.advance_day();
            let totals = |world: &World| world.campaign().unwrap().choice_totals().temptations;
            assert_eq!(totals(&held), totals(&alone), "seed {seed}, day {day}");
            if totals(&held) == 0 {
                assert!(held.moment(id).is_none());
                continue;
            }
            // What tempted them can be gone by the end of that same day, and then nothing is asked.
            if held.moment(id).is_none() {
                let gone = held.answer(id, None);
                assert_eq!(gone, Err("La ocasión ya pasó."), "seed {seed}, day {day}");
            }
            asked += 1;
            break;
        }
    }
    assert!(asked >= 2, "too few lives were ever tempted: {asked}");
}

#[test]
fn a_waiting_moment_survives_a_save() {
    let (world, id) = until_asked("Llevártelo");
    assert!(world.waiting());
    let back = replay::restore(&replay::encode(&world)).unwrap();
    assert_eq!(back.moment(id), world.moment(id));
    assert!(back.moment(id).is_some());
}

#[test]
fn an_answer_to_nothing_is_refused() {
    let mut world = game(2);
    let id = follow_young(&mut world);
    let before = replay::encode(&world);
    assert!(world.answer(id, Some(0)).is_err());
    assert!(world.answer(id, None).is_err());
    assert!(world.answer(id + 1, None).is_err());
    assert!(world.answer(usize::MAX, None).is_err());
    assert!(world.delegate(id + 1, MomentKind::Match, true).is_err());
    assert!(world.delegate(id, MomentKind::Match, false).is_err());
    assert_eq!(replay::encode(&world), before);

    let (mut world, id) = until_asked("Llevártelo");
    let before = replay::encode(&world);
    assert!(world.answer(id, Some(3)).is_err(), "no fourth option");
    assert_eq!(replay::encode(&world), before);
    world.answer(id, Some(1)).unwrap();
    assert!(world.moment(id).is_none());
    assert!(world.answer(id, Some(1)).is_err(), "answered twice");
}

#[test]
fn delegating_answers_what_waits() {
    let (mut world, id) = until_asked("Llevártelo");
    world.delegate(id, MomentKind::Temptation, true).unwrap();
    assert!(world.moment(id).is_none());
    let back = replay::restore(&replay::encode(&world)).unwrap();
    assert_eq!(replay::state_digest(&back), replay::state_digest(&world));
}

#[test]
fn without_the_layer_nobody_is_asked() {
    let without = CampaignOptions {
        choices: false,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(2, 1_100, Difficulty::Gentle, without);
    let id = follow_young(&mut world);
    assert!(world.delegate(id, MomentKind::Match, true).is_err());
    for _ in 0..3 * DAYS {
        world.advance_day();
        assert!(!world.waiting());
    }
}

#[test]
fn coin_is_conserved_and_answers_replay() {
    for seed in [1, 2] {
        let mut world = game(seed);
        let mut id = follow_young(&mut world);
        let coins = world.campaign().unwrap().total_coins();
        let mut answers = 0;
        for day in 0..10 * DAYS {
            id = keep_following(&mut world, id);
            if world.moment(id).is_some() {
                let answer = [Some(0), Some(1), Some(2), None][answers % 4];
                if let Err(why) = world.answer(id, answer) {
                    // What a home cannot pay is refused, and only that: then character answers.
                    assert_eq!(why, "En casa no alcanza el dinero.");
                    world.answer(id, None).unwrap();
                }
                answers += 1;
                assert_eq!(world.campaign().unwrap().total_coins(), coins);
            }
            world.advance_day();
            if day % 28 == 0 {
                assert_eq!(world.campaign().unwrap().total_coins(), coins, "day {day}");
            }
        }
        let back = replay::restore(&replay::encode(&world)).unwrap();
        assert_eq!(replay::state_digest(&back), replay::state_digest(&world));
        assert_eq!(texts(&back), texts(&world));
        let choices = world.campaign().unwrap().events();
        let choices = choices.filter(|event| event.kind == EventKind::Choice);
        assert!(choices.count() > 0, "residents warn, wait or refuse too");
    }
}

#[test]
fn the_player_is_asked_before_marrying() {
    let (mut world, id) = until_asked("Casarse");
    assert!(world.person(id).partner.is_none());
    let marriages = |world: &World| {
        let events = world.campaign().unwrap().events();
        events
            .filter(|event| event.kind == EventKind::Marriage && event.actors.contains(&id))
            .count()
    };
    assert_eq!(marriages(&world), 0);
    world.answer(id, Some(0)).unwrap();
    assert_eq!(marriages(&world), 1);
    let partner = world.person(id).partner.unwrap();
    let campaign = world.campaign().unwrap();
    let home = |id: usize| campaign.life(id).unwrap().household;
    assert_eq!(home(id), home(partner));
}

#[test]
fn waiting_gives_six_months_of_peace() {
    let (mut world, id) = until_asked("Casarse");
    world.answer(id, Some(1)).unwrap();
    for _ in 0..DAYS / 2 - 1 {
        world.advance_day();
        assert!(world.person(id).partner.is_none());
        let card = world.moment(id);
        assert!(card.is_none_or(|card| card.options[0].label != "Casarse"));
    }
}

#[test]
fn a_refused_match_does_not_come_back() {
    let mut most = 0;
    for seed in 1..=4 {
        let mut world = game(seed);
        let id = follow_young(&mut world);
        let mut refused = Vec::new();
        for _ in 0..20 * DAYS {
            if !world.alive(id) {
                break;
            }
            // Every card of the day is answered (the temptation is let go), also when two come at
            // once. Left waiting, a match is settled by character, and the person marries.
            while let Some(card) = world.moment(id) {
                if card.options[0].label != "Casarse" {
                    // What the home cannot pay for is left, and the next answer given.
                    let mut free = (1..card.options.len()).chain([0]);
                    let answer = free.find(|&at| card.options[at].blocked.is_none());
                    world.answer(id, answer).unwrap();
                    continue;
                }
                let who = card.situation.split(',').next().unwrap().to_owned();
                assert!(!refused.contains(&who), "{who} again");
                refused.push(who);
                world.answer(id, Some(2)).unwrap();
            }
            world.advance_day();
        }
        assert!(world.person(id).partner.is_none());
        most = most.max(refused.len());
    }
    assert!(most >= 2, "nobody was asked twice");
}

/// Whoever draws a card asks what it is about: the person it names, and nothing the card keeps.
#[test]
fn what_a_card_is_about_is_whom_it_names() {
    for label in ["Avisar", "Casarse"] {
        let (world, id) = until_asked(label);
        let about = world.concern(id).expect("a card waits");
        let other = match about {
            Concern::Temptation { owner } => owner,
            Concern::Match { other } => other,
            _ => panic!("{label} is about {about:?}"),
        };
        assert!(other != id && world.alive(other));
        let card = world.moment(id).unwrap();
        let name = world.person(other).name(other);
        let words = card.options.iter().map(|option| option.cost.as_str());
        let told: Vec<&str> = words.chain([card.situation.as_str()]).collect();
        assert!(told.iter().any(|text| text.contains(&name)), "{told:?}");
    }
    let calm = game(3);
    let nobody = calm.residents(0).find(|&id| calm.card(id).is_none());
    assert_eq!(calm.concern(nobody.unwrap()), None);
}
