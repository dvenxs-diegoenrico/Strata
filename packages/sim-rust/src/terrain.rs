//! Seeded hex maps. The original generator is retained for older replays.
use serde::Deserialize;
use std::sync::OnceLock;

mod archipelago;
mod geography;
mod hydrology;

pub use geography::{Climate, Geography};
pub use hydrology::{Freshwater, WaterAccess};

/// The fewest tiles a chartered town starts with, its own included.
const CHARTER_LAND: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MapRules {
    Original,
    Archipelago,
    Varied,
    Watersheds,
    RiverClimate,
    Settlement,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tile {
    pub elevation: u8,
    pub temperature: u8,
    pub rainfall: u8,
    pub biome: u8,
    pub fertility: u8,
    pub town: u8,
    pub freshwater: Freshwater,
    pub freshwater_distance: Option<u8>,
    pub fish: u8,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Yields {
    pub food: u32,
    pub freshwater_food: u32,
    pub fish: u32,
    pub wood: u32,
    pub stone: u32,
    pub metal: u32,
    pub salt: u32,
}

impl Yields {
    fn add(&mut self, other: Self) {
        self.food += other.food;
        self.freshwater_food += other.freshwater_food;
        self.fish += other.fish;
        self.wood += other.wood;
        self.stone += other.stone;
        self.metal += other.metal;
        self.salt += other.salt;
    }
}

impl Tile {
    pub fn is_sea(&self) -> bool {
        self.biome == 0 && self.freshwater == Freshwater::None
    }

    /// Potential in points. Water contributes separately from soil and minerals.
    pub fn yields(&self) -> Yields {
        let fish = u32::from(self.fish);
        let Some(index) = self.biome.checked_sub(1) else {
            return Yields {
                fish,
                ..Yields::default()
            };
        };
        let biome = &data().1.biomes[usize::from(index)];
        let [wood, stone, metal] = biome.resources;
        let food = u32::from(self.fertility) * biome.grain_permille / 1_000;
        let water_pct = self
            .freshwater_distance
            .and_then(|steps| [30, 26, 20, 14, 8].get(usize::from(steps)).copied())
            .unwrap_or(0);
        let arable = food + biome.irrigable_grain;
        Yields {
            food,
            freshwater_food: (arable * water_pct).div_ceil(100),
            fish,
            wood,
            stone,
            metal,
            salt: biome.salt,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TownSite {
    pub tile: usize,
    pub land_points: u32,
    pub coastal: bool,
    pub yields: Yields,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Terrain {
    pub width: usize,
    pub height: usize,
    pub sea_level: u8,
    pub geography: Option<Geography>,
    pub climate: Option<Climate>,
    pub tiles: Vec<Tile>,
    pub towns: Vec<TownSite>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Settings {
    width: usize,
    height: usize,
    sea_percent: usize,
    noise_cell: i32,
    octaves: u32,
    island_falloff: i32,
    temperature: Temperature,
    fertility_jitter: i32,
    towns: SiteSettings,
}

#[derive(Deserialize)]
struct Temperature {
    equator: i32,
    pole: i32,
    lapse: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SiteSettings {
    count: usize,
    min_spacing: i32,
    radius: i32,
    min_land_points: u32,
}

#[derive(Deserialize)]
struct WorldData {
    map: Settings,
}

#[derive(Deserialize)]
struct Biomes {
    biomes: Vec<Biome>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Biome {
    height: [i32; 2],
    temperature: [i32; 2],
    rainfall: [i32; 2],
    fertility: i32,
    grain_permille: u32,
    resources: [u32; 3],
    #[serde(default)]
    salt: u32,
    #[serde(default)]
    irrigable_grain: u32,
}

fn data() -> &'static (WorldData, Biomes) {
    static SETTINGS: OnceLock<(WorldData, Biomes)> = OnceLock::new();
    SETTINGS.get_or_init(|| {
        (
            serde_json::from_str(include_str!("../../../data/world/world.json"))
                .expect("Strata world data"),
            serde_json::from_str(include_str!("../../../data/world/terrain.json"))
                .expect("Strata terrain data"),
        )
    })
}

fn apply_biome(tile: &mut Tile, height: i32, jitter: i32) {
    let fits = |range: [i32; 2], value: i32| (range[0]..=range[1]).contains(&value);
    let biomes = &data().1.biomes;
    let index = biomes
        .iter()
        .position(|biome| {
            fits(biome.height, height)
                && fits(biome.temperature, i32::from(tile.temperature))
                && fits(biome.rainfall, i32::from(tile.rainfall))
        })
        .unwrap_or(biomes.len() - 1);
    tile.biome = index as u8 + 1;
    tile.fertility = (biomes[index].fertility + jitter).clamp(0, 100) as u8;
}

fn hash2(seed: u32, x: u32, y: u32, salt: u32) -> u32 {
    let mut h = seed.wrapping_mul(0x9e3779b1)
        ^ x.wrapping_mul(0x85ebca6b)
        ^ y.wrapping_mul(0xc2b2ae35)
        ^ salt.wrapping_add(1).wrapping_mul(0x27d4eb2f);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a2d39);
    h ^ (h >> 15)
}

fn noise(seed: u32, x: i32, y: i32, cell: i32, octave: u32) -> i32 {
    let (ix, iy) = ((x / cell) as u32, (y / cell) as u32);
    let smooth = |t: i32| t * t * (3072 - 2 * t) / 1_048_576;
    let sx = smooth(x % cell * 1024 / cell);
    let sy = smooth(y % cell * 1024 / cell);
    let lerp = |a: i32, b: i32, s: i32| a + ((b - a) * s).div_euclid(1024);
    let lattice = |x, y| (hash2(seed, x, y, octave) >> 22) as i32;
    let top = lerp(lattice(ix, iy), lattice(ix + 1, iy), sx);
    let bottom = lerp(lattice(ix, iy + 1), lattice(ix + 1, iy + 1), sx);
    lerp(top, bottom, sy)
}

fn fbm(seed: u32, x: i32, y: i32, cell: i32, octaves: u32) -> i32 {
    let mut sum = 0;
    let mut weights = 0;
    for octave in 0..octaves {
        let weight = 1 << (octaves - 1 - octave);
        sum += weight * noise(seed, x, y, (cell >> octave).max(1), octave);
        weights += weight;
    }
    (sum / weights / 4).min(255)
}

pub fn hex_distance(a: usize, b: usize, width: usize) -> i32 {
    let axial = |i| {
        let row = (i / width) as i32;
        ((i % width) as i32 - (row - (row & 1)) / 2, row)
    };
    let (aq, ar) = axial(a);
    let (bq, br) = axial(b);
    let (q, r) = (aq - bq, ar - br);
    q.abs().max(r.abs()).max((q + r).abs())
}

impl Terrain {
    pub fn generate(seed: u64) -> Self {
        let (world, _) = data();
        let settings = &world.map;
        let (width, height) = (settings.width, settings.height);
        let n = width * height;
        let mut map = Self {
            width,
            height,
            sea_level: 0,
            geography: None,
            climate: None,
            tiles: vec![Tile::default(); n],
            towns: Vec::new(),
        };
        let [height_seed, temp_seed, rain_seed, fert_seed] =
            [1, 2, 3, 4].map(|salt| hash2(seed as u32, (seed >> 32) as u32, salt, 0x6d617021));
        let coords = |i: usize| ((i % width) as i32, (i / width) as i32);
        let latitude = |coordinate: i32, range: i32| (2 * coordinate - range).abs() * 1_000 / range;
        let mut elevations = [0usize; 256];
        for (i, tile) in map.tiles.iter_mut().enumerate() {
            let (x, y) = coords(i);
            let dx = latitude(x, width as i32 - 1);
            let dy = latitude(y, height as i32 - 1);
            let dist = (dx * dx + dy * dy) / 1_000;
            tile.elevation = (fbm(height_seed, x, y, settings.noise_cell, settings.octaves)
                - dist * settings.island_falloff / 2_000)
                .clamp(0, 255) as u8;
            elevations[tile.elevation as usize] += 1;
        }
        let mut water = 0;
        for (level, count) in elevations.into_iter().enumerate() {
            water += count;
            if water >= n * settings.sea_percent / 100 {
                map.sea_level = level as u8;
                break;
            }
        }
        let mut points = vec![0u32; n];
        for (i, tile) in map.tiles.iter_mut().enumerate() {
            let (x, y) = coords(i);
            let h = i32::from(tile.elevation.saturating_sub(map.sea_level)) * 255
                / (255 - i32::from(map.sea_level)).max(1);
            let lat = latitude(y, height as i32 - 1);
            let t = &settings.temperature;
            let room = (fbm(temp_seed, x, y, settings.noise_cell * 2, 2) - 128).div_euclid(4);
            let temperature = (t.equator - (t.equator - t.pole) * lat / 1_000 + room
                - t.lapse * h / 255)
                .clamp(0, 255);
            let rain = fbm(rain_seed, x, y, settings.noise_cell, settings.octaves);
            tile.temperature = temperature as u8;
            tile.rainfall = rain as u8;
            if tile.elevation <= map.sea_level {
                continue;
            }
            let jitter = ((fbm(fert_seed, x, y, (settings.noise_cell >> 1).max(2), 2) - 128)
                * settings.fertility_jitter)
                .div_euclid(128);
            apply_biome(tile, h, jitter);
            points[i] = tile.yields().food;
        }
        let params = &settings.towns;
        let within = |i: usize, radius: i32| {
            let (x, y) = coords(i);
            let left = (x - radius - 1).max(0);
            let right = (x + radius + 1).min(width as i32 - 1);
            ((y - radius).max(0)..=(y + radius).min(height as i32 - 1))
                .flat_map(move |row| {
                    (left..=right).map(move |col| row as usize * width + col as usize)
                })
                .filter(move |&tile| hex_distance(i, tile, width) <= radius)
        };
        let scores: Vec<u32> = (0..n)
            .map(|i| {
                if map.tiles[i].biome == 0 {
                    return 0;
                }
                within(i, params.radius).map(|j| points[j]).sum()
            })
            .collect();
        while map.towns.len() < params.count {
            let found = (0..n)
                .filter(|&i| {
                    scores[i] >= params.min_land_points
                        && map
                            .towns
                            .iter()
                            .all(|site| hex_distance(site.tile, i, width) >= params.min_spacing)
                })
                .max_by_key(|&i| (scores[i], std::cmp::Reverse(i)));
            let Some(tile) = found else { break };
            map.towns.push(TownSite {
                tile,
                land_points: 0,
                coastal: within(tile, 1).any(|i| map.tiles[i].biome == 0),
                yields: Yields::default(),
            });
        }
        let mut nearest = vec![i32::MAX; n];
        for (index, town) in map.towns.iter().enumerate() {
            for j in within(town.tile, params.radius) {
                let distance = hex_distance(town.tile, j, width);
                if map.tiles[j].biome != 0 && distance < nearest[j] {
                    nearest[j] = distance;
                    map.tiles[j].town = index as u8 + 1;
                }
            }
        }
        map.total_yields();
        map
    }

    pub(crate) fn puerto_candidates(&self, labels: &[Option<usize>]) -> Vec<bool> {
        let island = labels[self.towns[0].tile];
        let spacing = data().0.map.towns.radius * 2 + 1;
        self.tiles
            .iter()
            .zip(labels)
            .enumerate()
            .map(|(index, (tile, &component))| {
                tile.biome > 2
                    && tile.freshwater == Freshwater::None
                    && component == island
                    && self.towns[1..].iter().all(|site| {
                        labels[site.tile] != island
                            || hex_distance(index, site.tile, self.width) >= spacing
                    })
            })
            .collect()
    }

    pub(crate) fn move_puerto(&mut self, index: usize) -> Result<(), &'static str> {
        let (labels, _) = self.land_components();
        if !self
            .puerto_candidates(&labels)
            .get(index)
            .copied()
            .unwrap_or(false)
        {
            return Err("Busca tierra habitable en la isla principal, lejos de otros pueblos.");
        }
        let radius = data().0.map.towns.radius;
        let coastal = self.neighbors(index).any(|i| self.tiles[i].is_sea());
        self.towns[0].tile = index;
        self.towns[0].coastal = coastal;
        for (i, tile) in self.tiles.iter_mut().enumerate() {
            if tile.town == 1 {
                tile.town = 0;
            }
            if tile.town == 0
                && labels[i] == labels[index]
                && hex_distance(index, i, self.width) <= radius
            {
                tile.town = 1;
            }
        }
        for town in &mut self.towns {
            town.yields = Yields::default();
        }
        self.total_yields();
        self.add_town_fisheries();
        Ok(())
    }

    /// A hamlet of `parent` becomes a town at `tile`: it takes the tiles of the parent's
    /// territory that lie nearer to it than to the parent's centre, and both towns' yields are
    /// counted again. Returns the new town's number.
    pub(crate) fn split_town(&mut self, parent: usize, tile: usize) -> usize {
        let town = self.towns.len();
        let centre = self.towns[parent].tile;
        let width = self.width;
        let coastal = self.neighbors(tile).any(|i| self.tiles[i].is_sea());
        for (index, land) in self.tiles.iter_mut().enumerate() {
            if usize::from(land.town) == parent + 1
                && hex_distance(index, tile, width) < hex_distance(index, centre, width)
            {
                land.town = town as u8 + 1;
            }
        }
        self.tiles[tile].town = town as u8 + 1;
        self.spare_land(parent, town, tile, centre);
        self.towns.push(TownSite {
            tile,
            land_points: 0,
            coastal,
            yields: Yields::default(),
        });
        for site in &mut self.towns {
            site.yields = Yields::default();
        }
        self.total_yields();
        self.add_town_fisheries();
        town
    }

    /// No town lives off the tile it stands on: where the mother town's centre is as near as the
    /// hamlet to everything around, she gives the nearest of what is left to her.
    fn spare_land(&mut self, parent: usize, town: usize, tile: usize, centre: usize) {
        let owned = |tiles: &[Tile], by: usize| {
            let theirs = tiles.iter().enumerate();
            let theirs = theirs.filter(|(_, land)| usize::from(land.town) == by + 1);
            theirs.map(|(index, _)| index).collect::<Vec<_>>()
        };
        let missing = CHARTER_LAND.saturating_sub(owned(&self.tiles, town).len());
        let mut near = owned(&self.tiles, parent);
        near.retain(|&index| index != centre);
        near.sort_by_key(|&index| (hex_distance(index, tile, self.width), index));
        for index in near.into_iter().take(missing) {
            self.tiles[index].town = town as u8 + 1;
        }
    }

    pub(crate) fn adjacent_fish(&self, index: usize) -> Option<u32> {
        self.neighbors(index)
            .map(|tile| u32::from(self.tiles[tile].fish))
            .max()
    }

    fn total_yields(&mut self) {
        for tile in &self.tiles {
            if let Some(owner) = tile.town.checked_sub(1) {
                self.towns[usize::from(owner)].yields.add(tile.yields());
            }
        }
        for town in &mut self.towns {
            town.land_points = town.yields.food;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn land(terrain: &Terrain, town: usize) -> usize {
        let owned = |tile: &&Tile| usize::from(tile.town) == town + 1;
        terrain.tiles.iter().filter(owned).count()
    }

    /// A mother town that already gave land away can have a hamlet with nothing of its own around
    /// (island 4 had one with a single tile): wherever its hamlets stand (`data/world/hamlets.json`:
    /// two tiles apart or more), each charter leaves both with land and loses no tile.
    #[test]
    fn a_chartered_town_never_starts_with_the_tile_it_stands_on_alone() {
        let map = Terrain::watersheds(4);
        for parent in 0..map.towns.len() {
            let centre = map.towns[parent].tile;
            let sites = |terrain: &Terrain, taken: &[usize]| -> Vec<usize> {
                let free = |&i: &usize| {
                    usize::from(terrain.tiles[i].town) == parent + 1
                        && taken
                            .iter()
                            .all(|&t| hex_distance(i, t, terrain.width) >= 2)
                };
                (0..terrain.tiles.len()).filter(free).collect()
            };
            for first in sites(&map, &[centre]) {
                let mut once = map.clone();
                let elder = once.split_town(parent, first);
                let before = land(&once, parent);
                for second in sites(&once, &[centre, first]) {
                    let mut twice = once.clone();
                    let town = twice.split_town(parent, second);
                    let taken = land(&twice, town);
                    assert!(taken >= 3, "{first}, then {second}: {taken}");
                    assert_eq!(land(&twice, parent) + taken, before);
                    assert_eq!(land(&twice, elder), land(&once, elder));
                    let whose = |index: usize| usize::from(twice.tiles[index].town) - 1;
                    assert_eq!((whose(second), whose(centre)), (town, parent));
                }
            }
        }
    }
}
