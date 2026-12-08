//! Civic buildings and props around each town: what the simulation's treasuries, courts,
//! watch, councils and armies look like on the island. Placement is deterministic and
//! pure so it can be tested without drawing anything.

/// What one town gets: building sprites and prop sprites, in the order they are placed.
pub struct Plan {
    pub buildings: &'static [&'static str],
    pub props: &'static [&'static str],
}

const WATCHHOUSE: &str = "building_highland_town_watchhouse-a_intact";
const TREASURY: &str = "building_riverine_town_treasury-a_intact";
const COURTHOUSE: &str = "building_harbor_institutions_courthouse-a_intact";
const JAIL: &str = "building_ashland_town_jail-a_intact";
const COUNCIL_HALL: &str = "building_riverine_institutions_council-hall-a_intact";
const MANOR: &str = "building_highland_institutions_manor-a_intact";
const CHAPEL: &str = "building_highland_institutions_parish-chapel-a_intact";
const GUILDHALL: &str = "building_harbor_institutions_guildhall-a_intact";
const ASSEMBLY: &str = "building_riverine_institutions_assembly-hall-a_intact";
const CUSTOMS: &str = "building_harbor_town_customs-house-a_intact";
const EMBASSY: &str = "building_harbor_institutions_embassy-a_intact";
const HARBOR_FORT: &str = "building_coastal_town_harbor-fort-a_intact";
const FUNERAL_CHAPEL: &str = "building_highland_institutions_funeral-chapel-a_intact";
const DIKE_LODGE: &str = "building_riverine_village_dike-lodge-a_intact";
const WAYSTATION: &str = "building_woodland_town_waystation-a_intact";
const GRAIN_STORE: &str = "building_woodland_village_grain-store-a_intact";
const DRYING_BARN: &str = "building_farmland_town_drying-barn-a_intact";
const INFIRMARY: &str = "building_woodland_town_infirmary-a_intact";
const VENT_LOOKOUT: &str = "building_ashland_village_vent-lookout-a_intact";
const EVACUATION_CAMP: &str = "building_highland_village_evacuation-camp-a_intact";
const FIRE_STATION: &str = "building_riverine_town_fire-station-a_intact";
const CISTERN: &str = "building_farmland_village_cistern-a_intact";
const BARRACKS: &str = "building_ashland_town_barracks-a_intact";
const WAR_TENT: &str = "building_woodland_village_war-tent-a_intact";

