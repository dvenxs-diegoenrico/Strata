//! Seasons and weather as the view reads them from the simulation.
//!
//! The calendar gives the season (the same four as the macroquad game); each town's weather and
//! decree say whether its fields are in drought; a town with nobody living there has no fields yet
//! (Puerto before it is founded). Everything here is a pure function of the world, so the relief
//! and the shader can be tested without a window.
use crate::blows;
use crate::renewal::{self, Eras};
use bevy::prelude::*;
use strata_sim::campaign::Campaign;
use strata_sim::demo_world::{World, MAX_TOWNS};
use strata_sim::terrain::{hex_distance, Freshwater, Terrain};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Season {
    Spring,
    Summer,
    Harvest,
    Winter,
}

impl Season {
    /// Same split as the macroquad game had: three months each, the year opening in
    /// spring.
    pub fn at(month: u32) -> Self {
        match month % 12 {
            0..=2 => Self::Spring,
            3..=5 => Self::Summer,
            6..=8 => Self::Harvest,
            _ => Self::Winter,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Spring => "Primavera",
            Self::Summer => "Verano",
            Self::Harvest => "Cosecha",
            Self::Winter => "Invierno",
        }
    }

    /// Color multiplier over the whole world, the same tones as the macroquad relief
    /// (`relief::atmosphere::season_tone`), so both games feel the year alike.
    pub fn tone(self) -> Vec3 {
        match self {
            Self::Spring => Vec3::new(0.97, 1.03, 0.97),
            Self::Summer => Vec3::new(1.03, 1.00, 0.94),
            Self::Harvest => Vec3::new(1.05, 0.96, 0.86),
            Self::Winter => Vec3::new(0.90, 0.98, 1.10),
        }
    }

    /// How much snow lies on open ground (0 none, 1 everywhere it can).
    pub fn snow(self) -> f32 {
        if self == Self::Winter {
            1.0
        } else {
            0.0
        }
    }

    /// Palette color of growing fields: green in spring and summer, gold at harvest, bare in winter.
    pub fn field(self) -> &'static str {
        match self {
            Self::Spring => "grass_light",
            Self::Summer => "leaf_light",
            Self::Harvest => "pale_gold",
            Self::Winter => "soil_mid",
        }
    }
}

/// Palette color of fields in a town under drought.
pub const DRY_FIELD: &str = "sand_dark";

/// Everything about the year that changes how the ground is painted. When it changes, the relief
/// is rebuilt; the shader gets the season through its uniforms.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Climate {
    pub season: Season,
    /// The year of the calendar: plants and animals grow with it.
    pub year: u32,
    /// The tiles hamlets stand on, each plus one (0 is none): cleared of trees and crops.
    pub cleared: [u32; MAX_HAMLETS],
    /// Towns whose fields are dry (bad rains or a drought decree).
    pub dry: [bool; MAX_TOWNS],
    /// Whether each town's plaza is paved, which comes with its second hall: in the first era it
    /// is trodden earth.
    pub paved: [bool; MAX_TOWNS],
    /// How each town builds (`scenery::look_of` the era its hall was last rebuilt in): its roads
    /// follow.
    pub looks: [u8; MAX_TOWNS],
    /// Towns with people living in them. Others show no fields and no plaza.
    pub settled: [bool; MAX_TOWNS],
    /// How much of each town's woods stands, in eighths of what its land holds full grown
    /// (`Campaign::forest`): the rest has gone for firewood and timber, or burnt.
    pub woods: [u8; MAX_TOWNS],
    /// What disasters have done to the land, in percent (`blows`): of each town's crops burnt
    /// by the last fire, of its trees left black by it, and of its ground under ash.
    pub scorched: [u8; MAX_TOWNS],
    pub singed: [u8; MAX_TOWNS],
    pub ash: [u8; MAX_TOWNS],
    /// Towns founded in the woods, with too little open land to live on: they have cleared the
    /// trees around their hall (`Climate::biome`).
    pub hewn: [bool; MAX_TOWNS],
}

