//! The pósito (`data/world/posito.json`): towns set grain aside in plenty, sell it at the just
//! price in dearth, and open it free to the penniless for a month after a riot.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const WITHOUT: CampaignOptions = CampaignOptions {
    posito: false,
    hamlets: false,
    price_signal: false,
    ..CampaignOptions::GAME
};

fn run(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

/// Granaries fill, serve rations, and tell the chronicle.
#[test]
fn granaries_fill_and_serve_within_the_stock() {
    const { assert!(CampaignOptions::GAME.posito && CampaignOptions::ALL.posito) };
    let mut served = 0;
    for seed in 1..=3 {
        let world = run(seed, 50, CampaignOptions::GAME);
        let c = world.campaign().unwrap();
        let totals = c.posito_totals();
        assert!(totals.stored > 0, "seed {seed}: some grain set aside");
        served += totals.rations;
        assert!(c
            .events()
            .filter(|e| e.text.starts_with("El pósito") || e.text.starts_with("Tras el motín"))
            .all(|e| e.kind == EventKind::Granary));
    }
    assert!(served > 0, "some ration sold or given in fifty years");
}

/// Over thirty-two seeds fewer people die of hunger: not sixteen, which any new layer can tip (with remembrance the first
/// sixteen say 102 %, and 48 say 88 %, as without it). Riots are left to the audit: on 100 seeds with
/// hamlets the pósito lowers them by 5-7 a century on average, lower in 56-64 seeds of 100, too
/// small against a typical swing of about 20 between seeds for a few seeds to show reliably (it
/// reversed by chance on seeds 1-8); hunger deaths fall in 72-74 seeds of 100 (PROGRESS,
/// 2026-12-25).
#[test]
fn granaries_mean_fewer_hunger_deaths() {
    let hunger = |options: CampaignOptions| -> u32 {
        std::thread::scope(|scope| {
            let jobs: Vec<_> = (1..=32)
                .map(|seed| {
                    scope.spawn(move || {
                        let deaths = run(seed, 70, options).campaign().unwrap().hunger_deaths();
                        deaths.no_grain + deaths.unaffordable
                    })
                })
                .collect();
            jobs.into_iter().map(|job| job.join().unwrap()).sum()
        })
    };
    // Since people fend for themselves and are taken in (2026-12-29), so few starve that the pósito
    // no longer changes how many (50 seeds, 70 years: 50 an island with it, 54 without, within luck;
    // riots still fall from 9 to 5). Daily bread (2026-12-30) leaves it little to save as well: over 96
    // seeds without those two, 80 an island with it and 85 without, against 182 and 226 when nobody has
    // daily bread (64 seeds). What it does alone is measured on the game without those three.
    let alone = |options| CampaignOptions {
        survival: false,
        refuge: false,
        daily_bread: false,
        ..options
    };
    let (with, without) = (hunger(alone(CampaignOptions::GAME)), hunger(alone(WITHOUT)));
    assert!(
        with < without,
        "hunger deaths {with} with granaries, {without} without"
    );
}

#[test]
fn granaries_never_mint_or_burn_money() {
    let start = World::new_seeded_campaign(4, 1_100, Difficulty::Gentle, CampaignOptions::GAME)
        .campaign()
        .unwrap()
        .total_coins();
    let world = run(4, 40, CampaignOptions::GAME);
    assert_eq!(world.campaign().unwrap().total_coins(), start);
}

/// The rules ride in save layout 2 (extra flag bit 11).
#[test]
fn granaries_survive_a_save() {
    for options in [CampaignOptions::GAME, WITHOUT] {
        let world = run(6, 20, options);
        let bytes = replay::encode(&world);
        let extra = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
        assert_eq!(extra >> 11 & 1 == 1, options.posito);
        let restored = replay::restore(&bytes).unwrap();
        assert_eq!(
            restored.campaign().unwrap().posito_enabled(),
            options.posito
        );
        assert_eq!(replay::encode(&restored), bytes);
    }
}
