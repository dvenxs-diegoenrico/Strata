//! A game that lives its seven eras by itself, with no preview: the same rules a new game starts
//! with, played until the island reaches the last era. What the view draws has to change at each
//! crossing, from the houses to the people far away: the towns are rebuilt street by street
//! (`renewal`), and once that is over nothing of the old look is left.
use std::collections::BTreeSet;
use strata_bevy::dressing::{self, Scene};
use strata_bevy::kit::forms::LOOKS;
use strata_bevy::people::{Drawings, Kit, Pose};
use strata_bevy::scenery::{look_of, Houses};
use strata_bevy::seasons::{Climate, Season};
use strata_bevy::sim::Sim;
use strata_bevy::yard::{self, Yards};
use strata_bevy::{atlas::Atlas, palette::Palette};
use strata_sim::calendar::DAYS_PER_MONTH;

/// Lives the seven eras in years 13, 49, 67, 87, 95 and 104, without losing one on the way and with
/// time to rebuild between crossings. It was seed 9 until the living ecology changed every game,
/// seed 3 until the named diseases did, and seed 42 until indexation and the climate cycles did:
/// that island now falls back in year 67 and crosses twice in two years (113 and 115).
const SEED: u32 = 15;

/// What each era puts out and the next takes away, from the first to the sixth.
const GONE: [[&str; 4]; 6] = [
    [
        "prop_shadoof",
        "prop_log_seat",
        "prop_brushwood",
        "prop_clay_jars",
    ],
    ["prop_well", "prop_bench", "prop_logpile", "prop_barrel"],
    [
        "prop_pump",
        "prop_bench_iron",
        "prop_coal_box",
        "prop_milk_churns",
    ],
    [
        "prop_fountain",
        "prop_bench_concrete",
        "prop_gas_bottles",
        "prop_bins",
    ],
    [
        "prop_bottle_tap",
        "prop_bench_solar",
        "prop_heat_pump",
        "prop_bicycles",
    ],
    [
        "prop_water_column",
        "prop_bench_module",
        "prop_vending_robot",
        "prop_drone_box",
    ],
];

/// Years a rebuild takes at the most (`renewal`): what a crossing changed is looked at after.
const REBUILT: u32 = 3;

/// The looks of the houses lived in, and how many of them are in scaffolding.
fn streets(sim: &Sim) -> (BTreeSet<u8>, usize) {
    let houses = Houses::of(sim.world());
    let lived = (0..houses.standing.len())
        .flat_map(|town| (0..houses.standing[town]).map(move |n| (town, n)))
        .filter(|&(town, n)| houses.lived_in(town, n))
        .map(|(town, n)| houses.turn(town, n));
    let mut looks = BTreeSet::new();
    let mut raising = 0;
    for turn in lived {
        looks.insert(turn.look);
        raising += usize::from(!turn.stands());
    }
    (looks, raising)
}

/// How many of the living wear the clothes of `look`, and how many there are.
fn dressed(sim: &Sim, look: u8) -> (usize, usize) {
    let world = sim.world();
    let living = world.people().filter(|(_, person)| person.died.is_none());
    living.fold((0, 0), |(new, all), (id, _)| {
        (new + usize::from(Kit::of(world, id).era == look), all + 1)
    })
}

struct Seen {
    models: BTreeSet<&'static str>,
    yards: strata_bevy::relief::ReliefMesh,
    /// The drawing of the first grown person with no trade, by its runs.
    person: strata_bevy::people::Drawing,
}

fn see(sim: &Sim, drawings: &Drawings, palette: &Palette) -> Seen {
    let world = sim.world();
    let campaign = world.campaign().unwrap();
    let (houses, climate) = (Houses::of(world), Climate::of(world));
    assert_eq!(houses.look, look_of(campaign.era_index()));
    let terrain = campaign.terrain();
    // Everything the towns put out over a year: firewood is a winter thing and washing is not.
    let mut models = BTreeSet::new();
    for season in [
        Season::Spring,
        Season::Summer,
        Season::Harvest,
        Season::Winter,
    ] {
        let then = Climate { season, ..climate };
        let pieces = dressing::pieces(terrain, &then, &houses, &Scene::of(world));
        models.extend(pieces.iter().map(|piece| piece.model));
    }
    // The same people in the same clothes but for the era: only the era can tell them apart.
    let id = strata_bevy::sim::first_adult(world).expect("someone lives in the first town");
    let mut kit = Kit::of(world, id);
    assert_eq!(kit.era, houses.look);
    (kit.skin, kit.hair, kit.cloth, kit.character) = (1, 1, 0, 0);
    (kit.female, kit.age, kit.wounded) = (false, 30, false);
    kit.trade = Default::default();
    Seen {
        models,
        yards: yard::mesh(terrain, palette, &climate, &houses, &Yards::of(world), None),
        person: drawings.get(&kit, Pose::Idle, 0).unwrap().clone(),
    }
}

#[test]
fn a_game_that_reaches_a_new_era_changes_everything_it_draws() {
    let palette = Palette::load().unwrap();
    let drawings = Drawings::load(&Atlas::load().unwrap(), &palette);
    let mut sim = Sim::new(SEED);
    let mut before = see(&sim, &drawings, &palette);
    assert_eq!(Houses::of(sim.world()).look, 0);
    let mut reached = vec![0];
    for _ in 0..200 {
        // Always the same day of the year, so only the era changes how a building looks.
        sim.skip_days(12 * DAYS_PER_MONTH);
        let look = Houses::of(sim.world()).look;
        if look <= *reached.last().unwrap() {
            // An era can be lost for a while: what is compared is the last year of the highest.
            if look == *reached.last().unwrap() {
                before = see(&sim, &drawings, &palette);
            }
            continue;
        }
        // The towns are not rebuilt overnight: the crossing is somewhere in the year just lived,
        // and the houses are in both looks, some of them in scaffolding, before they are in one.
        let (mut mixed, mut raising, mut changing) = (false, 0, false);
        for _ in 0..REBUILT * 12 {
            let (looks, up) = streets(&sim);
            mixed |= looks.len() > 1;
            raising = raising.max(up);
            let (new, all) = dressed(&sim, look);
            changing |= new * 4 > all && new * 4 < all * 3;
            sim.skip_days(DAYS_PER_MONTH);
        }
        assert!(mixed && raising > 0, "look {look} came overnight");
        assert!(changing, "everyone changed clothes at once for look {look}");
        let (new, all) = dressed(&sim, look);
        assert_eq!(new, all, "the clothes of look {look}");
        assert_eq!(Houses::of(sim.world()).look, look);
        assert_eq!(streets(&sim), (BTreeSet::from([look]), 0));
        let now = see(&sim, &drawings, &palette);
        assert_ne!(now.yards, before.yards, "the buildings of look {look}");
        assert_ne!(now.person, before.person, "people far away in look {look}");
        for gone in GONE[usize::from(look) - 1] {
            assert!(before.models.contains(gone), "{gone} before look {look}");
            assert!(
                !now.models.contains(gone),
                "{gone} still out in look {look}"
            );
        }
        reached.push(look);
        if look == LOOKS - 1 {
            break;
        }
        before = now;
    }
    assert_eq!(reached, [0, 1, 2, 3, 4, 5, 6]);
}
