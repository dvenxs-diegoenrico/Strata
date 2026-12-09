use super::{apply_biome, data, fbm, Terrain, Tile};
use crate::rng::{Rng, RngStreams};
use serde::Deserialize;
use std::sync::OnceLock;

const SIZE: usize = 128;
const MID: i32 = SIZE as i32 / 2;
const SEA: u8 = 88;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Geography {
    Dominant,
    Twins,
    Chain,
    Scattered,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Climate {
    Plains,
    Arid,
    Temperate,
    Humid,
    Cold,
}

impl Climate {
    pub fn name(self) -> &'static str {
        match self {
            Self::Plains => "Planicies",
            Self::Arid => "Árido",
            Self::Temperate => "Templado",
            Self::Humid => "Húmedo",
            Self::Cold => "Frío",
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ClimateProfile {
    kind: Climate,
    rainfall: i32,
    warmth: i32,
    latitude: i32,
    wind: i32,
    variation: i32,
    relief_percent: u8,
}

impl Geography {
    pub fn name(self) -> &'static str {
        match self {
            Self::Dominant => "Isla dominante",
            Self::Twins => "Islas gemelas",
            Self::Chain => "Cadena de islas",
            Self::Scattered => "Archipiélago disperso",
        }
    }
}

#[derive(Deserialize)]
struct GeographyData {
    profiles: Vec<Profile>,
}

#[derive(Deserialize)]
struct Profile {
    kind: Geography,
    islets: [i32; 2],
    landforms: Vec<Landform>,
}

#[derive(Clone, Copy, Deserialize)]
struct Landform {
    center: [i32; 2],
    radius: [i32; 2],
    relief: i32,
}

impl Landform {
    fn elevation(self, x: i32, y: i32, coast: i32, ridge: i32) -> i32 {
        let dx = x - self.center[0];
        let dy = y - self.center[1];
        let distance =
            1_000 * dx.pow(2) / self.radius[0].pow(2) + 1_000 * dy.pow(2) / self.radius[1].pow(2);
        if distance >= 1_000 {
            return i32::from(SEA) - 3 - (distance - 1_000) / 15;
        }
        // Uneven erosion cuts bays. Ridge noise affects the higher interior most.
        let slope = self.relief + 24 + coast;
        let upland = ridge * (1_000 - distance) / 1_000;
        i32::from(SEA) + self.relief - slope * distance / 1_000 + upland
    }

    fn separated_from(self, other: Self) -> bool {
        (0..2).any(|axis| {
            (self.center[axis] - other.center[axis]).abs()
                >= self.radius[axis] + other.radius[axis] + 3
        })
    }

    fn orient(&mut self, orientation: i32) {
        if orientation & 1 != 0 {
            self.center.swap(0, 1);
            self.radius.swap(0, 1);
        }
        if orientation & 2 != 0 {
            self.center[0] *= -1;
        }
        if orientation & 4 != 0 {
            self.center[1] *= -1;
        }
    }
}

fn roll(rng: &mut Rng, min: i32, max: i32) -> i32 {
    min + rng
        .next_int((max - min + 1) as u64)
        .expect("valid geography range") as i32
}

fn layout(profile: &Profile, rng: &mut Rng) -> Vec<Landform> {
    let mut landforms = profile.landforms.clone();
    for landform in &mut landforms {
        landform.center[0] += roll(rng, -3, 3);
        landform.center[1] += roll(rng, -2, 2);
        landform.radius[0] += roll(rng, -2, 2);
        landform.radius[1] += roll(rng, -1, 1);
        landform.relief += roll(rng, -5, 5);
    }
    let target = landforms.len() + roll(rng, profile.islets[0], profile.islets[1]) as usize;
    for _ in 0..640 {
        if landforms.len() == target {
            break;
        }
        let radius = [roll(rng, 3, 8), roll(rng, 3, 7)];
        let x_limit = MID - radius[0] - 3;
        let y_limit = MID - radius[1] - 3;
        let islet = Landform {
            center: [roll(rng, -x_limit, x_limit), roll(rng, -y_limit, y_limit)],
            radius,
            relief: roll(rng, 64, 128),
        };
        if landforms.iter().all(|&other| islet.separated_from(other)) {
            landforms.push(islet);
        }
    }
    let orientation = roll(rng, 0, 7);
    for island in &mut landforms {
        island.orient(orientation);
    }
    landforms
}

impl Terrain {
    pub fn world(seed: u32) -> Self {
        Self::generate_geography(seed, false)
    }

    pub fn watersheds(seed: u32) -> Self {
        Self::generate_geography(seed, true)
    }

    fn generate_geography(seed: u32, watersheds: bool) -> Self {
        static DATA: OnceLock<GeographyData> = OnceLock::new();
        let profiles = &DATA
            .get_or_init(|| {
                serde_json::from_str(include_str!("../../../../data/world/geography.json"))
                    .expect("Strata geography data")
            })
            .profiles;
        let mut streams = RngStreams::new(seed.into()).expect("world seed");
        let shape = streams.stream("geography.layout").expect("layout stream");
        let variant = roll(shape, 0, profiles.len() as i32 - 1) as usize;
        let profile = &profiles[variant];
        let landforms = layout(profile, shape);

        let relief = streams.stream("geography.relief").expect("relief stream");
        let (coast_seed, ridge_seed) = (relief.next_u32(), relief.next_u32());
        let climate = streams.stream("geography.climate").expect("climate stream");
        let (rain_seed, heat_seed) = (climate.next_u32(), climate.next_u32());
        let wind = [
            (2, 0),
            (1, 1),
            (0, 2),
            (-1, 1),
            (-2, 0),
            (-1, -1),
            (0, -2),
            (1, -1),
        ][roll(climate, 0, 7) as usize];
        let rainfall = 132 + roll(climate, -19, 19);
        let warmth = 222 + roll(climate, -12, 12);
        let fertility = streams
            .stream("geography.fertility")
            .expect("fertility stream")
            .next_u32();
        let theme = watersheds.then(|| {
            static CLIMATES: OnceLock<Vec<ClimateProfile>> = OnceLock::new();
            let profiles = CLIMATES.get_or_init(|| {
                serde_json::from_str(include_str!("../../../../data/world/climates.json"))
                    .expect("Strata climates")
            });
            let rng = streams
                .stream("hydrology.climate")
                .expect("climate theme stream");
            &profiles[roll(rng, 0, profiles.len() as i32 - 1) as usize]
        });
        let mut map = Self {
            width: SIZE,
            height: SIZE,
            sea_level: SEA,
            geography: Some(profile.kind),
            climate: theme.map(|profile| profile.kind),
            tiles: Vec::with_capacity(SIZE * SIZE),
            towns: Vec::new(),
        };
        for y in 0..SIZE as i32 {
            for x in 0..SIZE as i32 {
                let coast = (fbm(coast_seed, x, y, 17, 4) - 128) * 5 / 4;
                let ridge = (fbm(ridge_seed, x, y, 14, 4) - 128) / 2;
                let (dx, dy) = (x - MID, y - MID);
                let mut elevation = landforms
                    .iter()
                    .map(|land| land.elevation(dx, dy, coast, ridge))
                    .max()
                    .unwrap_or_default()
                    .clamp(0, 255) as u8;
                if let Some(profile) = theme.filter(|_| elevation > SEA) {
                    let relief =
                        u16::from(elevation - SEA) * u16::from(profile.relief_percent) / 100;
                    elevation = SEA + relief.max(1) as u8;
                }
                let h = i32::from(elevation.saturating_sub(SEA)) * 255 / i32::from(255 - SEA);
                let rain_noise = fbm(rain_seed, x, y, 25, 4) - 128;
                let breeze = dx * wind.0 + dy * wind.1;
                let wet = if let Some(profile) = theme {
                    profile.rainfall
                        + (rainfall - 132) / 4
                        + breeze * profile.wind / 8
                        + rain_noise * profile.variation / 8
                        - h / 20
                } else {
                    rainfall + breeze * 3 / 2 + rain_noise * 3 / 2 - h / 20
                };
                let (warmth, latitude) =
                    theme.map_or((warmth, 3), |profile| (profile.warmth, profile.latitude));
                let temp =
                    warmth - dy.abs() * latitude - h / 5 + (fbm(heat_seed, x, y, 31, 3) - 128) / 4;
                let mut tile = Tile {
                    elevation,
                    temperature: temp.clamp(0, 255) as u8,
                    rainfall: wet.clamp(0, 255) as u8,
                    ..Tile::default()
                };
                if elevation > SEA {
                    let jitter =
                        (fbm(fertility, x, y, 9, 3) - 128) * data().0.map.fertility_jitter / 128;
                    apply_biome(&mut tile, h, jitter);
                }
                map.tiles.push(tile);
            }
        }
        let (labels, sizes) = map.land_components();
        let mut has_core = vec![false; sizes.len()];
        for landform in landforms {
            let [x, y] = landform.center.map(|axis| (axis + MID) as usize);
            has_core[labels[y * SIZE + x].expect("landform core is above water")] = true;
        }
        for (tile, label) in map.tiles.iter_mut().zip(labels) {
            if label.is_some_and(|id| !has_core[id]) {
                tile.elevation = SEA;
                tile.biome = 0;
                tile.fertility = 0;
            }
        }
        if watersheds {
            map.add_watersheds(seed);
        }
        map.place_towns();
        if watersheds {
            map.add_town_fisheries();
        }
        map
    }
}