const NOTICE_BOARD: &str = "prop_riverine_town_notice-board-a_base";
const BELL_POST: &str = "prop_highland_village_bell-post-a_base";
const BALLOT_URN: &str = "prop_riverine_institutions_ballot-urn-a_base";
const STOCKS: &str = "prop_highland_town_stocks-a_base";
const BANNER_POLE: &str = "prop_highland_institutions_banner-pole-a_base";
const SPEAR_RACK: &str = "prop_ashland_town_spear-rack-a_base";
const DECREE_STAND: &str = "prop_harbor_institutions_decree-stand-a_base";
const LEDGER_DESK: &str = "prop_harbor_institutions_ledger-desk-a_base";
const STRONGBOX: &str = "prop_riverine_institutions_strongbox-a_base";
const PULPIT: &str = "prop_highland_institutions_pulpit-a_base";
const TOLL_BARRIER: &str = "prop_harbor_town_toll-barrier-a_base";
const GALLOWS: &str = "prop_ashland_town_gallows-a_base";
const WAR_BANNER: &str = "prop_woodland_village_war-banner-a_base";
const TREATY_TABLE: &str = "prop_harbor_institutions_treaty-table-a_base";
const BORDER_STONE: &str = "prop_highland_town_border-stone-a_base";
const SIGNAL_BEACON: &str = "prop_coastal_town_signal-beacon-a_base";
const HARBOR_CHAIN: &str = "prop_coastal_town_harbor-chain-a_base";
const HEADSTONE: &str = "prop_highland_institutions_headstone-a_base";
const OBELISK: &str = "prop_riverine_institutions_obelisk-a_base";
const BIER: &str = "prop_highland_village_bier-a_base";
const HANDCART: &str = "prop_woodland_town_handcart-a_base";
const BUNDLE_PILE: &str = "prop_woodland_town_bundle-pile-a_base";
const SANDBAG_WALL: &str = "prop_riverine_village_sandbag-wall-a_base";
const FLOOD_GAUGE: &str = "prop_riverine_village_flood-gauge-a_base";
const GRAIN_SACK: &str = "prop_farmland_village_grain-sack-a_base";
const GRAIN_HEAP: &str = "prop_farmland_town_grain-heap-a_base";
const ROTTEN_HEAP: &str = "prop_farmland_village_rotten-heap-a_base";
const EMPTY_BIN: &str = "prop_woodland_village_empty-bin-a_base";
const WINNOWING_FAN: &str = "prop_farmland_village_winnowing-fan-a_base";
const QUARANTINE_FLAG: &str = "prop_woodland_town_quarantine-flag-a_base";
const SICKBED: &str = "prop_woodland_village_sickbed-a_base";
const HERB_RACK: &str = "prop_woodland_village_herb-rack-a_base";
const WARM_SPRING: &str = "prop_ashland_village_warm-spring-a_base";
const ASH_PILE: &str = "prop_ashland_village_ash-pile-a_base";
const CRACK_MARKER: &str = "prop_ashland_town_crack-marker-a_base";
const WATER_BARREL: &str = "prop_riverine_town_water-barrel-a_base";
const BUCKET_RACK: &str = "prop_riverine_village_bucket-rack-a_base";
const FIREBREAK_STAKES: &str = "prop_woodland_village_firebreak-stakes-a_base";
const FIRE_BELL: &str = "prop_woodland_town_fire-bell-a_base";
const CHARRED_STUMP: &str = "prop_woodland_village_charred-stump-a_base";
const WATER_CART: &str = "prop_riverine_town_water-cart-a_base";
const GRAVE_MOUND: &str = "prop_woodland_village_grave-mound-a_base";

/// One plan per town, indexed by town number.
pub const PLANS: [Plan; 5] = [
    Plan {
        buildings: &[
            WATCHHOUSE,
            CUSTOMS,
            CHAPEL,
            HARBOR_FORT,
            FUNERAL_CHAPEL,
            GRAIN_STORE,
            INFIRMARY,
            FIRE_STATION,
        ],
        props: &[
            NOTICE_BOARD,
            BELL_POST,
            TOLL_BARRIER,
            PULPIT,
            HARBOR_CHAIN,
            HEADSTONE,
            BIER,
            GRAIN_SACK,
            QUARANTINE_FLAG,
            WATER_BARREL,
        ],
    },
    Plan {
        buildings: &[
            TREASURY,
            COURTHOUSE,
            GUILDHALL,
            EMBASSY,
            DIKE_LODGE,
            DRYING_BARN,
            EVACUATION_CAMP,
            CISTERN,
        ],
        props: &[
            BALLOT_URN,
            STOCKS,
            LEDGER_DESK,
            TREATY_TABLE,
            SANDBAG_WALL,
            FLOOD_GAUGE,
            GRAIN_HEAP,
            HERB_RACK,
            WATER_CART,
        ],
    },
    Plan {
        buildings: &[
            WATCHHOUSE,
            COUNCIL_HALL,
            BARRACKS,
            HARBOR_FORT,
            GRAIN_STORE,
            VENT_LOOKOUT,
            FIRE_STATION,
        ],
        props: &[
            BANNER_POLE,
            SPEAR_RACK,
            WAR_BANNER,
            SIGNAL_BEACON,
            BORDER_STONE,
            EMPTY_BIN,
            WARM_SPRING,
            CRACK_MARKER,
            FIRE_BELL,
        ],
    },
    Plan {
        buildings: &[
            TREASURY,
            MANOR,
            ASSEMBLY,
            WAR_TENT,
            EMBASSY,
            DRYING_BARN,
            INFIRMARY,
            CISTERN,
        ],
        props: &[
            DECREE_STAND,
            LEDGER_DESK,
            STRONGBOX,
            GRAVE_MOUND,
            TREATY_TABLE,
            ROTTEN_HEAP,
            SICKBED,
            ASH_PILE,
            BUCKET_RACK,
        ],
    },
    Plan {
        buildings: &[
            COURTHOUSE,
            JAIL,
            CHAPEL,
            WAYSTATION,
            GRAIN_STORE,
            VENT_LOOKOUT,
            FIRE_STATION,
        ],
        props: &[
            STRONGBOX,
            GALLOWS,
            BELL_POST,
            BORDER_STONE,
            BUNDLE_PILE,
            HEADSTONE,
            WINNOWING_FAN,
            WARM_SPRING,
            FIREBREAK_STAKES,
            CHARRED_STUMP,
        ],
    },
];

