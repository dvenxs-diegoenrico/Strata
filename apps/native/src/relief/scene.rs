use macroquad::prelude::*;
use strata_sim::{
    demo_world::TOWN_COUNT,
    terrain::{Freshwater, Terrain},
};

use super::{OWNER, TOWN_POINTS};
use crate::island::{texture_uv, Island, OPEN_SEA};

const MARGIN: i32 = 16;
const WATER: &str = "water_coastal_origins_deep-a_base";
const SHALLOW: &str = "water_coastal_origins_shallow-a_base";
const BEACH: &str = "terrain_coastal_origins_beach-a_base";
const ROCK: &str = "terrain_highland_origins_scree-a_base";
const MEADOW: &str = "terrain_woodland_origins_meadow-a_base";
const ROAD: &str = "terrain_riverine_village_road-cross_intact";
const FIELD: &str = "terrain_farmland_village_fertile-a_base";
const FOREST: &str = "vegetation_woodland_origins_forest-a_base";
const TREE: &str = "vegetation_woodland_origins_tree-a_base";
const TREE_DARK: &str = "vegetation_woodland_origins_tree-b_base";
const EDGES: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
const HOUSES: [&str; 4] = [
    "building_coastal_village_house-a_intact",
    "building_highland_village_house-b_intact",
    "building_riverine_village_house-c_intact",
    "building_ashland_village_house-d_intact",
];

pub(super) struct Scenery {
    pub local: Vec2,
    pub source: Rect,
    pub size: f32,
    pub building: bool,
}

#[derive(Clone, Copy)]
struct Tile<'a> {
    sprite: &'a str,
    height: f32,
    uv: [usize; 4],
    crop: Option<[usize; 2]>,
    owner: Option<usize>,
}

impl<'a> Tile<'a> {
    fn new(sprite: &'a str, height: f32, owner: Option<usize>) -> Self {
        Self {
            sprite,
            height,
            owner,
            uv: [0, 1, 2, 3],
            crop: None,
        }
    }
}

pub(super) struct Scene {
    pub frame: [Vec<Mesh>; 4],
    pub territories: Mesh,
    /// White winter cover over dry land; drawn only in the cold season.
    pub snow: Mesh,
    pub dry_ground: [Mesh; TOWN_COUNT],
    pub scenery: Vec<Scenery>,
    pub towns: [Vec2; TOWN_COUNT],
    pub size: Vec2,
    pub illustrated: bool,
    pub sea_lanes: Option<crate::sea_routes::SeaLanes>,
    height: Vec<f32>,
    highest: f32,
}

impl Scene {
    pub fn illustrated(island: &Island) -> Self {
        let layout = island.layout();
        let size = vec2(layout.size[0] as f32, layout.size[1] as f32);
        let towns = TOWN_POINTS.map(|(x, y)| size * vec2(x, y));
        let mut scene = Self::compile(island, size, towns, true, |x, y| {
            let cell = vec2(x as f32 + 0.5, y as f32 + 0.5);
            let Some(index) = (x >= 0 && y >= 0 && x < size.x as i32 && y < size.y as i32)
                .then(|| y as usize * layout.size[0] + x as usize)
            else {
                return Tile::new(OPEN_SEA, 0.0, None);
            };
            let (id, tl, tr, br, bl, _) = layout.cells[index];
            let sprite = &layout.tiles[id];
            let height =
                illustrated_height(sprite, cell.distance(Vec2::from(layout.volcano)) * 0.5);
            let owner = (height > 0.0 && !sprite.starts_with("water"))
                .then(|| nearest_town(cell, &towns))
                .filter(|&town| cell.distance(towns[town]) < 4.8);
            Tile {
                sprite,
                height,
                owner,
                uv: [tl, tr, br, bl],
                crop: layout.crop(index),
            }
        });
        scene
            .scenery
            .extend(layout.props.iter().map(|prop| Scenery {
                local: vec2(prop.x, prop.y),
                source: island.frame(&prop.sprite, 0),
                size: prop.s * 1.32,
                building: false,
            }));
        scene
            .scenery
            .extend(layout.buildings.iter().map(|house| Scenery {
                local: vec2(house.x + 0.5, house.y + 0.5),
                source: island.frame(&house.sprites[&house.state], 0),
                size: 1.52,
                building: true,
            }));
        scene
    }

