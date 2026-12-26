//! The rule that nothing a town draws is left behind by its era. Every building and object the
//! view sets down either has a form in each later look (`FORMS`, or a model named
//! `era<look>_<name>`) or is listed in `TIMELESS` with the reason it outlasts the eras. The tests
//! read the drawing code itself, so a new object that is in neither list fails the build.
use super::eras;

/// A thing of the first eras, and what stands in its place in the industrial look, the broadcast
/// and network look, and the last one. Repeating a model says on purpose that it stays.
pub const FORMS: &[(&str, [&str; 3])] = &[
    // The plaza, and the well of a hamlet.
    (
        "prop_well",
        ["prop_pump", "prop_fountain", "prop_water_station"],
    ),
    (
        "prop_bench",
        [
            "prop_bench_iron",
            "prop_bench_concrete",
            "prop_bench_curved",
        ],
    ),
    ("prop_stall", ["prop_kiosk", "prop_food_cart", "prop_pod"]),
    (
        "prop_lamp",
        ["prop_gaslamp", "prop_streetlamp", "prop_streetlamp"],
    ),
    // After gas, nobody warms their hands at a brazier.
    (
        "prop_brazier",
        ["prop_brazier", "prop_streetlamp", "prop_streetlamp"],
    ),
    (
        "prop_public_scale",
        [
            "prop_platform_scale",
            "prop_digital_scale",
            "prop_digital_scale",
        ],
    ),
    // The yards: washing, fuel for the hearth and what holds the water.
    (
        "prop_laundry",
        ["prop_laundry", "prop_rotary_line", "prop_drying_box"],
    ),
    (
        "prop_logpile",
        ["prop_coal_box", "prop_gas_bottles", "prop_home_battery"],
    ),
    (
        "prop_barrel",
        ["prop_milk_churns", "prop_bins", "prop_rain_tank"],
    ),
    // The fields and the granary.
    (
        "prop_scarecrow",
        ["prop_scarecrow", "prop_bird_scarer", "prop_field_sensor"],
    ),
    (
        "prop_haystack",
        [
            "prop_square_bales",
            "prop_round_bales",
            "prop_wrapped_bales",
        ],
    ),
    (
        "prop_plough",
        ["prop_plough", "prop_tractor", "prop_field_robot"],
    ),
    (
        "prop_sacks",
        ["prop_sacks", "prop_pallet", "prop_grain_box"],
    ),
    // At sea.
    (
        "prop_fishing_boat",
        ["prop_steamer", "prop_motor_ship", "prop_electric_ship"],
    ),
    // The current comes from coal until the wind gives it.
    ("works_power", ["works_power", "works_power", "era3_power"]),
    (
        "disaster_flood_house",
        ["era1_flood_house", "era2_flood_house", "era3_flood_house"],
    ),
];

/// What stays as it is in every era, and why.
pub const TIMELESS: &[(&str, &str)] = &[
    (
        "prop_stele",
        "a carved stone is a monument: towns keep theirs",
    ),
    (
        "prop_streetlamp",
        "it comes with electricity, which is already of its era",
    ),
    ("prop_rowboat", "a rowing boat is still a rowing boat"),
    ("building_chapel", "old churches outlast the eras"),
    ("building_lighthouse", "old lighthouses outlast the eras"),
    ("building_ruin", "what lies fallen is an old house"),
    (
        "building_abandoned",
        "what stands empty is an old house nobody renewed",
    ),
    ("building_foundations", "a trench is a trench"),
    ("building_frame", "a frame going up looks much the same"),
    ("building_construction", "scaffolding looks much the same"),
    (
        "disaster_shroud",
        "the dead are laid out as they always were",
    ),
    ("disaster_smoke", "smoke"),
    ("disaster_quarantine", "a rope and a warning"),
    ("disaster_barricade", "made of whatever is at hand"),
    ("disaster_war_camp", "a levy sleeps in tents"),
    ("works_counting_house", "of the era of its technique"),
    ("works_court", "of the era of its technique"),
    ("works_press", "of the era of its technique"),
    ("works_factory", "of the era of its technique"),
    ("works_bank", "of the era of its technique"),
    ("works_mast", "of the era of its technique"),
    ("works_silos", "of the era of its technique"),
    ("works_computing", "of the era of its technique"),
    ("works_relay", "of the era of its technique"),
    ("works_warehouse", "of the era of its technique"),
    ("works_plant", "of the era of its technique"),
    ("works_greenhouse", "of the era of its technique"),
    ("works_observatory", "of the era of its technique"),
];

