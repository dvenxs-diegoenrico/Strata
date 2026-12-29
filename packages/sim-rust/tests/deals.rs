//! Offers and rents (`data/people/deals.json`, option `deals`): only who holds a seat is asked, and
//! nothing else moves. What each answer does is tested in `campaign/holdings/asked`.
use strata_sim::campaign::{CampaignOptions, Difficulty, MomentKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const SEEDS: [u32; 4] = [1, 2, 3, 4];

fn game(seed: u32, deals: bool) -> World {
    let options = CampaignOptions {
        deals,
        ..CampaignOptions::GAME
    };
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

fn adult(world: &World) -> usize {
    let mut lives = world.residents(0);
    let age = |id: usize| world.person(id).age(world.month());
    lives.find(|&id| age(id) == 25).unwrap()
}

/// Each island in a thread of its own.
fn each<T: Send + 'static>(live: fn(u32) -> T) -> Vec<T> {
    let islands = SEEDS.map(|seed| std::thread::spawn(move || live(seed)));
    islands.map(|island| island.join().unwrap()).into()
}

#[test]
fn an_island_nobody_plays_is_the_same_without_the_layer() {
    each(|seed| {
        let (mut with, mut without) = (game(seed, true), game(seed, false));
        for _ in 0..15 * DAYS {
            with.advance_day();
            without.advance_day();
        }
        let [a, b] = [&with, &without].map(|world| world.campaign().unwrap());
        assert!(a.events().eq(b.events()), "seed {seed}");
        assert_eq!(a.total_coins(), b.total_coins());
        let purses = |world: &World| -> Vec<u64> {
            let campaign = world.campaign().unwrap();
            let homes = world.people().map(|(id, _)| campaign.life(id).unwrap());
            homes
                .map(|life| campaign.household(life.household).unwrap().coins)
                .collect()
        };
        assert_eq!(purses(&with), purses(&without), "seed {seed}");
    });
}

/// The seat is asked about property; whoever leaves it to character lives as if nobody were there.
#[test]
fn deals_and_rents_left_to_character_change_nothing() {
    let asked: Vec<u32> = each(|seed| {
        let (mut held, mut left, mut none) = (game(seed, true), game(seed, true), game(seed, true));
        let id = adult(&held);
        held.follow(id).unwrap();
        left.follow(id).unwrap();
        for kind in left.campaign().unwrap().moment_kinds() {
            left.delegate(id, kind, true).unwrap();
        }
        let mut asked = 0;
        for _ in 0..15 * DAYS {
            left.advance_day();
            none.advance_day();
            assert!(left.moment(id).is_none());
            if held.alive(id) {
                held.advance_day();
                while let Some(kind) = held.moment_kind(id) {
                    asked += u32::from(matches!(kind, MomentKind::Deal | MomentKind::Rent));
                    held.answer(id, None).unwrap();
                }
            }
        }
        assert_eq!(replay::state_digest(&left), replay::state_digest(&none));
        asked
    });
    assert!(asked.iter().sum::<u32>() >= 8, "{asked:?}");
}
