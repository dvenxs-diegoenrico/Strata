//! The island as one 3D relief, built from the simulation's own hex terrain.
//!
//! Each land tile is a hexagonal column whose height is its elevation in terraces, so the map reads
//! as a diorama with exaggerated relief (Biblia de arte v2, §3). Sea tiles are flat hexes at sea
//! level; the ones touching land are shallow. Only side faces that can be seen are built.
//! The geometry is a pure function of the terrain, so it is tested without a window.
use strata_sim::terrain::Terrain;

use crate::palette::{Ground, Palette, Swatch};

/// Distance between neighbouring hex centres on one row (world units).
pub const SPACING: f32 = 1.0;
/// Hex radius (centre to corner) for pointy-top hexes `SPACING` apart.
pub const RADIUS: f32 = 0.577_350_3;
/// Distance between rows.
pub const ROW: f32 = RADIUS * 1.5;
/// Height of the lowest land terrace and of each terrace above it.
pub const SHORE: f32 = 0.12;
pub const TERRACE: f32 = 0.22;
/// Land is split into this many terraces between sea level and the highest elevation.
pub const TERRACES: u32 = 12;

/// Neighbour offsets `(dx, dy)` for edge `k` (outward direction at 60·k degrees, +z = next row),
/// for even and odd rows of the odd-r layout the simulation uses (`terrain::hex_distance`).
const EVEN: [(i32, i32); 6] = [(1, 0), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1)];
const ODD: [(i32, i32); 6] = [(1, 0), (1, 1), (0, 1), (-1, 0), (0, -1), (1, -1)];

#[derive(Default, Debug, Clone, PartialEq)]
pub struct ReliefMesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub colors: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
}

impl ReliefMesh {
    pub fn triangles(&self) -> usize {
        self.indices.len() / 3
    }
}

/// World-space centre of tile `(x, y)` at height zero. The map is centred on the origin.
pub fn center(terrain: &Terrain, x: usize, y: usize) -> [f32; 2] {
    let shift = if y % 2 == 1 { 0.5 } else { 0.0 };
    [
        (x as f32 + shift - terrain.width as f32 / 2.0) * SPACING,
        (y as f32 - terrain.height as f32 / 2.0) * ROW,
    ]
}

/// Height of a tile's top face. Sea is 0; land rises in terraces.
pub fn height(terrain: &Terrain, index: usize) -> f32 {
    let tile = &terrain.tiles[index];
    if tile.elevation <= terrain.sea_level {
        return 0.0;
    }
    let above = u32::from(tile.elevation - terrain.sea_level);
    let range = 256 - u32::from(terrain.sea_level);
    let terrace = (above * TERRACES / range).min(TERRACES - 1);
    SHORE + terrace as f32 * TERRACE
}

fn corner(k: usize) -> [f32; 2] {
    let angle = (60.0 * k as f32 - 30.0).to_radians();
    [RADIUS * angle.cos(), RADIUS * angle.sin()]
}

fn neighbour(terrain: &Terrain, x: usize, y: usize, edge: usize) -> Option<usize> {
    let (dx, dy) = if y % 2 == 1 { ODD[edge] } else { EVEN[edge] };
    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
    (nx >= 0 && ny >= 0 && (nx as usize) < terrain.width && (ny as usize) < terrain.height)
        .then(|| ny as usize * terrain.width + nx as usize)
}

/// What a tile is painted with: (top, side).
fn paint(terrain: &Terrain, palette: &Palette, index: usize) -> (Swatch, Swatch) {
    let tile = &terrain.tiles[index];
    let land = tile.elevation > terrain.sea_level;
    if !land {
        let x = index % terrain.width;
        let y = index / terrain.width;
        let coast = (0..6).any(|edge| {
            neighbour(terrain, x, y, edge)
                .is_some_and(|n| terrain.tiles[n].elevation > terrain.sea_level)
        });
        let water = if coast {
            palette.shallow_water
        } else {
            palette.deep_water
        };
        return (water, water);
    }
    let top = height(terrain, index);
    let rise = (top - SHORE) / ((TERRACES - 1) as f32 * TERRACE);
    let ground: &Ground = if terrain.towns.iter().any(|site| site.tile == index) {
        &palette.town
    } else {
        match palette.biome(tile.biome) {
            Some(_) if top <= SHORE && !palette.wetland(tile.biome) => &palette.beach,
            Some(ground) => ground,
            None => &palette.beach,
        }
    };
    (ground.top(rise), ground.side)
}

/// Builds the whole island. Deterministic: the same terrain always gives the same mesh.
pub fn build(terrain: &Terrain, palette: &Palette) -> ReliefMesh {
    let mut mesh = ReliefMesh::default();
    let corners: [[f32; 2]; 6] = std::array::from_fn(corner);
    for y in 0..terrain.height {
        for x in 0..terrain.width {
            let index = y * terrain.width + x;
            let [cx, cz] = center(terrain, x, y);
            let top = height(terrain, index);
            let (top_color, side_color) = paint(terrain, palette, index);
            push_top(&mut mesh, [cx, top, cz], &corners, top_color);
            for edge in 0..6 {
                let below = neighbour(terrain, x, y, edge).map_or(0.0, |n| height(terrain, n));
                if below < top {
                    let a = corners[edge];
                    let b = corners[(edge + 1) % 6];
                    push_side(
                        &mut mesh,
                        [cx + a[0], cz + a[1]],
                        [cx + b[0], cz + b[1]],
                        top,
                        below,
                        edge,
                        side_color,
                    );
                }
            }
        }
    }
    mesh
}