    pub fn seeded(
        island: &Island,
        terrain: &Terrain,
        seed: u32,
        has_sea_lanes: bool,
        show_puerto: bool,
    ) -> Self {
        let size = vec2(terrain.width as f32, terrain.height as f32);
        let offset = |id| {
            vec2(
                (id % terrain.width) as f32 + 0.5,
                (id / terrain.width) as f32 + 0.5,
            )
        };
        let towns = std::array::from_fn(|town| {
            terrain
                .towns
                .get(town)
                .map(|site| offset(site.tile))
                .unwrap_or_else(|| {
                    let (x, y) = TOWN_POINTS[town];
                    let intended = vec2(x, y) * size;
                    terrain
                        .tiles
                        .iter()
                        .enumerate()
                        .filter(|(_, tile)| tile.biome != 0)
                        .map(|(id, _)| offset(id))
                        .min_by(|a, b| {
                            a.distance_squared(intended)
                                .total_cmp(&b.distance_squared(intended))
                        })
                        .unwrap_or(intended)
                })
        });
        let mut scene = Self::compile(island, size, towns, false, |x, y| {
            let Some(index) = (x >= 0 && y >= 0 && x < size.x as i32 && y < size.y as i32)
                .then(|| y as usize * terrain.width + x as usize)
            else {
                return Tile::new(WATER, 0.0, None);
            };
            let tile = &terrain.tiles[index];
            let relative = tile.elevation.saturating_sub(terrain.sea_level);
            let height = if tile.is_sea() {
                0.0
            } else {
                let relief = f32::from(relative);
                let elevation = relief * 0.026 + (relief - 78.0).max(0.0) * 0.092;
                0.17 + (elevation / 0.16).floor() * 0.16
            };
            let hash = scatter(seed, index);
            let sprite = match (tile.biome, relative) {
                _ if tile.freshwater != Freshwater::None => SHALLOW,
                (0, _) if terrain.sea_level.saturating_sub(tile.elevation) < 4 => SHALLOW,
                (0, _) => WATER,
                (_, 0..=3) => BEACH,
                (1 | 2 | 3, _) => ROCK,
                (4, _) => BEACH,
                (6 | 7 | 8, _) => FOREST,
                (_, _)
                    if tile.town > 0
                        && (show_puerto || tile.town != 1)
                        && tile.fertility > 58
                        && hash % 7 < 2 =>
                {
                    FIELD
                }
                _ => MEADOW,
            };
            let owner = tile
                .town
                .checked_sub(1)
                .map(usize::from)
                .filter(|&town| show_puerto || town != 0);
            Tile::new(sprite, height, owner)
        });
        if has_sea_lanes {
            scene.sea_lanes = Some(crate::sea_routes::generated_paths(terrain));
        }

        for (index, tile) in terrain.tiles.iter().enumerate() {
            let chance = scatter(seed, index);
            let p = offset(index);
            if matches!(tile.biome, 6 | 7 | 8)
                && tile.freshwater == Freshwater::None
                && chance % 6 == 0
                && scene.towns.iter().all(|town| town.distance(p) > 2.35)
            {
                scene.scenery.push(Scenery {
                    local: p,
                    source: island.frame(if chance % 2 == 0 { TREE } else { TREE_DARK }, 0),
                    size: 1.25 + (chance % 5) as f32 * 0.09,
                    building: false,
                });
            }
        }
        for (town, &site) in scene.towns.iter().enumerate() {
            if town == 0 && !show_puerto {
                continue;
            }
            for (i, delta) in [
                vec2(-0.85, -0.55),
                vec2(0.66, -0.82),
                vec2(1.18, 0.59),
                vec2(-0.74, 0.86),
            ]
            .into_iter()
            .enumerate()
            {
                let local = site + delta;
                if scene.ground(local) > 0.0 {
                    scene.scenery.push(Scenery {
                        local,
                        source: island.frame(HOUSES[(town + i) % HOUSES.len()], 0),
                        size: 1.52,
                        building: true,
                    });
                }
            }
        }
        scene
    }

