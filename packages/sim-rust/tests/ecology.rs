//! Living ecology (`data/world/ecology.json`): fish stocks and woods that regrow on a logistic
//! curve and can be over-harvested.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind, StockState};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions::GAME;
const OFF: CampaignOptions = CampaignOptions {
    ecology: false,
    holdings: false,
    // Hands and goods bring the woods with them.
    goods: false,
    hands: false,
    posts: false,
    ..CampaignOptions::GAME
};

fn game(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

/// On in new games and in the Lab's `all`; without it nothing is counted.
#[test]
fn ecology_is_in_the_game_and_leaves_no_trace_when_off() {
    const { assert!(CampaignOptions::GAME.ecology && CampaignOptions::ALL.ecology) };
    let world = game(3, 30, OFF);
    let c = world.campaign().unwrap();
    assert_eq!(c.ecology_totals(), Default::default());
    assert!(c.events().all(|e| e.kind != EventKind::Ecology));
    for town in 0..world.town_count() {
        assert_eq!(c.fish_state(town), StockState::Unseen);
        assert_eq!(c.forest_state(town), StockState::Unseen);
    }
}

/// Stocks start full, never pass what the grounds or the land hold, and never die out.
#[test]
fn stocks_stay_between_their_refuge_and_their_full_size() {
    let mut world = World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, ON);
    for day in 0..100 * DAYS {
        world.advance_day();
        if day == 28 {
            let c = world.campaign().unwrap();
            for town in 0..world.town_count() {
                let (fish, fish_full) = c.fish_stock(town);
                let (wood, wood_full) = c.forest(town);
                assert!(fish * 100 >= fish_full * 95, "fish start full");
                assert!(wood * 100 >= wood_full * 99, "woods start full");
            }
        }
        if day % 28 == 0 && day > 28 {
            let c = world.campaign().unwrap();
            for town in 0..world.town_count() {
                let (fish, fish_full) = c.fish_stock(town);
                let (wood, wood_full) = c.forest(town);
                assert!(fish <= fish_full && wood <= wood_full);
                assert!(wood > 0, "woods never die out");
                assert!(fish_full == 0 || fish > 0, "fish never die out");
            }
        }
    }
}

/// A growing island over-fishes: nets come back half full, a closed season follows, and the fish
/// return. Every event walks back to the one before it.
#[test]
fn a_growing_town_overfishes_closes_its_grounds_and_sees_the_fish_return() {
    // Without fishers by trade nor an end to old rent debts nor daily bread, as when this was written, and with them.
    let plain = CampaignOptions {
        land: false,
        offices: false,
        lore: false,
        survival: false,
        refuge: false,
        landlords: false,
        daily_bread: false,
        ..ON
    };
    std::thread::scope(|scope| {
        for options in [plain, ON] {
            scope.spawn(move || the_sea_closes_and_recovers(&game(42, 100, options)));
        }
    });
}

fn the_sea_closes_and_recovers(world: &World) {
    let c = world.campaign().unwrap();
    let totals = c.ecology_totals();
    assert!(totals.closures >= 2, "{} closed seasons", totals.closures);
    assert!(totals.reopenings >= 1, "{} reopenings", totals.reopenings);
    assert!(totals.reopenings <= totals.closures);
    let events: Vec<_> = c
        .events()
        .filter(|e| e.kind == EventKind::Ecology)
        .collect();
    let closed = events.iter().find(|e| e.text.contains("veda")).unwrap();
    let before = c.event(closed.cause.expect("a cause")).unwrap();
    assert!(before.text.contains("medio llenar"));
    assert_eq!(before.town, closed.town);
    // The fish return after a closed season, or by themselves where the nets only came half full.
    let returns: Vec<_> = events
        .iter()
        .filter(|e| e.text.contains("El pescado vuelve"))
        .map(|e| &c.event(e.cause.expect("a cause")).unwrap().text)
        .collect();
    assert!(returns
        .iter()
        .all(|text| text.contains("veda") || text.contains("medio llenar")));
    assert!(returns.iter().any(|text| text.contains("veda")));
    if !c.land_enabled() {
        // The first half-century, with small towns, closes nothing. With fishers by trade the first closed
        // season may come some years sooner (year 27 here, 38 to 46 on the next three islands).
        assert!(events
            .iter()
            .filter(|e| e.text.contains("veda"))
            .all(|e| e.day > 40 * DAYS));
    }
}

/// Woods are spent on firewood and timber and burn with the town; they thin as the island grows.
#[test]
fn woods_thin_as_the_island_grows() {
    let world = game(1, 100, ON);
    let c = world.campaign().unwrap();
    let totals = c.ecology_totals();
    assert!(totals.wood_used > 0 && totals.wood_burnt > 0);
    let thinned = (0..world.town_count())
        .filter(|&town| {
            let (wood, full) = c.forest(town);
            wood * 100 < full * 90
        })
        .count();
    assert!(
        thinned >= 3,
        "{thinned} towns with thinner woods after a century"
    );
    assert!(c.events().any(|e| e.text.starts_with("Los montes de")));
}

#[test]
fn ecology_never_mints_or_burns_money() {
    let start = World::new_seeded_campaign(5, 1_100, Difficulty::Gentle, ON)
        .campaign()
        .unwrap()
        .total_coins();
    assert_eq!(game(5, 60, ON).campaign().unwrap().total_coins(), start);
}

/// The rules ride in save layout 2 (extra flag bit 22), and a replay rebuilds the same stocks.
#[test]
fn ecology_survives_a_save() {
    for options in [ON, OFF] {
        let world = game(7, 70, options);
        let bytes = replay::encode(&world);
        let extra = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
        assert_eq!(extra >> 22 & 1 == 1, options.ecology);
        let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
        assert_eq!(fidelity, replay::Fidelity::Verified);
        let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
        assert_eq!(b.ecology_enabled(), options.ecology);
        assert_eq!(a.ecology_totals(), b.ecology_totals());
        for town in 0..world.town_count() {
            assert_eq!(a.fish_stock(town), b.fish_stock(town));
            assert_eq!(a.forest(town), b.forest(town));
        }
        assert_eq!(replay::encode(&restored), bytes);
    }
}
