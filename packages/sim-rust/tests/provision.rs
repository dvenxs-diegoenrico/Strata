//! Provision (`campaign/provision.rs`, option `provision`) on whole islands.
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;
use strata_sim::replay::{self, Fidelity};

const YEAR: u32 = 336;
const OFF: CampaignOptions = CampaignOptions {
    provision: false,
    ..CampaignOptions::GAME
};

fn game(seed: u32, options: CampaignOptions) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

#[test]
fn it_is_in_the_game_and_needs_somebody_who_rules() {
    const { assert!(CampaignOptions::GAME.provision && CampaignOptions::ALL.provision) };
    let world = game(1, CampaignOptions::GAME);
    let campaign = world.campaign().unwrap();
    assert!(campaign.provision_enabled() && campaign.grain_policy(&world, 0).is_some());
    let world = game(1, OFF);
    let campaign = world.campaign().unwrap();
    assert!(!campaign.provision_enabled() && campaign.grain_policy(&world, 0).is_none());
}

#[test]
fn grain_and_coin_only_change_hands_and_the_save_replays_exactly() {
    // Island 40 as it was found: a town there gives grain away, which few islands see, and with
    // owners for the land, with the decisions, with the land and office careers, with an inner life or with daily bread its history is another.
    let plain = CampaignOptions {
        holdings: false,
        choices: false,
        surprises: false,
        promotions: false,
        childhood: false,
        childhood_surprises: false,
        land: false,
        offices: false,
        lore: false,
        psyche: false,
        daily_bread: false,
        ..CampaignOptions::GAME
    };
    let mut world = game(40, plain);
    let total = world.campaign().unwrap().total_coins();
    for day in 0..80 * YEAR {
        world.advance_day();
        assert_eq!(world.campaign().unwrap().total_coins(), total, "day {day}");
    }
    let bytes = replay::encode(&world);
    let word = u32::from_le_bytes(bytes[56..60].try_into().unwrap());
    assert_eq!(word >> 11 & 1, 1, "bit 11 of the second flag word");
    let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, Fidelity::Verified);
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert_eq!(a.provision_totals(), b.provision_totals());
    assert_eq!(a.town_debts(), b.town_debts());
    // Every way of paying was used, and what was owed is either paid, lost or still owed.
    let t = a.provision_totals();
    assert!(t.deals > 0 && t.bought > 0 && t.given > 0, "{t:?}");
    assert!(t.levied > 0 && t.alms > 0 && t.from_firm > 0, "{t:?}");
    let owed: u64 = a.town_debts().iter().map(|debt| debt.owed).sum();
    assert_eq!(t.on_trust, t.repaid + t.unpaid + owed);
}

#[test]
fn grain_that_travels_saves_a_town_that_had_none() {
    // On island 40, without the land and office careers, an end to old rent debts nor the days of remembrance (with them 85
    // die), hundreds die beside an empty granary while other towns are full.
    let starved = |options: CampaignOptions| {
        let plain = CampaignOptions {
            land: false,
            offices: false,
            lore: false,
            landlords: false,
            remembrance: false,
            ..options
        };
        let mut world = game(40, plain);
        for _ in 0..80 * YEAR {
            world.advance_day();
        }
        world.campaign().unwrap().hunger_deaths().no_grain
    };
    let (off, on) = std::thread::scope(|scope| {
        let off = scope.spawn(|| starved(OFF));
        let on = starved(CampaignOptions::GAME);
        (off.join().unwrap(), on)
    });
    assert!(off > 100 && on < off / 4, "{off} without, {on} with");
}