    fn compile<'a>(
        island: &Island,
        size: Vec2,
        towns: [Vec2; TOWN_COUNT],
        illustrated: bool,
        tile_at: impl Fn(i32, i32) -> Tile<'a>,
    ) -> Self {
        let width = size.x as i32 + MARGIN * 2;
        let depth = size.y as i32 + MARGIN * 2;
        let tiles: Vec<_> = (0..depth)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .map(|(x, y)| tile_at(x - MARGIN, y - MARGIN))
            .collect();
        let height = tiles.iter().map(|tile| tile.height).collect();
        let highest = tiles.iter().map(|tile| tile.height).fold(0.0, f32::max);
        let mut scene = Self {
            frame: std::array::from_fn(|_| Vec::new()),
            territories: blank(None),
            snow: blank(None),
            dry_ground: std::array::from_fn(|_| blank(None)),
            scenery: Vec::new(),
            towns,
            size,
            illustrated,
            sea_lanes: None,
            height,
            highest,
        };
        let (atlas, half) = (island.atlas(), size / 2.0);
        let solid = [Vec2::ZERO; 4];

        for index in 0..4 {
            let mut chunk = blank(Some(atlas));
            for y in 0..depth {
                for x in 0..width {
                    if chunk.vertices.len() > 4_000 {
                        scene.frame[index].push(std::mem::replace(&mut chunk, blank(Some(atlas))));
                    }
                    let tile = tiles[(y * width + x) as usize];
                    let local = vec2((x - MARGIN) as f32, (y - MARGIN) as f32);
                    let pos = local - half;
                    let p = corners(pos, tile.height);
                    let source = texture_uv(island.frame(tile.sprite, index), tile.uv, tile.crop)
                        .map(|point| point / atlas.size());
                    let neighbors = EDGES.map(|(dx, dy)| {
                        if (0..width).contains(&(x + dx)) && (0..depth).contains(&(y + dy)) {
                            tiles[((y + dy) * width + x + dx) as usize].height
                        } else {
                            0.0
                        }
                    });
                    let sun = if !illustrated && tile.height > 0.0 && tile.sprite != SHALLOW {
                        let slope = (neighbors[2] - neighbors[0]) * 0.32
                            + (neighbors[1] - neighbors[3]) * 0.23;
                        let luma = (0.91 + slope).clamp(0.59, 1.0);
                        Color::new(luma, luma, luma, 1.0)
                    } else {
                        WHITE
                    };
                    quad(&mut chunk, p, source, sun);
                    if index == 0 {
                        if let Some(owner) = tile.owner {
                            let color = Color {
                                a: 0.23,
                                ..OWNER[owner]
                            };
                            let deck = p.map(|v| v + Vec3::Y * 0.018);
                            quad(&mut scene.territories, deck, solid, color);
                        }
                        if let Some(cover) = super::atmosphere::snow_cover(tile.sprite) {
                            let deck = p.map(|v| v + Vec3::Y * 0.03);
                            quad(
                                &mut scene.snow,
                                deck,
                                solid,
                                Color::new(0.90, 0.94, 1.0, cover),
                            );
                        }
                        if let Some((town, color)) = crate::weather_fx::dry_ground(
                            tile.sprite,
                            local + Vec2::splat(0.5),
                            &scene.towns,
                        ) {
                            let deck = p.map(|v| v + Vec3::Y * 0.024);
                            quad(&mut scene.dry_ground[town], deck, solid, color);
                        }
                    }
                    let edge_src = uv(
                        atlas,
                        island.frame(if tile.height > 0.36 { ROCK } else { BEACH }, 0),
                        [0, 1, 2, 3],
                    );
                    for (edge, neighbor) in neighbors.into_iter().enumerate() {
                        if tile.height > neighbor {
                            let a = p[edge];
                            let b = p[(edge + 1) % 4];
                            let gentle = !illustrated
                                && neighbor > 0.0
                                && tile.height - neighbor < 0.30
                                && tile.sprite != SHALLOW;
                            let tone = if illustrated {
                                [0.61, 0.73, 0.86, 0.69][edge]
                            } else if gentle {
                                0.78 * sun.r
                            } else {
                                [0.86, 0.69, 0.54, 0.73][edge]
                            };
                            quad(
                                &mut chunk,
                                [a, b, vec3(b.x, neighbor, b.z), vec3(a.x, neighbor, a.z)],
                                if gentle { source } else { edge_src },
                                Color::new(tone, tone, tone, 1.0),
                            );
                        }
                    }
                }
            }
            if !chunk.vertices.is_empty() {
                scene.frame[index].push(chunk);
            }
        }
        scene
    }

    pub fn ground(&self, local: Vec2) -> f32 {
        let x = local.x.floor() as i32 + MARGIN;
        let y = local.y.floor() as i32 + MARGIN;
        let width = self.size.x as i32 + MARGIN * 2;
        let depth = self.size.y as i32 + MARGIN * 2;
        if (0..width).contains(&x) && (0..depth).contains(&y) {
            self.height[(y * width + x) as usize]
        } else {
            0.0
        }
    }

    /// True when the tile at `(x, y)` stands above the sea.
    pub fn is_land(&self, x: i32, y: i32) -> bool {
        self.ground(vec2(x as f32 + 0.5, y as f32 + 0.5)) > 0.0
    }

    pub fn point(&self, local: Vec2) -> Vec3 {
        let pos = local - self.size * 0.5;
        vec3(pos.x, self.ground(local), pos.y)
    }

    pub fn cell_center(&self, index: usize) -> Vec2 {
        let width = self.size.x as usize;
        vec2((index % width) as f32 + 0.5, (index / width) as f32 + 0.5)
    }

    pub fn pick_cell(&self, near: Vec3, far: Vec3) -> Option<usize> {
        let direction = far - near;
        let at_height = |y| near + direction * ((y - near.y) / direction.y);
        let top = at_height(self.highest);
        let bottom = at_height(0.0);
        let half = self.size * 0.5;
        let start = vec3(top.x + half.x, top.y, top.z + half.y);
        let end = vec3(bottom.x + half.x, 0.0, bottom.z + half.y);
        let extent = |a: f32, b: f32, size: f32| {
            (a.min(b).floor().max(0.0) as usize)..=(a.max(b).floor().min(size - 1.0) as usize)
        };
        let mut nearest = None;
        let mut closest = f32::INFINITY;
        for z in extent(start.z, end.z, self.size.y) {
            for x in extent(start.x, end.x, self.size.x) {
                let p = vec2(x as f32, z as f32);
                let height = self.ground(p);
                let min = vec3(p.x, 0.0, p.y);
                let max = vec3(p.x + 1.0, height, p.y + 1.0);
                if let Some(t) = segment_entry(start, end, min, max).filter(|&t| t < closest) {
                    nearest = Some(z * self.size.x as usize + x);
                    closest = t;
                }
            }
        }
        nearest
    }

    pub fn walker_point(&self, town: usize, delta: Vec2) -> Vec2 {
        let site = self.towns[town];
        let point = site + delta;
        if self.illustrated || self.ground(point) > 0.0 {
            return point;
        }
        // A coastal seed can put part of the walking area beyond the shoreline.
        (1..8)
            .rev()
            .map(|step| site + delta * (step as f32 / 8.0))
            .find(|&p| self.ground(p) > 0.0)
            .unwrap_or(site)
    }

    pub fn hidden_by_ground(&self, position: Vec3, camera_direction: Vec3) -> bool {
        let step = (camera_direction + Vec3::Y) * 0.24;
        (1..=36).any(|i| {
            let sample = position + step * i as f32;
            self.ground(vec2(sample.x, sample.z) + self.size / 2.0) > sample.y
        })
    }

    pub fn floor_sprite(island: &Island) -> Rect {
        island.frame(ROAD, 0)
    }
}