/// Candidate offsets from a town centre, nearest ring outside the house grid first.
const RING: [[i32; 2]; 18] = [
    [-7, -2],
    [6, -3],
    [0, -6],
    [-6, 3],
    [7, 1],
    [-2, 6],
    [4, -6],
    [-7, 5],
    [6, 5],
    [-3, -6],
    [8, -1],
    [2, 7],
    [-8, 1],
    [7, -5],
    [-5, 7],
    [8, 4],
    [-4, -7],
    [5, 7],
];

/// A sprite placed at a tile.
pub type Placed = ([i32; 2], &'static str);

/// Places `plan` around `centre`: each building takes the first free ring slot, each prop the
/// next free slot after it. `free` says whether a tile is land with nothing on it.
pub fn place(
    centre: [i32; 2],
    plan: &Plan,
    free: impl Fn([i32; 2]) -> bool,
) -> (Vec<Placed>, Vec<Placed>) {
    let mut taken: Vec<[i32; 2]> = Vec::new();
    let next = |taken: &mut Vec<[i32; 2]>| {
        RING.iter()
            .map(|[dx, dy]| [centre[0] + dx, centre[1] + dy])
            .find(|p| free(*p) && !taken.contains(p))
            .inspect(|p| taken.push(*p))
    };
    let buildings = plan
        .buildings
        .iter()
        .filter_map(|sprite| next(&mut taken).map(|p| (p, *sprite)))
        .collect();
    let props = plan
        .props
        .iter()
        .filter_map(|sprite| next(&mut taken).map(|p| (p, *sprite)))
        .collect();
    (buildings, props)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buildings_come_first_and_every_slot_is_distinct() {
        let (buildings, props) = place([30, 30], &PLANS[3], |_| true);
        assert_eq!(buildings.len(), PLANS[3].buildings.len());
        assert_eq!(props.len(), PLANS[3].props.len());
        let mut cells: Vec<_> = buildings.iter().chain(&props).map(|(p, _)| *p).collect();
        cells.sort();
        cells.dedup();
        assert_eq!(cells.len(), buildings.len() + props.len());
    }

    #[test]
    fn blocked_tiles_are_skipped() {
        let blocked = [30 + RING[0][0], 30 + RING[0][1]];
        let (buildings, _) = place([30, 30], &PLANS[0], |p| p != blocked);
        assert!(buildings.iter().all(|(p, _)| *p != blocked));
        assert_eq!(buildings.len(), PLANS[0].buildings.len());
    }

    #[test]
    fn nothing_is_placed_when_nothing_is_free() {
        let (buildings, props) = place([0, 0], &PLANS[1], |_| false);
        assert!(buildings.is_empty() && props.is_empty());
    }

    #[test]
    fn every_plan_names_a_packed_sprite() {
        let manifest: serde_json::Value =
            serde_json::from_str(include_str!("../../../../assets/packed/manifest.json")).unwrap();
        let ids: Vec<&str> = manifest["assets"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|a| a["sheet"] == "sprites.png")
            .filter_map(|a| a["id"].as_str())
            .collect();
        for plan in &PLANS {
            for sprite in plan.buildings.iter().chain(plan.props) {
                assert!(
                    ids.contains(sprite),
                    "{sprite} is not in the packed sprites"
                );
            }
        }
    }
}
