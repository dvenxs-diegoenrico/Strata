//! Integer port of the original seeded hex map.
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tile {
    pub elevation: u8,
    pub temperature: u8,
    pub rainfall: u8,
    pub biome: u8,
    pub fertility: u8,
    pub town: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TownSite {
    pub tile: usize,
    pub land_points: u32,
    pub coastal: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Terrain {
    pub width: usize,
    pub height: usize,
    pub sea_level: u8,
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
        static SETTINGS: OnceLock<(WorldData, Biomes)> = OnceLock::new();
        let (world, terrain) = SETTINGS.get_or_init(|| {
            (
                serde_json::from_str(include_str!("../../../data/world/world.json"))
                    .expect("Strata world data"),
                serde_json::from_str(include_str!("../../../data/world/terrain.json"))
                    .expect("Strata terrain data"),
            )
        });
        let settings = &world.map;
        let (width, height) = (settings.width, settings.height);
        let n = width * height;
        let mut map = Self {
            width,
            height,
            sea_level: 0,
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
            let fits = |range: [i32; 2], value| (range[0]..=range[1]).contains(&value);
            let index = terrain
                .biomes
                .iter()
                .position(|b| {
                    fits(b.height, h) && fits(b.temperature, temperature) && fits(b.rainfall, rain)
                })
                .unwrap_or(terrain.biomes.len() - 1);
            let biome = &terrain.biomes[index];
            tile.biome = index as u8 + 1;
            let jitter = ((fbm(fert_seed, x, y, (settings.noise_cell >> 1).max(2), 2) - 128)
                * settings.fertility_jitter)
                .div_euclid(128);
            tile.fertility = (biome.fertility + jitter).clamp(0, 100) as u8;
            points[i] = u32::from(tile.fertility) * biome.grain_permille / 1_000;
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
        for (tile, points) in map.tiles.iter().zip(points) {
            if tile.town > 0 {
                map.towns[tile.town as usize - 1].land_points += points;
            }
        }
        map
    }
}
