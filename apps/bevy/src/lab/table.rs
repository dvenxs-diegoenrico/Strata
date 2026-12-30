//! The islands of an experiment side by side on the bench, each a small model of the real one
//! or of one of its towns: the same coast, hills, fields and woods in the season they are in.
//! What stands and moves on them is `pieces` and `folk`. They are far from the island of the game
//! in play, which stays where it is.
use std::collections::BTreeMap;

use bevy::prelude::*;
use strata_sim::terrain::Terrain;

use super::workshop::front;
use crate::coarse::coarse;
use crate::kit;
use crate::look::ToonMaterial;
use crate::palette::{Palette, Swatch};
use crate::relief::{self, scatter, ReliefMesh};
use crate::scenery;
use crate::seasons::{self, Climate, Season};

/// Size of a model against the real island.
pub const SCALE: f32 = 0.3;
/// The middle of the table, over the sea to the east of the island in play.
pub const PLACE: Vec3 = Vec3::new(380.0, 0.6, 0.0);
/// Room between two islands for the edges of their trays: beside, and below for the name and
/// the things of the question too.
const GAP: Vec2 = Vec2::new(3.7, 6.2);
/// How far under the water the land goes down at the coast.
const BED: f32 = -0.6;
/// Heights are stretched a little, so hills read from this far.
const LIFT: f32 = 1.5;

/// Trees of the island for each one of the model.
const TREES: u32 = 3;
/// How big a tree up close is, and the cells along it.
const GROWN: f32 = 4.2;
const GRAIN: f32 = 16.0;
/// How far from its hall a town keeps the ground clear of trees.
const CLEARING: f32 = 7.0;
/// How far from it the trees are its own to fell.
const FELLED: f32 = 18.0;
/// The least and the most a town up close reaches to the north and south of its middle.
const CLOSE: (f32, f32) = (9.0, 16.0);

/// The ground of one island of the table: its number, 0 for the one with the usual rules.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Model(pub usize);

/// What stands or moves on the islands.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece;

/// The part of the island that a model shows, in the island's own coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub centre: Vec2,
    pub half: Vec2,
    /// Cut round, with an uneven coast: a town taken out of its island.
    round: bool,
}

impl Frame {
    /// Every land with a town on it, and nothing of the empty sea around.
    pub fn island(terrain: &Terrain) -> Self {
        let sea = |index: usize| terrain.tiles[index].elevation <= terrain.sea_level;
        let mut seen = vec![false; terrain.tiles.len()];
        let mut next: Vec<usize> = terrain.towns.iter().map(|town| town.tile).collect();
        let (mut low, mut high) = (Vec2::MAX, Vec2::MIN);
        while let Some(here) = next.pop() {
            if std::mem::replace(&mut seen[here], true) || sea(here) {
                continue;
            }
            let (x, y) = (here % terrain.width, here / terrain.width);
            let at = Vec2::from_array(relief::center(terrain, x, y));
            (low, high) = (low.min(at), high.max(at));
            next.extend((0..6).filter_map(|edge| relief::neighbour(terrain, x, y, edge)));
        }
        if low.x > high.x {
            return Self {
                centre: Vec2::ZERO,
                half: Vec2::splat(20.0),
                round: false,
            };
        }
        Self {
            centre: (low + high) / 2.0,
            half: (high - low) / 2.0 + Vec2::splat(2.0),
            round: false,
        }
    }

    /// What holds all these points, with a little ground around, `slim` times as wide as deep
    /// and no smaller nor bigger than a town should look.
    pub fn around(points: impl IntoIterator<Item = Vec3>, slim: f32) -> Self {
        let (mut low, mut high) = (Vec2::MAX, Vec2::MIN);
        for at in points {
            let at = Vec2::new(at.x, at.z);
            (low, high) = (low.min(at), high.max(at));
        }
        let half = (high - low) / 2.0 + Vec2::splat(3.0);
        let deep = half.y.max(half.x / slim).clamp(CLOSE.0, CLOSE.1);
        Self {
            centre: (low + high) / 2.0,
            half: Vec2::new(deep * slim, deep),
            round: true,
        }
    }