/// With fewer tiles of dry open land than this, a town clears the woods around it.
const ENOUGH: usize = 30;
/// How far from the hall such a town has cleared them, in tiles.
const HEWN: i32 = 4;
/// What woods become where a town has cleared them: plains.
const PLAINS: u8 = 9;

/// The towns that must clear their woods to have where to build and sow.
pub(crate) fn hewn(terrain: &Terrain) -> [bool; MAX_TOWNS] {
    let mut open = [0; MAX_TOWNS];
    for tile in &terrain.tiles {
        let dry = tile.elevation > terrain.sea_level && tile.freshwater == Freshwater::None;
        if let Some(town) = usize::from(tile.town).checked_sub(1) {
            if dry && matches!(tile.biome, 3 | 4 | 5 | 9) && town < MAX_TOWNS {
                open[town] += 1;
            }
        }
    }
    std::array::from_fn(|town| town < terrain.towns.len() && open[town] < ENOUGH)
}

/// Woods whole: every tree standing.
pub const WOODS: u8 = 8;

/// A town's woods in eighths, never less than one while anything stands.
pub fn woods_of(stock: u64, full: u64) -> u8 {
    if full == 0 || stock >= full {
        return WOODS;
    }
    let eighths = (stock * u64::from(WOODS)).div_ceil(full) as u8;
    eighths.min(WOODS)
}

/// The most hamlets an island can hold: three for each town there can be.
pub const MAX_HAMLETS: usize = 3 * MAX_TOWNS;

impl Climate {
    /// Whether a hamlet stands on this tile.
    pub fn is_cleared(&self, index: usize) -> bool {
        self.cleared.contains(&(index as u32 + 1))
    }

    /// The land of a tile as it is now: its biome, or plains where a town founded in the woods
    /// has cleared them. Whatever builds, sows, grows or paints asks here.
    pub fn biome(&self, terrain: &Terrain, index: usize) -> u8 {
        let tile = &terrain.tiles[index];
        let cleared = matches!(tile.biome, 6 | 8)
            && usize::from(tile.town).checked_sub(1).is_some_and(|town| {
                self.hewn.get(town) == Some(&true)
                    && self.settled.get(town) == Some(&true)
                    && hex_distance(index, terrain.towns[town].tile, terrain.width) <= HEWN
            });
        if cleared {
            PLAINS
        } else {
            tile.biome
        }
    }

    pub fn of(world: &World) -> Self {
        let towns = world.towns();
        let struck = world
            .campaign()
            .map_or_else(Vec::new, |game| blows::struck(game, blows::SINGED));
        // Reads one share of every town in use.
        let shares = |read: &dyn Fn(&Campaign, usize) -> u8| {
            std::array::from_fn(|town| {
                let game = world.campaign().filter(|game| town < game.town_count());
                game.map_or(0, |game| read(game, town))
            })
        };
        let looks = world.campaign().map_or([1; MAX_TOWNS], |game| {
            let eras = Eras::of(game);
            std::array::from_fn(|town| eras.turn(game.day(), renewal::hall(town), None).look)
        });
        Self {
            scorched: shares(&|game, town| blows::scorched(game, town, &struck)),
            singed: shares(&|game, town| blows::singed(game, town, &struck)),
            ash: shares(&blows::ash),
            hewn: world
                .campaign()
                .map_or([false; MAX_TOWNS], |game| hewn(game.terrain())),
            season: Season::at(world.calendar().month),
            year: world.calendar().year,
            paved: looks.map(|look| look > 0),
            looks,
            cleared: {
                let mut cleared = [0; MAX_HAMLETS];
                let hamlets = world
                    .campaign()
                    .map_or(&[][..], |campaign| campaign.hamlets());
                for (slot, hamlet) in cleared.iter_mut().zip(hamlets) {
                    *slot = hamlet.tile as u32 + 1;
                }
                cleared
            },
            // Slots past the towns in use are neither dry nor settled.
            dry: std::array::from_fn(|town| towns.get(town).is_some_and(|t| t.drought())),
            settled: std::array::from_fn(|town| towns.get(town).is_some_and(|t| t.population > 0)),
            // Without the ecology layer, and before a town's woods are first counted, they are whole.
            woods: std::array::from_fn(|town| {
                world
                    .campaign()
                    .filter(|game| game.ecology_enabled() && town < towns.len())
                    .filter(|game| {
                        game.forest_state(town) != strata_sim::campaign::StockState::Unseen
                    })
                    .map_or(WOODS, |game| {
                        let (stock, full) = game.forest(town);
                        woods_of(stock, full)
                    })
            }),
        }
    }

