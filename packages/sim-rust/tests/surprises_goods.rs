//! Surprises beside the first products (options `surprises` and `goods`): homes that leave, marry or
//! owe a levy are also homes with ovens, orders and people in the workshops.
use strata_sim::campaign::{CampaignOptions, Difficulty, MomentKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const YEAR: u32 = 336;
const YEARS: u32 = 60;
const BOTH: CampaignOptions = CampaignOptions {
    choices: true,
    surprises: true,
    promotions: true,
    goods: true,
    ..CampaignOptions::GAME
};

fn new_game(seed: u32) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, BOTH)
}

/// Follows a young adult of the island.
fn follow_young(world: &mut World) -> usize {
    let month = world.month();
    let mut lives = (0..world.town_count()).flat_map(|town| world.residents(town));
    let id = lives
        .find(|&id| (18..25).contains(&world.person(id).age(month)))
        .unwrap();
    drop(lives);
    world.follow(id).unwrap();
    id
}

/// Neighbours or workshops made bread, flour or beer for somebody.
fn sold(world: &World) -> u64 {
    let totals = world.campaign().unwrap().goods_totals();
    totals.people.iter().flatten().sum()
}

/// Everything that can be seen of the island: its homes, its people, its goods and its news, but for
/// what is told only of the followed life (who carries on its line, and what its home builds). Ids of
/// news run ahead because of those, so causes and texts are left out.
fn island(world: &World) -> impl PartialEq + std::fmt::Debug {
    let campaign = world.campaign().unwrap();
    let homes: Vec<_> = (0..)
        .map_while(|home| campaign.household(home))
        .map(|home| (home.town, home.coins, home.members.clone()))
        .collect();
    let lives: Vec<_> = world
        .people()
        .map(|(id, _)| {
            let life = campaign.life(id).unwrap();
            (life.hunger, life.activity, life.opinions.clone())
        })
        .collect();
    let own = ["continúa el linaje", " hace un horno ", " hace un molino "];
    let news: Vec<_> = campaign
        .events()
        .filter(|event| !own.iter().any(|told| event.text.contains(told)))
        .map(|event| (event.day, event.kind, event.town, event.actors.clone()))
        .collect();
    let bakers: Vec<_> = (0..world.town_count())
        .map(|town| {
            (
                campaign.goods_step(town),
                campaign.good_hands(town).to_vec(),
            )
        })
        .collect();
    (
        homes,
        lives,
        news,
        bakers,
        (campaign.goods_totals(), campaign.home_totals()),
        (campaign.shop_totals(), campaign.total_coins()),
    )
}

#[test]
fn with_everything_left_to_character_products_do_not_tell_who_is_followed() {
    let (mut seat, mut none) = (new_game(3), new_game(3));
    let mut id = follow_young(&mut seat);
    for _ in 0..YEARS * YEAR {
        if !seat.alive(id) {
            id = follow_young(&mut seat);
        }
        for kind in MomentKind::ALL {
            if !seat.campaign().unwrap().delegated(kind) {
                seat.delegate(id, kind, true).unwrap();
            }
        }
        seat.advance_day();
        none.advance_day();
        assert!(seat.moment(id).is_none());
    }
    let totals = seat.campaign().unwrap().choice_totals();
    let asked: u32 = totals.asked.iter().sum();
    assert!(asked > 0 && sold(&seat) > 0, "{asked} {}", sold(&seat));
    assert!(island(&seat) == island(&none));
}

#[test]
fn answers_beside_products_replay_and_make_no_coin() {
    let mut world = new_game(3);
    let coins = world.campaign().unwrap().total_coins();
    let mut id = follow_young(&mut world);
    let mut answers = 0;
    for _ in 0..YEARS * YEAR {
        if !world.alive(id) {
            id = follow_young(&mut world);
        }
        while let Some(card) = world.moment(id) {
            let mut turn = (0..card.options.len()).cycle().skip(answers % 3);
            let option = turn.find(|&option| card.options[option].blocked.is_none());
            world.answer(id, option).unwrap();
            assert_eq!(world.campaign().unwrap().total_coins(), coins);
            answers += 1;
        }
        world.advance_day();
        assert_eq!(world.campaign().unwrap().total_coins(), coins);
    }
    assert!(
        answers > 0 && sold(&world) > 0,
        "{answers} {}",
        sold(&world)
    );
    let (restored, fidelity) = replay::restore_checked(&replay::encode(&world)).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    assert_eq!(
        replay::state_digest(&restored),
        replay::state_digest(&world)
    );
    assert_eq!(sold(&restored), sold(&world));
}
