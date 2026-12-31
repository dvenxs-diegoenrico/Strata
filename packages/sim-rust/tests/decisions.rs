//! New games ask the followed life what it does (options `choices`, `surprises`, `promotions`,
//! `childhood`, `childhood_surprises` and `deals`, on in the game since 2026-12-29), and nobody else.
use strata_sim::campaign::{CampaignOptions, Difficulty, MomentKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;

fn new_game(seed: u32) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, CampaignOptions::GAME)
}

fn adult(world: &World) -> usize {
    let mut lives = world.residents(0);
    lives.find(|&id| world.person(id).age(0) == 20).unwrap()
}

#[test]
fn all_six_are_in_the_game_and_in_all() {
    for options in [CampaignOptions::GAME, CampaignOptions::ALL] {
        assert!(options.choices && options.surprises && options.promotions);
        assert!(options.childhood && options.childhood_surprises && options.deals);
        assert!(options.psyche);
    }
}

#[test]
fn a_new_game_asks_for_its_page_and_its_moments() {
    let mut world = new_game(3);
    let mut id = adult(&world);
    world.follow(id).unwrap();
    assert!(world.waiting() && world.year_page(id).is_some());
    let (mut pages, mut moments) = (0, 0);
    for _ in 0..20 * DAYS {
        if !world.alive(id) {
            id = world.residents(0).next().unwrap();
            world.follow(id).unwrap();
        }
        while world.moment(id).is_some() {
            moments += 1;
            world.answer(id, None).unwrap();
        }
        if world.year_due(id) {
            pages += 1;
            world.begin_year(id).unwrap();
        }
        assert!(!world.waiting());
        world.advance_day();
    }
    assert!(pages >= 18, "{pages} pages");
    assert!(moments > 0);
    let (back, fidelity) = replay::restore_checked(&replay::encode(&world)).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    assert_eq!(replay::state_digest(&back), replay::state_digest(&world));
}

/// The lab, the samples of the menu and the audits follow nobody: a century there never waits.
#[test]
fn an_island_nobody_plays_never_waits() {
    let mut world = new_game(5);
    for _ in 0..30 * DAYS {
        assert!(!world.waiting());
        world.advance_day();
    }
    let totals = world.campaign().unwrap().choice_totals();
    assert_eq!(totals.asked.iter().sum::<u32>(), 0);
}

/// Whoever runs the days without looking neither hangs nor loses the question: character answers.
#[test]
fn a_question_nobody_looks_at_is_answered_by_character() {
    let mut world = new_game(3);
    let id = adult(&world);
    world.follow(id).unwrap();
    for day in 0..10 * DAYS {
        world.advance_day();
        let now = world.campaign().unwrap().day();
        assert_eq!(now, day + 1);
    }
    assert!(!world.alive(id) || world.year_due(id));
}

/// The day is judged after the answer, so a save can fall in between: it comes back to the same
/// question with nothing felt yet, and both go on alike whether it is answered or not.
#[test]
fn a_save_made_while_a_question_waits_goes_on_the_same() {
    let mut world = new_game(3);
    let id = adult(&world);
    world.follow(id).unwrap();
    for _ in 0..10 * DAYS {
        if world.moment(id).is_some() {
            break;
        }
        if world.year_due(id) {
            world.begin_year(id).unwrap();
        }
        world.advance_day();
    }
    let minds = |world: &World| {
        let campaign = world.campaign().unwrap();
        let ids = (0..).map_while(|id| campaign.mind(id).map(|mind| format!("{mind:?}")));
        ids.collect::<Vec<_>>()
    };
    assert!(world.moment(id).is_some());
    let saved = replay::encode(&world);
    for answers in [true, false] {
        let mut played = replay::restore(&saved).unwrap();
        let mut back = replay::restore(&replay::encode(&played)).unwrap();
        assert_eq!(minds(&back), minds(&world));
        let asked = minds(&played);
        for one in [&mut played, &mut back] {
            if answers {
                one.answer(id, None).unwrap();
            }
        }
        // What has happened today is felt once there is nothing more to answer.
        assert_eq!(minds(&played) != asked, answers);
        for _ in 0..28 {
            assert_eq!(minds(&back), minds(&played));
            assert_eq!(replay::state_digest(&back), replay::state_digest(&played));
            back.advance_day();
            played.advance_day();
        }
    }
}

/// Following someone and leaving everything to their character changes nothing on the island: the
/// dice are the same for everyone.
#[test]
fn with_everything_left_to_character_there_is_no_telling_who_is_followed() {
    for (seed, age) in [(1, 20), (2, 30), (3, 6), (4, 17)] {
        let (mut seat, mut none) = (new_game(seed), new_game(seed));
        let mut lives = seat.residents(0);
        let id = lives
            .find(|&id| seat.person(id).age(0) / 5 == age / 5)
            .unwrap();
        drop(lives);
        seat.follow(id).unwrap();
        let kinds = seat.campaign().unwrap().moment_kinds();
        for kind in kinds.into_iter().chain(MomentKind::YOUNG) {
            seat.delegate(id, kind, true).unwrap();
        }
        for day in 0..9 * DAYS {
            seat.advance_day();
            none.advance_day();
            assert_eq!(seat.moment_kind(id), None, "seed {seed}, day {day}");
        }
        assert_eq!(
            replay::state_digest(&seat),
            replay::state_digest(&none),
            "seed {seed}"
        );
    }
}