fn segment_entry(start: Vec3, end: Vec3, min: Vec3, max: Vec3) -> Option<f32> {
    let mut entry: f32 = 0.0;
    let mut exit: f32 = 1.0;
    for axis in 0..3 {
        let delta = end[axis] - start[axis];
        if delta.abs() <= f32::EPSILON {
            if !(min[axis]..=max[axis]).contains(&start[axis]) {
                return None;
            }
            continue;
        }
        let a = (min[axis] - start[axis]) / delta;
        let b = (max[axis] - start[axis]) / delta;
        entry = entry.max(a.min(b));
        exit = exit.min(a.max(b));
    }
    (entry <= exit).then_some(entry)
}

fn illustrated_height(sprite: &str, crater: f32) -> f32 {
    if sprite.starts_with("water_coastal") || sprite.contains("sand-shallow") {
        0.0
    } else if sprite.contains("beach") || sprite.contains("grass-sand") {
        0.12
    } else if sprite.contains("lava") {
        0.86
    } else if sprite.contains("mountain") {
        1.0 + (4.3 - crater * 0.36).clamp(0.6, 3.0)
    } else if sprite.contains("scree") || sprite.contains("grass-rock") || sprite.contains("ash-a")
    {
        0.50 + (5.0 - crater * 0.5).clamp(0.0, 2.1) * 0.62
    } else {
        0.28
    }
}

