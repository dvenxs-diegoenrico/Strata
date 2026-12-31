//! The five surprises of childhood (option `childhood_surprises`) in whole games: what they need,
//! what a save keeps, and that they are the same for a child nobody follows.
use strata_sim::campaign::{CampaignOptions, Difficulty, MomentKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions {
    choices: true,
    childhood: true,
    childhood_surprises: true,
    // Its childhoods were found before these joined the game.
    surprises: false,
    promotions: false,
    ..CampaignOptions::GAME
};

fn game(seed: u32, options: CampaignOptions) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

fn child(world: &World) -> usize {
    let mut lives = (0..world.town_count()).flat_map(|town| world.residents(town));
    lives
        .find(|&id| world.person(id).age(world.month()) == 5)
        .unwrap()
}

#[test]
fn it_needs_childhood_and_every_new_game_has_it() {
    let on = |options| {
        let world = game(1, options);
        world.campaign().unwrap().childhood_surprises_enabled()
    };
    assert!(on(ON));
    assert!(!on(CampaignOptions {
        childhood: false,
        ..ON
    }));
    assert!(on(CampaignOptions::GAME));
}

#[test]
fn leaving_each_kind_to_character_is_saved() {
    let mut world = game(3, ON);
    let id = child(&world);
    world.follow(id).unwrap();
    for kind in MomentKind::YOUNG {
        world.delegate(id, kind, true).unwrap();
        assert!(world.delegate(id, kind, true).is_err(), "twice");
    }
    world.delegate(id, MomentKind::Dare, false).unwrap();
    let bytes = replay::encode(&world);
    let restored = replay::restore(&bytes).unwrap();
    for kind in MomentKind::YOUNG {
        let left = kind != MomentKind::Dare;
        assert_eq!(world.campaign().unwrap().delegated(kind), left, "{kind:?}");
        assert_eq!(restored.campaign().unwrap().delegated(kind), left);
    }
    assert_eq!(replay::encode(&restored), bytes);
}

#[test]
fn a_game_without_the_layer_refuses_its_kinds() {
    let mut world = game(
        3,
        CampaignOptions {
            childhood_surprises: false,
            surprises: true,
            ..ON
        },
    );
    let id = child(&world);
    world.follow(id).unwrap();
    for kind in MomentKind::YOUNG {
        let refused = world.delegate(id, kind, true);
        assert_eq!(refused, Err("Esta partida no tiene esa decisión."));
    }
}

/// The youngest from five on: some days nobody on the island is exactly five.
fn next_child(world: &World) -> usize {
    let lives = (0..world.town_count()).flat_map(|town| world.residents(town));
    let ages = lives.map(|id| (world.person(id).age(world.month()), id));
    let (_, id) = ages
        .filter(|(age, _)| (5..15).contains(age))
        .min_by_key(|(age, _)| *age)
        .unwrap();
    id
}

/// Follows a child of five after another for `years`, answering in turn; counts the questions.
fn answer_everything(seed: u32, years: u32) -> [u32; MomentKind::YOUNG.len()] {
    let mut world = game(seed, ON);
    let coins = world.campaign().unwrap().total_coins();
    let mut id = child(&world);
    world.follow(id).unwrap();
    let (mut asked, mut answers) = ([0; MomentKind::YOUNG.len()], 0);
    for _ in 0..years * DAYS {
        if !world.alive(id) || world.person(id).age(world.month()) > 15 {
            id = next_child(&world);
            world.follow(id).unwrap();
        }
        while let Some(card) = world.moment(id) {
            let kind = world.moment_kind(id).unwrap();
            assert!(!card.situation.contains('{'), "{}", card.situation);
            for option in &card.options {
                assert!(!option.cost.contains('{'), "{}", option.cost);
            }
            if let Some(place) = MomentKind::YOUNG.iter().position(|&young| young == kind) {
                asked[place] += 1;
            }
            let mut turn = (0..card.options.len()).cycle().skip(answers % 3);
            let option = turn.find(|&option| card.options[option].blocked.is_none());
            world.answer(id, option).unwrap();
            answers += 1;
        }
        world.advance_day();
    }
    let (restored, fidelity) = replay::restore_checked(&replay::encode(&world)).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    let campaign = restored.campaign().unwrap();
    assert_eq!(campaign.total_coins(), coins);
    assert!(campaign.childhood_surprises_enabled());
    assert_eq!(
        campaign.young_totals(),
        world.campaign().unwrap().young_totals()
    );
    asked
}

#[test]
fn childhoods_asked_about_everything_replay_and_keep_the_coin() {
    let lived = [1, 2, 3, 4, 5, 6, 7, 8]
        .map(|seed| std::thread::spawn(move || answer_everything(seed, 12)));
    let mut asked = [0; MomentKind::YOUNG.len()];
    for island in lived {
        for (sum, one) in asked.iter_mut().zip(island.join().unwrap()) {
            *sum += one;
        }
    }
    // A friend's family leaves too rarely to be sure of one.
    assert!(asked[..4].iter().all(|&asked| asked > 0), "{asked:?}");
}

#[test]
fn left_to_character_a_childhood_is_the_same_as_without_a_seat() {
    let lived = [1, 2].map(|seed| {
        std::thread::spawn(move || {
            let (mut seat, mut none) = (game(seed, ON), game(seed, ON));
            let id = child(&seat);
            seat.follow(id).unwrap();
            // Everything this game may ask: a list of its own missed the visits, which come to a child too.
            let kinds = seat.campaign().unwrap().moment_kinds();
            for kind in kinds.into_iter().chain(MomentKind::YOUNG) {
                seat.delegate(id, kind, true).unwrap();
            }
            for _ in 0..10 * DAYS {
                seat.advance_day();
                none.advance_day();
                assert_eq!(seat.moment_kind(id), None);
            }
            assert_eq!(replay::state_digest(&seat), replay::state_digest(&none));
            let totals = seat.campaign().unwrap().choice_totals();
            totals.asked[MomentKind::SickParent as usize..]
                .iter()
                .sum::<u32>()
        })
    });
    let came = lived.map(|island| island.join().unwrap());
    assert!(came.iter().sum::<u32>() > 0, "{came:?}");
}