    /// A calm spring with every town settled, for tests and previews.
    pub fn calm() -> Self {
        Self {
            season: Season::Spring,
            year: 0,
            paved: [true; MAX_TOWNS],
            looks: [1; MAX_TOWNS],
            cleared: [0; MAX_HAMLETS],
            dry: [false; MAX_TOWNS],
            settled: [true; MAX_TOWNS],
            woods: [WOODS; MAX_TOWNS],
            scorched: [0; MAX_TOWNS],
            singed: [0; MAX_TOWNS],
            ash: [0; MAX_TOWNS],
            hewn: [false; MAX_TOWNS],
        }
    }

    pub fn field(&self, town: usize) -> &'static str {
        if self.dry[town] {
            DRY_FIELD
        } else {
            self.season.field()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_year_has_four_seasons_of_three_months() {
        let seasons: Vec<Season> = (0..12).map(Season::at).collect();
        for quarter in seasons.chunks(3) {
            assert!(quarter.iter().all(|&s| s == quarter[0]));
        }
        assert_eq!(seasons[0], Season::Spring);
        assert_eq!(seasons[11], Season::Winter);
        assert_eq!(Season::at(12), Season::Spring);
    }

    #[test]
    fn only_winter_brings_snow_and_it_is_the_coldest() {
        for season in [Season::Spring, Season::Summer, Season::Harvest] {
            assert_eq!(season.snow(), 0.0);
            assert!(season.tone().z < Season::Winter.tone().z);
        }
        assert_eq!(Season::Winter.snow(), 1.0);
    }

    #[test]
    fn a_new_campaign_reads_its_climate_from_the_world() {
        let world = World::new_seeded_campaign(
            42,
            1_100,
            strata_sim::campaign::Difficulty::Gentle,
            strata_sim::campaign::CampaignOptions::GAME,
        );
        let climate = Climate::of(&world);
        assert_eq!(climate.season, Season::Spring);
        assert!(climate.settled.iter().any(|&s| s));
        for town in 0..world.town_count() {
            assert_eq!(climate.settled[town], world.towns()[town].population > 0);
            assert_eq!(climate.dry[town], world.towns()[town].drought());
        }
        // Slots past the towns in use are neither settled nor dry.
        for town in world.town_count()..MAX_TOWNS {
            assert!(!climate.settled[town] && !climate.dry[town]);
        }
    }

    #[test]
    fn a_towns_woods_are_counted_in_eighths() {
        assert_eq!(woods_of(100, 100), WOODS);
        assert_eq!(woods_of(250, 100), WOODS);
        assert_eq!(
            woods_of(0, 0),
            WOODS,
            "land that holds no woods has lost none"
        );
        assert_eq!(woods_of(50, 100), 4);
        assert_eq!(woods_of(1, 100), 1, "the last copse still stands");
        assert_eq!(woods_of(0, 100), 0);
        let shares: Vec<u8> = (0..=100).map(|stock| woods_of(stock, 100)).collect();
        assert!(shares.windows(2).all(|pair| pair[0] <= pair[1]));
        // A new game has its woods whole, whether or not they have been counted yet.
        let world = World::new_seeded_campaign(
            42,
            1_100,
            strata_sim::campaign::Difficulty::Gentle,
            strata_sim::campaign::CampaignOptions::GAME,
        );
        assert_eq!(Climate::of(&world).woods, [WOODS; MAX_TOWNS]);
    }
}
