//! The rule that nothing a town draws is left behind by its era. Every building and object the
//! view sets down either has a form in each of the seven looks (`FORMS`, or a model named
//! `era<look>_<name>` for each era but the second) or is listed in `TIMELESS` with the reason it outlasts the eras. The tests
//! read the drawing code itself, so a new object that is in neither list fails the build.
use super::eras;

/// How many looks there are: one for each era of the simulation, by its index.
pub const LOOKS: u8 = 7;
/// The look the kit's own models are drawn in (`building_`, `prop_`): the second era.
pub const AGRARIAN: u8 = 1;

/// A thing as the kit draws it and what stands in its place in each era, first to last. The
/// second is always the thing itself. Repeating a model says on purpose that it stays.
pub const FORMS: &[(&str, [&str; LOOKS as usize])] = &[
    // What a town keeps the hour by.
    (
        "prop_sundial",
        [
            "prop_gnomon",
            "prop_sundial",
            "prop_bell_tower",
            "prop_works_whistle",
            "prop_public_clock",
            "prop_time_board",
            "prop_time_column",
        ],
    ),
    // The plaza, and the well of a hamlet.
    (
        "prop_well",
        [
            "prop_shadoof",
            "prop_well",
            "prop_pump",
            "prop_fountain",
            "prop_bottle_tap",
            "prop_water_column",
            "prop_water_station",
        ],
    ),
    (
        "prop_bench",
        [
            "prop_log_seat",
            "prop_bench",
            "prop_bench_iron",
            "prop_bench_concrete",
            "prop_bench_solar",
            "prop_bench_module",
            "prop_bench_curved",
        ],
    ),
    (
        "prop_stall",
        [
            "prop_barter_mat",
            "prop_stall",
            "prop_kiosk",
            "prop_food_cart",
            "prop_parcel_lockers",
            "prop_vending_robot",
            "prop_pod",
        ],
    ),
    (
        "prop_lamp",
        [
            "prop_torch",
            "prop_lamp",
            "prop_gaslamp",
            "prop_streetlamp",
            "prop_plaza_screen",
            "prop_light_column",
            "prop_streetlamp",
        ],
    ),
    // After gas, nobody warms their hands at a brazier.
    (
        "prop_brazier",
        [
            "prop_campfire",
            "prop_brazier",
            "prop_brazier",
            "prop_streetlamp",
            "prop_plaza_screen",
            "prop_light_column",
            "prop_streetlamp",
        ],
    ),
    (
        "prop_public_scale",
        [
            "prop_stick_balance",
            "prop_public_scale",
            "prop_platform_scale",
            "prop_digital_scale",
            "prop_digital_scale",
            "prop_digital_scale",
            "prop_digital_scale",
        ],
    ),
    // The yards: washing, fuel for the hearth and what holds the water; then bicycles and drones.
    (
        "prop_laundry",
        [
            "prop_hide_frame",
            "prop_laundry",
            "prop_laundry",
            "prop_rotary_line",
            "prop_rotary_line",
            "prop_drying_box",
            "prop_drying_box",
        ],
    ),
    (
        "prop_logpile",
        [
            "prop_brushwood",
            "prop_logpile",
            "prop_coal_box",
            "prop_gas_bottles",
            "prop_heat_pump",
            "prop_home_battery",
            "prop_home_battery",
        ],
    ),
    (
        "prop_barrel",
        [
            "prop_clay_jars",
            "prop_barrel",
            "prop_milk_churns",
            "prop_bins",
            "prop_bicycles",
            "prop_drone_box",
            "prop_rain_tank",
        ],
    ),
    // The fields and the granary.
    (
        "prop_scarecrow",
        [
            "prop_scarecrow",
            "prop_scarecrow",
            "prop_scarecrow",
            "prop_bird_scarer",
            "prop_field_sensor",
            "prop_crop_drone",
            "prop_field_sensor",
        ],
    ),
    (
        "prop_haystack",
        [
            "prop_sheaves",
            "prop_haystack",
            "prop_square_bales",
            "prop_round_bales",
            "prop_wrapped_bales",
            "prop_wrapped_bales",
            "prop_wrapped_bales",
        ],
    ),
    (
        "prop_plough",
        [
            "prop_plough",
            "prop_plough",
            "prop_plough",
            "prop_tractor",
            "prop_tractor",
            "prop_field_robot",
            "prop_field_robot",
        ],
    ),
    (
        "prop_sacks",
        [
            "prop_baskets",
            "prop_sacks",
            "prop_sacks",
            "prop_pallet",
            "prop_pallet",
            "prop_grain_box",
            "prop_grain_box",
        ],
    ),
    // On the road: what a family takes when it leaves, and what carries the road over a stream.
    (
        "prop_moving_cart",
        [
            "prop_travois",
            "prop_moving_cart",
            "prop_moving_cart",
            "prop_luggage_trolley",
            "prop_luggage_trolley",
            "prop_luggage_rover",
            "prop_luggage_rover",
        ],
    ),
    (
        "wild_bridge",
        [
            "wild_bridge",
            "wild_bridge",
            "wild_bridge_stone",
            "wild_bridge_steel",
            "wild_bridge_steel",
            "wild_bridge_steel",
            "wild_bridge_steel",
        ],
    ),
    // What people carry: by cord and wicker, then in paper, then in closed boxes.
    (
        "carry_fish_string",
        [
            "carry_fish_string",
            "carry_fish_string",
            "carry_fish_string",
            "era3_carry_fish_string",
            "era3_carry_fish_string",
            "era5_carry_fish_string",
            "era5_carry_fish_string",
        ],
    ),
    (
        "carry_fish_basket",
        [
            "carry_fish_basket",
            "carry_fish_basket",
            "carry_fish_basket",
            "era3_carry_fish_basket",
            "era3_carry_fish_basket",
            "era5_carry_fish_basket",
            "era5_carry_fish_basket",
        ],
    ),
    (
        "carry_bread",
        [
            "carry_bread",
            "carry_bread",
            "carry_bread",
            "era3_carry_bread",
            "era3_carry_bread",
            "era5_carry_bread",
            "era5_carry_bread",
        ],
    ),
    (
        "carry_sack",
        [
            "carry_sack",
            "carry_sack",
            "carry_sack",
            "era3_carry_sack",
            "era3_carry_sack",
            "era5_carry_sack",
            "era5_carry_sack",
        ],
    ),
    (
        "carry_flour",
        [
            "carry_flour",
            "carry_flour",
            "carry_flour",
            "era3_carry_flour",
            "era3_carry_flour",
            "era5_carry_flour",
            "era5_carry_flour",
        ],
    ),
    (
        "carry_jug",
        [
            "carry_jug",
            "carry_jug",
            "carry_jug",
            "era3_carry_jug",
            "era3_carry_jug",
            "era5_carry_jug",
            "era5_carry_jug",
        ],
    ),
    (
        "carry_firewood",
        [
            "carry_firewood",
            "carry_firewood",
            "carry_firewood",
            "era3_carry_firewood",
            "era3_carry_firewood",
            "era5_carry_firewood",
            "era5_carry_firewood",
        ],
    ),
    (
        "carry_books",
        [
            "carry_books",
            "carry_books",
            "carry_books",
            "era3_carry_books",
            "era3_carry_books",
            "era5_carry_books",
            "era5_carry_books",
        ],
    ),
    (
        "carry_tools",
        [
            "carry_tools",
            "carry_tools",
            "carry_tools",
            "era3_carry_tools",
            "era3_carry_tools",
            "era5_carry_tools",
            "era5_carry_tools",
        ],
    ),
    (
        "carry_dish",
        [
            "carry_dish",
            "carry_dish",
            "carry_dish",
            "era3_carry_dish",
            "era3_carry_dish",
            "era5_carry_dish",
            "era5_carry_dish",
        ],
    ),
    // At sea.
    (
        "prop_fishing_boat",
        [
            "prop_raft",
            "prop_fishing_boat",
            "prop_steamer",
            "prop_motor_ship",
            "prop_ferry",
            "prop_drone_ship",
            "prop_electric_ship",
        ],
    ),
    // The current comes from coal until the sun and the wind give it.
    (
        "works_power",
        [
            "works_power",
            "works_power",
            "works_power",
            "works_power",
            "era4_power",
            "era6_power",
            "era6_power",
        ],
    ),
    (
        "disaster_flood_house",
        [
            "era0_flood_house",
            "disaster_flood_house",
            "era2_flood_house",
            "era3_flood_house",
            "era4_flood_house",
            "era5_flood_house",
            "era6_flood_house",
        ],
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
    ("building_foundations", "a trench is a trench"),
    ("building_frame", "a frame going up looks much the same"),
    ("building_construction", "scaffolding looks much the same"),
    (
        "disaster_shroud",
        "the dead are laid out as they always were",
    ),
    ("disaster_smoke", "smoke"),
    ("disaster_pall", "smoke"),
    ("disaster_dust", "dust"),
    ("prop_flag", "a town flies its colors whatever the era"),
    ("prop_vane", "old weathercocks stay on the roofs"),
    ("disaster_smoulder", "smoke"),
    (
        "disaster_flames",
        "fire is fire: the house under it is of its era",
    ),
    ("disaster_lava_vent", "a volcano knows no eras"),
    ("disaster_cold_vent", "a volcano knows no eras"),
    ("disaster_quarantine", "a rope and a warning"),
    ("disaster_quarantine_flux", "a rope and a warning"),
    ("disaster_quarantine_lung", "a rope and a warning"),
    ("disaster_quarantine_pox", "a rope and a warning"),
    ("disaster_quarantine_marsh", "a rope and a warning"),
    ("disaster_quarantine_plague", "a rope and a warning"),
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

/// Whether a thing outlasts the eras, and so grows older than the era it stands in.
pub fn is_timeless(id: &str) -> bool {
    TIMELESS.iter().any(|(thing, _)| *thing == id)
}

/// The model a thing is drawn with in a look.
pub fn in_look(id: &'static str, look: u8) -> &'static str {
    let look = look.min(LOOKS - 1);
    match FORMS.iter().find(|(base, _)| *base == id) {
        Some((_, forms)) => forms[usize::from(look)],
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
    const DRAWING: [(&str, &str); 8] = [
        ("dressing.rs", include_str!("../dressing.rs")),
        ("yard.rs", include_str!("../yard.rs")),
        ("scenery.rs", include_str!("../scenery.rs")),
        ("crisis.rs", include_str!("../crisis.rs")),
        ("havoc.rs", include_str!("../havoc.rs")),
        ("life.rs", include_str!("../life.rs")),
        ("wild.rs", include_str!("../wild.rs")),
        ("journeys.rs", include_str!("../journeys.rs")),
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
            Home::Cabin,
            Home::Longhouse,
            Home::Glass,
            Home::GlassBlock,
            Home::Module,
            Home::ModuleStack,
            Home::Brick,
            Home::Tenement,
            Home::Modern,
            Home::Block,
            Home::Eco,
            Home::Tower,
        ];
        let forms: BTreeSet<&str> = FORMS.iter().flat_map(|(_, forms)| *forms).collect();
        let drawn = drawn();
        assert!(
            drawn.len() > 45,
            "only {} found: is the scan broken?",
            drawn.len()
        );
        for (file, id) in drawn {
            // Seven forms: a row of `FORMS`, or a building with a model for each other era.
            let row = FORMS.iter().any(|(base, _)| *base == id);
            let other = (0..LOOKS).filter(|&look| look != AGRARIAN);
            let changes = row || other.clone().all(|look| in_look(id, look) != id);
            assert!(
                changes || other.clone().all(|look| in_look(id, look) == id),
                "{id} changes in some eras and is forgotten in others"
            );
            let timeless = TIMELESS.iter().any(|(kept, _)| *kept == id);
            // Homes change through `Home::in_look`, which has a test of its own.
            let home = homes.iter().any(|home| home.model() == id);
            assert!(
                changes || timeless || home || forms.contains(id),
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
                assert_eq!(in_look(base, n as u8), *form);
            }
            assert_eq!(forms[usize::from(AGRARIAN)], *base);
            assert_ne!(forms[6], *base, "{base} in the last look");
            // Whatever stays from one era to the next, it does not stay for three.
            assert!(
                forms.iter().collect::<BTreeSet<_>>().len() >= 3,
                "{base} hardly changes"
            );
            assert_eq!(in_look(base, 9), forms[6]);
        }
        for (id, why) in TIMELESS {
            assert!(find(id).is_some(), "{id}");
            assert!(!why.is_empty(), "{id} needs its reason");
            for look in 0..LOOKS {
                assert_eq!(in_look(id, look), *id);
            }
        }
    }

    #[test]
    fn everyone_dresses_for_their_era() {
        use crate::people::Kit;
        let palette = Palette::load().unwrap();
        for female in [false, true] {
            for trade in Trade::ALL {
                let looks: Vec<_> = (0..LOOKS)
                    .map(|era| {
                        let kit = Kit {
                            skin: 1,
                            hair: 1,
                            cloth: 0,
                            female,
                            child: false,
                            age: 30,
                            wounded: false,
                            ill: None,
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
                for a in 0..looks.len() {
                    for b in a + 1..looks.len() {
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
        let tall = metres(&of("era6_power"));
        assert!((20.0..30.0).contains(&tall), "{tall} m");
        assert!(tall > 2.0 * metres(&of("building_lighthouse")));
        let (low, high) = bounds(&of("era6_power"));
        assert!(
            high[0] - low[0] < 0.62 && low[1] > -0.002,
            "it leaves its tile"
        );
        // It gives the current, so it is what electricity raises; the watermill raises a mill.
        assert_eq!(in_look("works_power", 6), "era6_power");
        assert_eq!(in_look("building_mill", 6), "era6_mill");
        assert!(metres(&of("era6_mill")) < metres(&of("building_lighthouse")));
        for id in ["era6_power", "era6_mill"] {
            assert!(
                crate::kit::motion::moves(find(id).unwrap(), &palette),
                "{id}"
            );
        }
    }
}