fn nearest_town(p: Vec2, towns: &[Vec2; TOWN_COUNT]) -> usize {
    (0..TOWN_COUNT)
        .min_by(|&a, &b| {
            towns[a]
                .distance_squared(p)
                .total_cmp(&towns[b].distance_squared(p))
        })
        .unwrap()
}

fn scatter(seed: u32, index: usize) -> u32 {
    let mut x = (index as u32).wrapping_mul(0x9e37_79b1) ^ seed;
    x = (x ^ (x >> 16)).wrapping_mul(0x7feb_352d);
    x ^ (x >> 15)
}

pub(super) fn corners(p: Vec2, y: f32) -> [Vec3; 4] {
    [
        vec3(p.x, y, p.y),
        vec3(p.x + 1.0, y, p.y),
        vec3(p.x + 1.0, y, p.y + 1.0),
        vec3(p.x, y, p.y + 1.0),
    ]
}

pub(super) fn blank(atlas: Option<&Texture2D>) -> Mesh {
    Mesh {
        vertices: Vec::new(),
        indices: Vec::new(),
        texture: atlas.cloned(),
    }
}

pub(super) fn uv(atlas: &Texture2D, source: Rect, order: [usize; 4]) -> [Vec2; 4] {
    texture_uv(source, order, None).map(|point| point / atlas.size())
}

pub(super) fn quad(mesh: &mut Mesh, points: [Vec3; 4], uv: [Vec2; 4], color: Color) {
    let index = mesh.vertices.len() as u16;
    mesh.vertices.extend(
        points
            .into_iter()
            .zip(uv)
            .map(|(p, uv)| Vertex::new(p.x, p.y, p.z, uv.x, uv.y, color)),
    );
    mesh.indices
        .extend([index, index + 1, index + 2, index, index + 2, index + 3]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picking_prefers_the_visible_mountain_wall_over_the_land_behind_it() {
        let start = vec3(0.5, 3.5, 0.5);
        let end = vec3(3.0, 0.0, 0.5);
        let cliff = segment_entry(start, end, vec3(1.0, 0.0, 0.0), vec3(2.0, 3.0, 1.0));
        let plain = segment_entry(start, end, vec3(2.0, 0.0, 0.0), vec3(3.0, 0.5, 1.0));
        assert!((cliff.unwrap() - 0.2).abs() < 0.0001);
        assert!(cliff.unwrap() < plain.unwrap());
        assert!(segment_entry(start, end, vec3(1.0, 0.0, 1.0), vec3(2.0, 3.0, 2.0)).is_none());
    }
}
