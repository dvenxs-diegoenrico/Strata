use super::{apply_biome, data, fbm, hex_distance, Terrain, Tile, TownSite, Yields};
use crate::{
    campaign::island_of,
    demo_world::TOWN_COUNT,
    rng::{Rng, RngStreams},
};

const SIZE: usize = 64;
const SEA_LEVEL: u8 = 93;
const SATELLITE_SLOTS: [(i32, i32); 8] = [
    (9, 9),
    (31, 6),
    (54, 9),
    (57, 31),
    (54, 54),
    (31, 57),
    (9, 54),
    (6, 31),
];

struct Island {
    center: (i32, i32),
    radius: (i32, i32),
    relief: i32,
}

impl Island {
    fn elevation(&self, x: i32, y: i32, coast: i32, ridge: i32) -> i32 {
        let (dx, dy) = (x - self.center.0, y - self.center.1);
        let distance =
            1_000 * dx * dx / self.radius.0.pow(2) + 1_000 * dy * dy / self.radius.1.pow(2);
        // The outer ellipse bounds each island, leaving a channel even on the highest shores.
        if distance >= 1_000 {
            return i32::from(SEA_LEVEL) - 1 - (distance - 1_000) / 12;
        }
        let slope = self.relief + 19 + coast;
        let interior = ridge * (1_000 - distance) / 1_000;
        i32::from(SEA_LEVEL) + self.relief + interior - distance * slope / 1_000
    }
}

fn draw(rng: &mut Rng, bound: u64) -> i32 {
    rng.next_int(bound).expect("nonzero world generation bound") as i32
}

impl Terrain {
    pub fn archipelago(seed: u32) -> Self {
        let mut rng = RngStreams::new(seed.into()).expect("a u32 is a valid seed");
        let shape = rng.stream("archipelago.shape").expect("shape stream");
        let mut islands = vec![Island {
            center: (30 + draw(shape, 3), 30 + draw(shape, 3)),
            radius: (15 + draw(shape, 4), 15 + draw(shape, 4)),
            relief: 140,
        }];
        let mut slots = SATELLITE_SLOTS;
        for i in (1..slots.len()).rev() {
            slots.swap(i, draw(shape, (i + 1) as u64) as usize);
        }
        let count = 5 + draw(shape, 4) as usize;
        for &(x, y) in &slots[..count] {
            let jitter = |rng: &mut Rng, coordinate| match coordinate {
                31 => coordinate + draw(rng, 15) - 7,
                9 | 54 => coordinate + draw(rng, 5) - 2,
                _ => coordinate,
            };
            islands.push(Island {
                center: (jitter(shape, x), jitter(shape, y)),
                radius: (3 + draw(shape, 3), 3 + draw(shape, 3)),
                relief: 85 + draw(shape, 50),
            });
        }
        let climate = rng.stream("archipelago.climate").expect("climate stream");
        let (wind_x, wind_y) = [
            (3, 0),
            (0, 3),
            (-3, 0),
            (0, -3),
            (2, 2),
            (-2, 2),
            (2, -2),
            (-2, -2),
        ][draw(climate, 8) as usize];
        let rain_seed = climate.next_u32();
        let relief = rng.stream("archipelago.relief").expect("relief stream");
        let coast_seed = relief.next_u32();
        let ridge_seed = relief.next_u32();
        let fertility_seed = rng
            .stream("archipelago.fertility")
            .expect("fertility stream")
            .next_u32();
        let jitter = data().0.map.fertility_jitter;
        let mut map = Self {
            width: SIZE,
            height: SIZE,
            sea_level: SEA_LEVEL,
            geography: None,
            climate: None,
            tiles: Vec::with_capacity(SIZE * SIZE),
            towns: Vec::with_capacity(TOWN_COUNT),
        };
        for y in 0..SIZE as i32 {
            for x in 0..SIZE as i32 {
                let coast = (fbm(coast_seed, x, y, 8, 3) - 128) / 2;
                let ridge = (fbm(ridge_seed, x, y, 6, 3) - 128) / 3;
                let elevation = islands
                    .iter()
                    .map(|island| island.elevation(x, y, coast, ridge))
                    .max()
                    .expect("the main island is always present")
                    .clamp(0, 255) as u8;
                let height = i32::from(elevation.saturating_sub(SEA_LEVEL)) * 255
                    / i32::from(255 - SEA_LEVEL);
                let temperature = (200 - (y - 31).abs() * 3 - height / 5).clamp(0, 255);
                let rain = 125
                    + ((x - 31) * wind_x + (y - 31) * wind_y) * 2
                    + (fbm(rain_seed, x, y, 12, 3) - 128) / 3;
                let mut tile = Tile {
                    elevation,
                    temperature: temperature as u8,
                    rainfall: rain.clamp(0, 255) as u8,
                    ..Tile::default()
                };
                if elevation > SEA_LEVEL {
                    let fertility = (fbm(fertility_seed, x, y, 7, 2) - 128) * jitter / 128;
                    apply_biome(&mut tile, height, fertility);
                }
                map.tiles.push(tile);
            }
        }
        // Drop any isolated coastal slivers that do not connect to a seeded island core.
        let (components, sizes) = map.land_components();
        let mut cores = vec![false; sizes.len()];
        for island in &islands {
            let (x, y) = island.center;
            cores[components[y as usize * SIZE + x as usize].expect("island core is land")] = true;
        }
        for (tile, component) in map.tiles.iter_mut().zip(components) {
            if component.is_some_and(|id| !cores[id]) {
                tile.elevation = SEA_LEVEL;
                tile.biome = 0;
                tile.fertility = 0;
            }
        }
        map.place_towns();
        map
    }

