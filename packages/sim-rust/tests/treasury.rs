//! Treasury rules (`CampaignOptions::treasury`): the street resents the levy it pays, not the one
//! the richest fifth pays to buy its bread.
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const WITHOUT: CampaignOptions = CampaignOptions {
    treasury: false,
    posito: false,
    hamlets: false,
    building: false,
    husbandry: false,
    wounds: false,
    price_signal: false,
    arable: false,
    ..CampaignOptions::GAME
};

fn run(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

/// A levy that falls on the rich and pays for bread no longer feeds riots: over several seeds the
/// island riots less. Summed over seeds, so one history's luck does not decide it.
#[test]
fn a_levy_on_the_rich_does_not_feed_riots() {
    const { assert!(CampaignOptions::GAME.treasury && CampaignOptions::ALL.treasury) };
    let riots = |options: CampaignOptions| -> u32 {
        (1..=4)
            .map(|seed| {
                run(seed, 60, options)
                    .campaign()
                    .unwrap()
                    .unrest_totals()
                    .riots
            })
            .sum()
    };
    let (on, off) = (riots(CampaignOptions::GAME), riots(WITHOUT));
    assert!(
        on * 10 < off * 7,
        "riots with the rules {on}, without {off}"
    );
}

#[test]
fn the_treasury_rules_never_mint_or_burn_money() {
    let start = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, CampaignOptions::GAME)
        .campaign()
        .unwrap()
        .total_coins();
    let world = run(3, 40, CampaignOptions::GAME);
    assert_eq!(world.campaign().unwrap().total_coins(), start);
}

/// The rules ride in save layout 2 (extra flag bit 10).
#[test]
fn the_treasury_rules_survive_a_save() {
    for options in [CampaignOptions::GAME, WITHOUT] {
        let world = run(5, 20, options);
        let bytes = replay::encode(&world);
        let extra = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
        assert_eq!(extra >> 10 & 1 == 1, options.treasury);
        let restored = replay::restore(&bytes).unwrap();
        assert_eq!(
            restored.campaign().unwrap().treasury_enabled(),
            options.treasury
        );
        assert_eq!(replay::encode(&restored), bytes);
    }
}