    pub fn holds(&self, at: Vec3) -> bool {
        let away = (Vec2::new(at.x, at.z) - self.centre) / self.half;
        if !self.round {
            return away.abs().max_element() <= 1.0;
        }
        // Rounder than a rectangle, fuller than an ellipse, and never the same twice.
        let turn = away.y.atan2(away.x);
        let uneven = 0.05 * (turn * 5.0 + self.centre.x).sin() + 0.04 * (turn * 9.0).cos();
        away.x.powi(4) + away.y.powi(4) <= 0.9 + uneven
    }

    /// Size of the model on the table.
    pub fn size(&self) -> Vec2 {
        self.half * 2.0 * SCALE
    }

    /// Where a point of the island is on the table, for the model whose middle stands at `middle`.
    pub fn on_table(&self, middle: Vec3, at: Vec3) -> Vec3 {
        middle + (at - Vec3::new(self.centre.x, 0.0, self.centre.y)) * SCALE
    }
}

/// The ground the islands take, each with the room around it.
pub(super) fn islands((columns, rows): (usize, usize), size: Vec2) -> Vec2 {
    (size + GAP) * Vec2::new(columns as f32, rows as f32)
}

/// The whole table on the ground, with the scales in front of the islands.
pub fn extent(grid: (usize, usize), size: Vec2) -> Vec2 {
    let islands = islands(grid, size);
    islands + Vec2::Y * front(islands.y)
}

/// Columns and rows for `count` islands of this size in a view `aspect` times as wide as high.
pub fn grid(count: usize, size: Vec2, aspect: f32) -> (usize, usize) {
    let columns = (1..=count)
        .min_by(|&a, &b| {
            // The best grid is the one that lets the camera stay closest.
            let far = |columns: usize| {
                let whole = extent((columns, count.div_ceil(columns)), size);
                (whole.x / aspect).max(whole.y * 0.92)
            };
            far(a).total_cmp(&far(b))
        })
        .unwrap_or(1);
    (columns, count.div_ceil(columns))
}

/// Where the middle of island `at` stands.
pub fn place(at: usize, (columns, rows): (usize, usize), size: Vec2) -> Vec3 {
    let (column, row) = (at % columns, at / columns);
    let step = size + GAP;
    PLACE
        + Vec3::new(
            (column as f32 - (columns - 1) as f32 / 2.0) * step.x,
            0.0,
            (row as f32 - (rows - 1) as f32 / 2.0) * step.y,
        )
}

/// The middle of a tile, on the ground of the models.
pub fn point(terrain: &Terrain, index: usize) -> Vec3 {
    let [x, z] = relief::center(terrain, index % terrain.width, index / terrain.width);
    Vec3::new(x, height(terrain, index), z)
}

/// The ground under any point of the island, for what walks on it.
pub fn ground(terrain: &Terrain, x: f32, z: f32) -> f32 {
    relief::tile_at(terrain, x, z).map_or(0.0, |index| height(terrain, index).max(0.0))
}

/// The nearest place to `at` on dry land, going toward `home`: nobody stands in the sea.
pub fn ashore(terrain: &Terrain, at: Vec3, home: Vec3) -> Vec3 {
    let spot = (0..=10)
        .map(|step| at.lerp(home, step as f32 / 10.0))
        .find(|spot| ground(terrain, spot.x, spot.z) > 0.0)
        .unwrap_or(home);
    spot.with_y(ground(terrain, spot.x, spot.z))
}

