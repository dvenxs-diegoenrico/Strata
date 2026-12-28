//! Greed and prudence (`campaign/credit/temper.rs`, option `temper`) on whole islands.
use strata_sim::campaign::{CampaignOptions, Difficulty, Manner};
use strata_sim::demo_world::World;
use strata_sim::replay::{self, Fidelity};

const YEAR: u32 = 336;
const ON: CampaignOptions = CampaignOptions {
    temper: true,
    ..CampaignOptions::GAME
};

fn game(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * YEAR {
        world.advance_day();
    }
    world
}

#[test]
fn it_is_out_of_the_game_and_needs_credit() {
    const { assert!(!CampaignOptions::GAME.temper && !CampaignOptions::ALL.temper) };
    let alone = CampaignOptions {
        credit: false,
        ..ON
    };
    assert!(!game(1, 0, alone).campaign().unwrap().temper_enabled());
    assert!(game(1, 0, ON).campaign().unwrap().temper_enabled());
}

#[test]
fn an_island_with_greed_keeps_its_coin_and_replays_exactly() {
    let mut world = World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, ON);
    let total = world.campaign().unwrap().total_coins();
    for day in 0..45 * YEAR {
        world.advance_day();
        assert_eq!(world.campaign().unwrap().total_coins(), total, "day {day}");
    }
    let bytes = replay::encode(&world);
    let word = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    assert_eq!(word(56) >> 9 & 1, 1, "bit 9 of the second flag word");
    let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, Fidelity::Verified);
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert_eq!(a.credit_totals(), b.credit_totals());
    assert_eq!(a.loans(), b.loans());
    // Every part of it was at work, and the books agree.
    let totals = a.credit_totals();
    assert!(totals.usury_loans > 0 && totals.usury_loans < totals.loans);
    assert!(
        totals.proud_days > 0 && totals.guarded_days > 0,
        "{totals:?}"
    );
    let (claims, debts) = a.credit_books();
    assert_eq!(claims, debts);
    let mut manners = (0..).map_while(|home| a.household(home).map(|_| a.lending_manner(home)));
    assert!(manners.any(|manner| manner == Some(Manner::Greedy)));
}
