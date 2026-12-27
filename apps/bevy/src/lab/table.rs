//! The islands of an experiment side by side on the open sea, each a small model of the real one:
//! the same coast, hills, streams and woods, houses for the people it has, and a flag over a
//! town in trouble. They stand far from the island of the game in play, which stays where it is.
use bevy::prelude::*;
use strata_sim::demo_world::{World, MAX_TOWNS};
use strata_sim::terrain::Terrain;

use crate::crisis::Crises;
use crate::look::ToonMaterial;
use crate::palette::{Palette, Swatch};
use crate::relief::{self, scatter, ReliefMesh};
use crate::scenery;
use crate::seasons::Climate;

/// Size of a model against the real island.
pub const SCALE: f32 = 0.3;
/// The middle of the table, on the sea to the east of the island in play.
pub const PLACE: Vec3 = Vec3::new(380.0, 0.0, 0.0);
/// Open water between two islands: beside, and below for the name.
const GAP: Vec2 = Vec2::new(2.0, 5.0);
/// How far under the water the land goes down at the coast.
const BED: f32 = -0.6;
/// People for each house of the model, and the most houses a town shows.
const PEOPLE_PER_HOUSE: u32 = 30;
const MOST_HOUSES: usize = 30;
/// Houses are drawn big, as on a board, and keep this many tiles from each other.
const APART: f32 = 3.3;
/// Heights are stretched a little, so hills read from this far.
const LIFT: f32 = 1.5;

/// One island of the table: its number, 0 for the one with the usual rules.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Model(pub usize);

/// The houses and flags of an island, built again every year.
#[derive(Component)]
pub struct ModelTowns(pub usize);

/// Size of one model on the ground.
pub fn size(terrain: &Terrain) -> Vec2 {
    Vec2::new(
        terrain.width as f32 * relief::SPACING,
        terrain.height as f32 * relief::ROW,
    ) * SCALE
}

/// The whole table on the ground.
pub fn extent((columns, rows): (usize, usize), size: Vec2) -> Vec2 {
    (size + GAP) * Vec2::new(columns as f32, rows as f32)
}

