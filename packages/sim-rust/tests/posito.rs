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
            .filter(|e| e.text.contains("pósito"))
            .all(|e| e.kind == EventKind::Granary));
    }
    assert!(served > 0, "some ration sold or given in fifty years");
}

/// Over sixteen seeds fewer people die of hunger and the island riots less. It ran on four seeds
/// until hamlets, building costs, husbandry and wounds joined the game: the effect holds with them
/// (riots 358 against 374, hunger deaths 5784 against 6168 when this was widened) but is smaller
/// than the spread between four seeds, where it reversed by chance.
#[test]
fn granaries_mean_fewer_hunger_deaths_and_riots() {
    let tally = |options: CampaignOptions| -> (u32, u32) {
        std::thread::scope(|scope| {
            let jobs: Vec<_> = (1..=16)
                .map(|seed| {
                    scope.spawn(move || {
                        let world = run(seed, 70, options);
                        let c = world.campaign().unwrap();
                        (
                            c.unrest_totals().riots,
                            c.hunger_deaths().no_grain + c.hunger_deaths().unaffordable,
                        )
                    })
                })
                .collect();
            jobs.into_iter()
                .map(|job| job.join().unwrap())
                .fold((0, 0), |(r, h), (a, b)| (r + a, h + b))
        })
    };
    let ((riots, hunger), (riots_off, hunger_off)) = (tally(CampaignOptions::GAME), tally(WITHOUT));
    assert!(
        riots < riots_off,
        "riots {riots} with granaries, {riots_off} without"
    );
    assert!(
        hunger < hunger_off,
        "hunger deaths {hunger} with granaries, {hunger_off} without"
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