/// The ground of a model and its woods, in the island's own coordinates. What lies outside the
/// frame goes under the water, so a town looked at up close is an island of its own.
pub fn land(terrain: &Terrain, palette: &Palette, climate: &Climate, frame: &Frame) -> ReliefMesh {
    let mut out = ReliefMesh::default();
    let flat = |index: usize| {
        let [x, z] = relief::center(terrain, index % terrain.width, index / terrain.width);
        Vec3::new(x, 0.0, z)
    };
    let sea = |index: usize| {
        terrain.tiles[index].elevation <= terrain.sea_level || !frame.holds(flat(index))
    };
    let point = |index: usize| {
        let high = if sea(index) {
            BED
        } else {
            height(terrain, index)
        };
        flat(index) + Vec3::Y * high
    };
    let snow = palette.get("bone").unwrap_or(palette.ink);
    for index in 0..terrain.tiles.len() {
        let (x, y) = (index % terrain.width, index / terrain.width);
        // The two triangles whose first corner is this tile: with the next tile of its row and
        // the one between them in the row below, and with that one and the one before it.
        let below = relief::neighbour(terrain, x, y, 1);
        for (a, b) in [
            (relief::neighbour(terrain, x, y, 0), below),
            (below, relief::neighbour(terrain, x, y, 2)),
        ] {
            let (Some(a), Some(b)) = (a, b) else { continue };
            let corners = [index, a, b];
            // The color of the land in it: the sea only pulls its corners down.
            let Some(&owner) = corners.iter().find(|&&corner| !sea(corner)) else {
                continue;
            };
            let paint = relief::paint(terrain, palette, climate, owner);
            let shore = corners.iter().any(|&corner| sea(corner));
            // From this far the snow of the game is a grain finer than a pixel, so it lies here in
            // whole patches: thick on the heights, with the ground showing through lower down.
            let high = terrain.tiles[owner].elevation > terrain.sea_level + 2;
            let snowy = !frame.round
                && climate.season == Season::Winter
                && (high || !scatter(owner / 3).is_multiple_of(4));
            let color = if shore {
                palette.beach.top(0.0)
            } else if snowy {
                snow
            } else {
                paint.top
            };
            let [p, q, r] = corners.map(point);
            triangle(&mut out, [p, r, q], color);
        }
    }
    let leaf = |name: &str| palette.get(name).unwrap_or(palette.ink);
    let towns = terrain.towns.iter().map(|town| flat(town.tile));
    let towns: Vec<Vec3> = towns.collect();
    let winter = climate.season == Season::Winter;
    let (mut stock, mut groves) = (scenery::Stock::new(palette), BTreeMap::new());
    for index in 0..terrain.tiles.len() {
        let away = |town: &Vec3| town.distance(flat(index));
        let nearest = (0..towns.len()).min_by(|&a, &b| away(&towns[a]).total_cmp(&away(&towns[b])));
        let near_town = || nearest.is_some_and(|town| away(&towns[town]) < CLEARING);
        let farmed = || relief::is_field(terrain, index, climate).is_some();
        if sea(index) || climate.is_cleared(index) || near_town() || farmed() {
            continue;
        }
        let hash = scatter(index);
        let (plant, count) =
            scenery::plants(climate.biome(terrain, index), hash as usize, false, winter);
        // One tree of the model stands for a few, so that the ground shows between them.
        if count == 0 || !scenery::is_tree(plant.model) || !(hash >> 4).is_multiple_of(TREES) {
            continue;
        }
        // What a town has felled is gone from its woods.
        let standing = nearest
            .filter(|&town| away(&towns[town]) < FELLED)
            .and_then(|town| climate.woods.get(town))
            .is_none_or(|&eighths| (hash >> 8) % u32::from(seasons::WOODS) < u32::from(eighths));
        if !standing {
            continue;
        }
        if frame.round {
            // Up close it is the tree of the game, in the leaves of its season.
            let key = if plant.turns { "season" } else { "" };
            let coat = scenery::coat(plant.turns, climate.season);
            let shape = groves.entry(plant.model).or_insert_with(|| {
                let model = scenery::drawn_from(plant.model, plant.turns, climate.season);
                coarse(stock.get(model, key, coat), GRAIN)
            });
            let size = GROWN * plant.grown * scenery::growth((hash / 7) as usize);
            let at = point(index).to_array();
            kit::place_scaled(&mut out, shape, at, (hash % 60) as f32 * 0.105, size);
            continue;
        }
        let tall = 2.0 + (hash % 5) as f32 * 0.3;
        // What keeps its leaves is a pine; what turns with the year is broad.
        let (wide, tall, color) = match (plant.turns, hash % 2) {
            (true, _) => (
                1.1,
                tall * 0.8,
                leaf(match climate.season {
                    Season::Summer => "leaf_light",
                    season => scenery::leaves(season),
                }),
            ),
            (false, 0) => (0.9, tall, leaf("leaf_mid")),
            _ => (0.9, tall, leaf("leaf_light")),
        };
        cone(&mut out, point(index), wide, tall, color);
    }
    out
}

fn height(terrain: &Terrain, index: usize) -> f32 {
    match relief::height(terrain, index) {
        0.0 => BED,
        high => high * LIFT,
    }
}