    /// Label connected land using the same six neighbors as town distance.
    pub fn land_components(&self) -> (Vec<Option<usize>>, Vec<usize>) {
        let mut labels = vec![None; self.tiles.len()];
        let mut sizes = Vec::new();
        let mut pending = Vec::new();
        for (start, tile) in self.tiles.iter().enumerate() {
            if tile.biome == 0 || labels[start].is_some() {
                continue;
            }
            let id = sizes.len();
            let mut size = 0;
            labels[start] = Some(id);
            pending.push(start);
            while let Some(index) = pending.pop() {
                size += 1;
                let (x, y) = (index % self.width, index / self.width);
                let diagonal = if y % 2 == 0 { -1 } else { 1 };
                for (dx, dy) in [
                    (-1, 0),
                    (1, 0),
                    (0, -1),
                    (0, 1),
                    (diagonal, -1),
                    (diagonal, 1),
                ] {
                    let (Some(x), Some(y)) = (x.checked_add_signed(dx), y.checked_add_signed(dy))
                    else {
                        continue;
                    };
                    if x < self.width && y < self.height {
                        let neighbor = y * self.width + x;
                        if self.tiles[neighbor].biome != 0 && labels[neighbor].is_none() {
                            labels[neighbor] = Some(id);
                            pending.push(neighbor);
                        }
                    }
                }
            }
            sizes.push(size);
        }
        (labels, sizes)
    }

    pub(super) fn place_towns(&mut self) {
        let (labels, sizes) = self.land_components();
        let main = (0..sizes.len())
            .max_by_key(|&id| sizes[id])
            .expect("main island");
        let mut islands: Vec<_> = (0..sizes.len()).filter(|&id| id != main).collect();
        let rules = &data().0.map.towns;
        let (width, height) = (self.width, self.height);
        let varied = self.geography.is_some();
        let distance = |a, b| hex_distance(a, b, width);
        let around = |tile: usize| {
            let x = (tile % width) as i32;
            let y = (tile / width) as i32;
            let radius = rules.radius;
            ((y - radius).max(0)..=(y + radius).min(height as i32 - 1))
                .flat_map(move |row| {
                    ((x - radius - 1).max(0)..=(x + radius + 1).min(width as i32 - 1))
                        .map(move |col| row as usize * width + col as usize)
                })
                .filter(move |&other| distance(tile, other) <= radius)
        };
        let food: Vec<_> = self
            .tiles
            .iter()
            .map(|tile| {
                let potential = tile.yields();
                potential.food + potential.freshwater_food
            })
            .collect();
        let mut island_food = vec![0u32; sizes.len()];
        for (&component, food) in labels.iter().zip(&food) {
            if let Some(id) = component {
                island_food[id] += food;
            }
        }
        islands.sort_by_key(|&id| (std::cmp::Reverse(island_food[id]), id));
        islands.insert(0, main);
        let mut sites: [Option<TownSite>; TOWN_COUNT] = [None; TOWN_COUNT];
        let mut towns: Vec<_> = (0..TOWN_COUNT).collect();
        // Reserve the two ports before spacing out the settlements on the main island.
        towns.sort_by_key(|&town| island_of(town) == 0);
        for town in towns {
            let island = island_of(town);
            let component = Some(islands[island]);
            let prefers_water = self.climate.is_some() && town == 0;
            let (tile, coastal, _, _) = (0..self.tiles.len())
                .filter(|&tile| {
                    labels[tile] == component
                        && sites.iter().flatten().all(|site| {
                            if varied {
                                labels[site.tile] != component || distance(site.tile, tile) >= 16
                            } else {
                                distance(site.tile, tile) >= rules.min_spacing
                            }
                        })
                })
                .map(|tile| {
                    let mut total = 0;
                    let mut coastal = false;
                    let mut wet_fields = false;
                    for neighbor in around(tile) {
                        if labels[neighbor] == component {
                            total += food[neighbor];
                            wet_fields |= prefers_water
                                && food[neighbor] > 0
                                && self.tiles[neighbor].freshwater_distance.is_some();
                        } else if self.tiles[neighbor].is_sea() && distance(neighbor, tile) == 1 {
                            coastal = true;
                        }
                    }
                    (tile, coastal, total, wet_fields)
                })
                .max_by_key(|&(tile, coastal, total, wet_fields)| {
                    (
                        total > 0,
                        wet_fields,
                        island > 0 && coastal,
                        total,
                        std::cmp::Reverse(tile),
                    )
                })
                .expect("each seeded island fits its starting settlements");
            sites[town] = Some(TownSite {
                tile,
                land_points: 0,
                coastal,
                yields: Yields::default(),
            });
        }
        self.towns.extend(sites.into_iter().flatten());
        for (town, site) in self.towns.iter().enumerate() {
            for tile in around(site.tile).filter(|&tile| labels[tile] == labels[site.tile]) {
                self.tiles[tile].town = town as u8 + 1;
            }
        }
        self.total_yields();
    }
}