/// Columns and rows for `count` islands in a view `aspect` times as wide as it is high.
pub fn grid(count: usize, aspect: f32) -> (usize, usize) {
    let columns = (1..=count)
        .min_by(|&a, &b| {
            // The best grid is the one that lets the camera stay closest.
            let far = |columns: usize| {
                let rows = count.div_ceil(columns);
                (columns as f32 / aspect).max(rows as f32 * 0.85)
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

/// The ground of a model and its woods, in the island's own coordinates.
pub fn land(terrain: &Terrain, palette: &Palette, climate: &Climate) -> ReliefMesh {
    let mut out = ReliefMesh::default();
    let point = |index: usize| {
        let [x, z] = relief::center(terrain, index % terrain.width, index / terrain.width);
        Vec3::new(x, height(terrain, index), z)
    };
    let sea = |index: usize| terrain.tiles[index].elevation <= terrain.sea_level;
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
            let color = if shore {
                palette.beach.top(0.0)
            } else {
                paint.top
            };
            let [p, q, r] = corners.map(point);
            triangle(&mut out, [p, r, q], color);
        }
    }
    let leaves = |name: &str| palette.get(name).unwrap_or(palette.ink);
    for (index, tile) in terrain.tiles.iter().enumerate() {
        let wood = matches!(tile.biome, 6 | 8) && tile.town == 0 && scatter(index) % 5 < 2
            || matches!(tile.biome, 6 | 8) && scatter(index).is_multiple_of(7);
        if sea(index) || !wood || climate.is_cleared(index) {
            continue;
        }
        let color = leaves(match (tile.biome, scatter(index) % 2) {
            (6, _) => "leaf_mid",
            (_, 0) => "deep_forest",
            _ => "leaf_light",
        });
        let tall = 1.8 + (scatter(index) % 5) as f32 * 0.25;
        cone(&mut out, point(index), 0.95, tall, color);
    }
    out
}

fn height(terrain: &Terrain, index: usize) -> f32 {
    match relief::height(terrain, index) {
        0.0 => BED,
        high => high * LIFT,
    }
}

/// Where the houses of every town can stand, nearest to its middle first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lots(Vec<Vec<usize>>);

impl Lots {
    pub fn of(terrain: &Terrain, climate: &Climate) -> Self {
        let far = |a: usize, b: usize| {
            let at = |index: usize| {
                Vec2::from_array(relief::center(
                    terrain,
                    index % terrain.width,
                    index / terrain.width,
                ))
            };
            at(a).distance(at(b)) >= APART
        };
        Self(
            (0..terrain.towns.len())
                .map(|town| {
                    let site = terrain.towns[town].tile;
                    let mut lots: Vec<usize> = Vec::new();
                    for tile in scenery::building_tiles(terrain, climate, town) {
                        if lots.len() == MOST_HOUSES {
                            break;
                        }
                        if far(tile, site) && lots.iter().all(|&lot| far(tile, lot)) {
                            lots.push(tile);
                        }
                    }
                    lots
                })
                .collect(),
        )
    }

    pub fn towns(&self) -> usize {
        self.0.len()
    }
}

/// The houses, halls and flags of an island as it is now.
pub fn towns(world: &World, lots: &Lots, palette: &Palette) -> ReliefMesh {
    let mut out = ReliefMesh::default();
    let Some(campaign) = world.campaign() else {
        return out;
    };
    let terrain = campaign.terrain();
    let swatch = |name: &str| palette.get(name).unwrap_or(palette.ink);
    let point = |index: usize| {
        let [x, z] = relief::center(terrain, index % terrain.width, index / terrain.width);
        Vec3::new(x, height(terrain, index), z)
    };
    let crises = Crises::of(world);
    for town in 0..MAX_TOWNS.min(terrain.towns.len()) {
        let people = world.towns().get(town).map_or(0, |state| state.population);
        if people == 0 {
            continue;
        }
        let site = point(terrain.towns[town].tile);
        let (wall, roof) = (swatch("bone"), swatch("terracotta"));
        house(
            &mut out,
            site,
            Vec3::new(2.1, 3.0, 1.7),
            wall,
            swatch("cloth_indigo"),
        );
        let shown = (people.div_ceil(PEOPLE_PER_HOUSE)) as usize;
        for &lot in lots.0.get(town).into_iter().flatten().take(shown) {
            house(&mut out, point(lot), Vec3::new(1.5, 1.2, 1.2), wall, roof);
        }
        let signs = crises.0[town];
        let flags = [
            (signs.camp || signs.barricade, "cloth_madder"),
            (signs.quarantine, "cloth_berry"),
            (signs.flood, "cloth_slate_light"),
            (signs.smoke, "ash_dark"),
        ];
        for (n, (_, color)) in flags.iter().filter(|(on, _)| *on).enumerate() {
            flag(&mut out, site + Vec3::X * (n as f32 * 3.6), swatch(color));
        }
    }
    out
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

/// A house: four walls and a roof with two slopes. `half` is half its width and depth, and the
/// height of its walls.
fn house(out: &mut ReliefMesh, foot: Vec3, half: Vec3, wall: Swatch, roof: Swatch) {
    let at = |x: f32, y: f32, z: f32| foot + Vec3::new(x * half.x, y, z * half.z);
    let (low, high, ridge) = (-0.5, half.y, half.y + half.z * 1.1);
    let corners = [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)];
    for n in 0..4 {
        let ((x0, z0), (x1, z1)) = (corners[n], corners[(n + 1) % 4]);
        let (a, b) = (at(x0, low, z0), at(x1, low, z1));
        let (c, d) = (at(x1, high, z1), at(x0, high, z0));
        triangle(out, [a, b, c], wall);
        triangle(out, [a, c, d], wall);
    }
    let eave = 1.15;
    let (left, right) = (at(-eave, ridge, 0.0), at(eave, ridge, 0.0));
    for side in [1.0, -1.0] {
        let (a, b) = (at(-eave, high, side * eave), at(eave, high, side * eave));
        let (one, two) = if side > 0.0 {
            ([a, b, right], [a, right, left])
        } else {
            ([b, a, left], [b, left, right])
        };
        triangle(out, one, roof);
        triangle(out, two, roof);
    }
    triangle(
        out,
        [at(1.0, high, 1.0), at(1.0, high, -1.0), at(1.0, ridge, 0.0)],
        wall,
    );
    triangle(
        out,
        [
            at(-1.0, high, -1.0),
            at(-1.0, high, 1.0),
            at(-1.0, ridge, 0.0),
        ],
        wall,
    );
}

/// A tall flag over a town, seen from both sides.
fn flag(out: &mut ReliefMesh, foot: Vec3, color: Swatch) {
    let up = |x: f32, y: f32| foot + Vec3::new(x, y, 0.0);
    for (a, b, c, d) in [
        (up(-0.2, 0.0), up(0.2, 0.0), up(0.2, 9.0), up(-0.2, 9.0)),
        (up(0.2, 5.8), up(3.4, 5.8), up(3.4, 9.0), up(0.2, 9.0)),
    ] {
        for corners in [[a, b, c], [a, c, d], [b, a, d], [b, d, c]] {
            triangle(out, corners, color);
        }
    }
}

/// The paint of the models: the game's own look, with no season.
pub fn material(palette: &Palette) -> ToonMaterial {
    let cool = palette.get("muted_blue").unwrap_or(palette.ink);
    let mut material = ToonMaterial::new(Vec4::ONE, palette.ink, cool).without_snow();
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
        let size = Vec2::new(38.0, 33.0);
        for count in 2..=6 {
            for aspect in [0.6, 1.0, 1.8, 2.6] {
                let grid = grid(count, aspect);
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
        assert_eq!(grid(2, 1.8), (2, 1));
        assert_eq!(grid(6, 0.3), (1, 6));
    }

    #[test]
    fn a_model_is_far_lighter_than_the_island_and_shows_its_people() {
        let sim = Sim::new(42);
        let world = sim.world();
        let terrain = world.campaign().unwrap().terrain();
        let palette = Palette::load().unwrap();
        let climate = Climate::of(world);
        let ground = land(terrain, &palette, &climate);
        assert!(ground.triangles() > 5_000);
        assert!(ground.triangles() < 60_000, "{}", ground.triangles());
        // Every face of the ground looks up: none is inside out.
        let first_wood = ground.normals.iter().filter(|n| n[1] < 0.0).count();
        assert_eq!(first_wood, 0);
        let lots = Lots::of(terrain, &climate);
        let built = towns(world, &lots, &palette);
        assert!(built.triangles() > 5 * 20 && built.triangles() < 10_000);
    }
}