fn triangle(out: &mut ReliefMesh, corners: [Vec3; 3], color: Swatch) {
    let [a, b, c] = corners;
    let normal = (b - a).cross(c - a).normalize_or(Vec3::Y);
    let first = out.positions.len() as u32;
    for corner in corners {
        out.positions.push(corner.to_array());
        out.normals.push(normal.to_array());
        out.colors.push(color.linear());
    }
    out.indices.extend([first, first + 1, first + 2]);
}

/// A pointed tree with four faces.
fn cone(out: &mut ReliefMesh, foot: Vec3, wide: f32, tall: f32, color: Swatch) {
    let top = foot + Vec3::Y * tall;
    let corners = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)]
        .map(|(x, z)| foot + Vec3::new(x * wide, -0.2, z * wide));
    for at in 0..4 {
        triangle(out, [top, corners[(at + 1) % 4], corners[at]], color);
    }
}

/// The paint of the models: the game's own look, with less ink in the folds.
pub fn material(palette: &Palette) -> ToonMaterial {
    let cool = palette.get("muted_blue").unwrap_or(palette.ink);
    let mut material = ToonMaterial::new(Vec4::ONE, palette.ink, cool);
    // So small and so many, folds inked in full would leave the land black.
    material.look.bands.w = 0.25;
    material
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Sim;

    #[test]
    fn the_islands_of_a_table_never_overlap() {
        let size = Vec2::new(30.0, 26.0);
        for count in 2..=6 {
            for aspect in [0.6, 1.0, 1.8, 2.6] {
                let grid = grid(count, size, aspect);
                assert!(grid.0 * grid.1 >= count);
                let places: Vec<Vec3> = (0..count).map(|at| place(at, grid, size)).collect();
                for (n, a) in places.iter().enumerate() {
                    for b in &places[..n] {
                        let gap = (*a - *b).abs();
                        assert!(gap.x >= size.x || gap.z >= size.y, "{count} at {aspect}");
                    }
                }
            }
        }
        assert_eq!(grid(2, size, 1.8), (2, 1));
        assert_eq!(grid(6, size, 0.3), (1, 6));
    }

    #[test]
    fn snow_lies_in_patches_seen_from_afar_and_only_in_winter() {
        let sim = Sim::new(42);
        let terrain = sim.world().campaign().unwrap().terrain();
        let palette = Palette::load().unwrap();
        let bone = palette.get("bone").unwrap().linear();
        let white = |season: Season, frame: &Frame| {
            let climate = Climate {
                season,
                ..Climate::of(sim.world())
            };
            let ground = land(terrain, &palette, &climate, frame);
            let snowy = ground.colors.iter().filter(|c| c[..3] == bone[..3]);
            snowy.count() as f32 / ground.colors.len() as f32
        };
        let whole = Frame::island(terrain);
        assert_eq!(white(Season::Summer, &whole), 0.0);
        let winter = white(Season::Winter, &whole);
        assert!((0.3..0.95).contains(&winter), "{winter}");
    }

    #[test]
    fn a_model_is_light_and_so_is_a_town_up_close() {
        let sim = Sim::new(42);
        let world = sim.world();
        let terrain = world.campaign().unwrap().terrain();
        let palette = Palette::load().unwrap();
        let climate = Climate::of(world);
        let whole = Frame::island(terrain);
        let ground = land(terrain, &palette, &climate, &whole);
        assert!(ground.triangles() > 5_000);
        assert!(ground.triangles() < 60_000, "{}", ground.triangles());
        // Every face of the ground looks up: none is inside out.
        assert!(ground.normals.iter().all(|n| n[1] >= 0.0));
        for (town, site) in terrain.towns.iter().enumerate() {
            assert!(
                whole.holds(point(terrain, site.tile)),
                "{town} is on the table"
            );
            let middle = point(terrain, site.tile);
            let near = Frame::around([middle], 1.0);
            let close = land(terrain, &palette, &climate, &near);
            // Its trees are those of the game: they cost about as much as the whole model.
            assert!(close.triangles() > 200);
            assert!(close.triangles() < 20_000, "{town}: {}", close.triangles());
        }
        let mut felled = climate;
        felled.woods = [0; strata_sim::demo_world::MAX_TOWNS];
        let bare = land(terrain, &palette, &felled, &whole);
        assert!(
            bare.triangles() < ground.triangles(),
            "felled woods are gone"
        );
    }
}