/// The model a thing is drawn with in a look: itself in the first, its form after that.
pub fn in_look(id: &'static str, look: u8) -> &'static str {
    if look == 0 {
        return id;
    }
    match FORMS.iter().find(|(base, _)| *base == id) {
        Some((_, forms)) => forms[usize::from(look.min(3)) - 1],
        None => eras::building_in_look(id, look),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::figures::Trade;
    use crate::kit::{bounds, build, find, metres};
    use crate::palette::Palette;
    use crate::scenery::Home;
    use std::collections::BTreeSet;

    /// The code that sets models down, without its tests.
    const DRAWING: [(&str, &str); 6] = [
        ("dressing.rs", include_str!("../dressing.rs")),
        ("yard.rs", include_str!("../yard.rs")),
        ("scenery.rs", include_str!("../scenery.rs")),
        ("crisis.rs", include_str!("../crisis.rs")),
        ("life.rs", include_str!("../life.rs")),
        ("wild.rs", include_str!("../wild.rs")),
    ];

    /// Every building and object named in the drawing code.
    fn drawn() -> BTreeSet<(&'static str, &'static str)> {
        let mut out = BTreeSet::new();
        for (file, text) in DRAWING {
            let play = text.split("#[cfg(test)]").next().unwrap();
            for word in play.split('"').skip(1).step_by(2) {
                if ["prop_", "building_", "works_", "disaster_"]
                    .iter()
                    .any(|kind| word.starts_with(kind))
                    && find(word).is_some()
                {
                    out.insert((file, word));
                }
            }
        }
        out
    }

    #[test]
    fn nothing_a_town_draws_is_left_behind_by_its_era() {
        let homes = [
            Home::Hut,
            Home::House,
            Home::Townhouse,
            Home::Brick,
            Home::Tenement,
            Home::Modern,
            Home::Block,
            Home::Eco,
            Home::Tower,
        ];
        let later: BTreeSet<&str> = FORMS.iter().flat_map(|(_, forms)| *forms).collect();
        let drawn = drawn();
        assert!(
            drawn.len() > 45,
            "only {} found: is the scan broken?",
            drawn.len()
        );
        for (file, id) in drawn {
            let changes = in_look(id, 3) != id;
            let timeless = TIMELESS.iter().any(|(kept, _)| *kept == id);
            // Homes change through `Home::in_look`, which has a test of its own.
            let home = homes.iter().any(|home| home.model() == id);
            assert!(
                changes || timeless || home || later.contains(id),
                "{file} draws {id}, which looks the same in every era: give it forms in FORMS, \
                 or list it in TIMELESS with the reason"
            );
            assert!(!(changes && timeless), "{id} is in both lists");
        }
    }

    #[test]
    fn every_form_exists_and_the_last_look_keeps_nothing_of_the_first() {
        for (base, forms) in FORMS {
            assert!(find(base).is_some(), "{base}");
            for (n, form) in forms.iter().enumerate() {
                assert!(find(form).is_some(), "{form}");
                assert_eq!(in_look(base, n as u8 + 1), *form);
            }
            assert_ne!(forms[2], *base, "{base} in the last look");
            assert_eq!(in_look(base, 0), *base);
            assert_eq!(in_look(base, 9), forms[2]);
        }
        for (id, why) in TIMELESS {
            assert!(find(id).is_some(), "{id}");
            assert!(!why.is_empty(), "{id} needs its reason");
            assert_eq!(in_look(id, 3), *id);
        }
    }

    #[test]
    fn everyone_dresses_for_their_era() {
        use crate::people::Kit;
        let palette = Palette::load().unwrap();
        for female in [false, true] {
            for trade in [
                Trade::None,
                Trade::Commerce,
                Trade::Craft,
                Trade::Faith,
                Trade::Medicine,
            ] {
                let looks: Vec<_> = (0..4)
                    .map(|era| {
                        let kit = Kit {
                            skin: 1,
                            hair: 1,
                            cloth: 0,
                            female,
                            child: false,
                            age: 30,
                            wounded: false,
                            era,
                            character: 0,
                            trade,
                        };
                        let mut b = crate::scenery::Builder::new(&palette);
                        crate::kit::figures::villager(
                            &mut b,
                            &kit.villager(false),
                            crate::kit::figures::Pose::REST,
                        );
                        b.mesh
                    })
                    .collect();
                for a in 0..4 {
                    for b in a + 1..4 {
                        assert_ne!(looks[a], looks[b], "{trade:?}, looks {a} and {b}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_wind_turbine_stands_over_the_lighthouse_and_the_mill_still_mills() {
        let palette = Palette::load().unwrap();
        let of = |id: &str| build(find(id).unwrap(), &palette).0;
        // A village turbine: 20 to 30 m to the tip of a blade, twice the lighthouse and more.
        let tall = metres(&of("era3_power"));
        assert!((20.0..30.0).contains(&tall), "{tall} m");
        assert!(tall > 2.0 * metres(&of("building_lighthouse")));
        let (low, high) = bounds(&of("era3_power"));
        assert!(
            high[0] - low[0] < 0.62 && low[1] > -0.002,
            "it leaves its tile"
        );
        // It gives the current, so it is what electricity raises; the watermill raises a mill.
        assert_eq!(in_look("works_power", 3), "era3_power");
        assert_eq!(in_look("building_mill", 3), "era3_mill");
        assert!(metres(&of("era3_mill")) < metres(&of("building_lighthouse")));
        for id in ["era3_power", "era3_mill"] {
            assert!(
                crate::kit::motion::moves(find(id).unwrap(), &palette),
                "{id}"
            );
        }
    }
}