fn push_top(mesh: &mut ReliefMesh, centre: [f32; 3], corners: &[[f32; 2]; 6], color: Swatch) {
    let base = mesh.positions.len() as u32;
    let linear = color.linear();
    mesh.positions.push(centre);
    for c in corners {
        mesh.positions
            .push([centre[0] + c[0], centre[1], centre[2] + c[1]]);
    }
    mesh.normals.extend([[0.0, 1.0, 0.0]; 7]);
    mesh.colors.extend([linear; 7]);
    for k in 0..6u32 {
        // Counter-clockwise seen from above (+y), Bevy's front face.
        mesh.indices
            .extend([base, base + 1 + (k + 1) % 6, base + 1 + k]);
    }
}

fn push_side(
    mesh: &mut ReliefMesh,
    a: [f32; 2],
    b: [f32; 2],
    top: f32,
    bottom: f32,
    edge: usize,
    color: Swatch,
) {
    let base = mesh.positions.len() as u32;
    let angle = (60.0 * edge as f32).to_radians();
    let normal = [angle.cos(), 0.0, angle.sin()];
    mesh.positions.extend([
        [a[0], top, a[1]],
        [b[0], top, b[1]],
        [b[0], bottom, b[1]],
        [a[0], bottom, a[1]],
    ]);
    mesh.normals.extend([normal; 4]);
    mesh.colors.extend([color.linear(); 4]);
    mesh.indices
        .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn island() -> (Terrain, Palette) {
        (Terrain::generate(42), Palette::load().unwrap())
    }

    fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
    }

    fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }

    #[test]
    fn every_triangle_faces_its_normal() {
        let (terrain, palette) = island();
        let mesh = build(&terrain, &palette);
        for tri in mesh.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| mesh.positions[tri[i] as usize]);
            let facing = cross(sub(b, a), sub(c, a));
            let n = mesh.normals[tri[0] as usize];
            let dot = facing[0] * n[0] + facing[1] * n[1] + facing[2] * n[2];
            assert!(dot > 0.0, "triangle {tri:?} winds against its normal");
        }
    }

    #[test]
    fn one_top_per_tile_and_no_hidden_sides() {
        let (terrain, palette) = island();
        let mesh = build(&terrain, &palette);
        let tiles = terrain.width * terrain.height;
        let tops = mesh.normals.iter().filter(|n| n[1] == 1.0).count();
        assert_eq!(tops, tiles * 7);
        let sides = (mesh.positions.len() - tops) / 4;
        // A side exists only where the tile is higher than what is next to it.
        let mut expected = 0;
        for y in 0..terrain.height {
            for x in 0..terrain.width {
                let index = y * terrain.width + x;
                let top = height(&terrain, index);
                expected += (0..6)
                    .filter(|&e| {
                        neighbour(&terrain, x, y, e).map_or(0.0, |n| height(&terrain, n)) < top
                    })
                    .count();
            }
        }
        assert_eq!(sides, expected);
        assert!(sides > 0, "an island has cliffs");
    }

    #[test]
    fn heights_follow_elevation_and_stay_finite() {
        let (terrain, palette) = island();
        let mesh = build(&terrain, &palette);
        assert!(mesh.positions.iter().flatten().all(|v| v.is_finite()));
        for (index, tile) in terrain.tiles.iter().enumerate() {
            let h = height(&terrain, index);
            if tile.elevation <= terrain.sea_level {
                assert_eq!(h, 0.0);
            } else {
                assert!((SHORE..SHORE + TERRACES as f32 * TERRACE).contains(&h));
            }
        }
        let mut order: Vec<usize> = (0..terrain.tiles.len()).collect();
        order.sort_by_key(|&i| terrain.tiles[i].elevation);
        assert!(order
            .windows(2)
            .all(|w| height(&terrain, w[0]) <= height(&terrain, w[1])));
    }

    #[test]
    fn colors_come_from_the_palette_and_build_is_deterministic() {
        let (terrain, palette) = island();
        let mesh = build(&terrain, &palette);
        assert_eq!(mesh, build(&terrain, &palette));
        let swatches: Vec<[f32; 4]> = [
            "rock_dark",
            "rock_mid",
            "rock_light",
            "bone",
            "sand_dark",
            "sand_mid",
            "sand_light",
            "grass_dark",
            "grass_mid",
            "grass_light",
            "grass_hi",
            "leaf_dark",
            "leaf_mid",
            "leaf_light",
            "soil_dark",
            "soil_mid",
            "road_light",
            "road_dark",
            "water_deep",
            "water_shallow",
        ]
        .iter()
        .map(|name| palette.get(name).unwrap().linear())
        .collect();
        assert!(mesh.colors.iter().all(|c| swatches.contains(c)));
    }

    #[test]
    fn neighbours_agree_with_the_simulation_distance() {
        let terrain = Terrain::generate(7);
        for y in 1..terrain.height - 1 {
            for x in 1..terrain.width - 1 {
                let index = y * terrain.width + x;
                for edge in 0..6 {
                    let n = neighbour(&terrain, x, y, edge).unwrap();
                    assert_eq!(
                        strata_sim::terrain::hex_distance(index, n, terrain.width),
                        1
                    );
                    let [ax, az] = center(&terrain, x, y);
                    let [bx, bz] = center(&terrain, n % terrain.width, n / terrain.width);
                    assert!(((bx - ax).hypot(bz - az) - SPACING).abs() < 1e-4);
                }
            }
        }
    }
}
