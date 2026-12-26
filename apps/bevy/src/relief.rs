//! The island as one 3D relief, built from the simulation's own hex terrain.
//!
//! Each land tile is a hexagonal column whose height is its elevation in terraces, so the map reads
//! as a diorama with exaggerated relief (Biblia de arte v2, §3). Sea tiles are flat hexes at sea
//! level; the ones touching land are shallow. Only side faces that can be seen are built.
//! Tops carry the packed pixel art as ground detail (`atlas`), chosen by biome and by what the
//! towns do with the land: fields change color with the season and dry out in a drought.
//! The geometry is a pure function of the terrain and the climate, so it is tested without a window.
use strata_sim::terrain::{Freshwater, Terrain};

use crate::atlas::Atlas;
use crate::palette::{Ground, Palette, Swatch};
use crate::seasons::Climate;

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

/// What the shader does with a vertex's ground detail (second UV, `y`).
pub const PLAIN: f32 = 0.0;
/// Patterned ground where snow can settle in winter.
pub const OPEN: f32 = 1.0;
/// Patterned ground that never holds snow: water, sand, fields, plazas.
pub const BARE: f32 = 2.0;
/// Water (sea, shallows, rivers): like `BARE`, and the shader makes it glint.
pub const WATER: f32 = 3.0;

const DEEP: &str = "water_coastal_origins_deep-a_base";
const SHALLOW: &str = "water_coastal_origins_shallow-a_base";
const BEACH: &str = "terrain_coastal_origins_beach-a_base";
const SCREE: &str = "terrain_highland_origins_scree-a_base";
const MEADOW: &str = "terrain_woodland_origins_meadow-a_base";
const MARSH: &str = "terrain_riverine_origins_marsh-a_base";
const FORESTS: [&str; 2] = [
    "vegetation_woodland_origins_forest-a_base",
    "vegetation_woodland_origins_forest-b_base",
];
const FIELD: &str = "terrain_farmland_village_fertile-a_base";
const PLAZA: &str = "terrain_harbor_town_plaza-a_base";
/// Every sprite the relief may use, so a test can check the atlas has them all.
pub const SPRITES: [&str; 10] = [
    DEEP, SHALLOW, BEACH, SCREE, MEADOW, MARSH, FORESTS[0], FORESTS[1], FIELD, PLAZA,
];
/// Fertile town land turns into fields on about two tiles in seven, as in the macroquad relief.
const FIELD_FERTILITY: u8 = 58;
/// Neighbour offsets `(dx, dy)` for edge `k` (outward direction at 60·k degrees, +z = next row),
/// for even and odd rows of the odd-r layout the simulation uses (`terrain::hex_distance`).
const EVEN: [(i32, i32); 6] = [(1, 0), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1)];
const ODD: [(i32, i32); 6] = [(1, 0), (1, 1), (0, 1), (-1, 0), (0, -1), (1, -1)];

#[derive(Default, Debug, Clone, PartialEq)]
pub struct ReliefMesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub colors: Vec<[f32; 4]>,
    /// Atlas cell of each vertex's ground sprite (empty for meshes without ground detail).
    pub uvs: Vec<[f32; 2]>,
    /// `x`: 1 / the sprite's average brightness, `y`: `PLAIN`, `OPEN`, `BARE` or `WATER`.
    pub ground: Vec<[f32; 2]>,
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

/// The tile whose centre is nearest to a point on the ground, if the point is on the map.
pub fn tile_at(terrain: &Terrain, x: f32, z: f32) -> Option<usize> {
    let row = (z / ROW + terrain.height as f32 / 2.0).round();
    if row < 0.0 || row >= terrain.height as f32 {
        return None;
    }
    let y = row as usize;
    let shift = if y % 2 == 1 { 0.5 } else { 0.0 };
    let column = (x / SPACING + terrain.width as f32 / 2.0 - shift).round();
    if column < 0.0 || column >= terrain.width as f32 {
        return None;
    }
    Some(y * terrain.width + column as usize)
}

/// Height of the ground under a point: the top of its tile, or the sea off the map.
pub fn ground_at(terrain: &Terrain, x: f32, z: f32) -> f32 {
    tile_at(terrain, x, z).map_or(0.0, |index| height(terrain, index))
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

pub(crate) fn neighbour(terrain: &Terrain, x: usize, y: usize, edge: usize) -> Option<usize> {
    let (dx, dy) = if y % 2 == 1 { ODD[edge] } else { EVEN[edge] };
    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
    (nx >= 0 && ny >= 0 && (nx as usize) < terrain.width && (ny as usize) < terrain.height)
        .then(|| ny as usize * terrain.width + nx as usize)
}

/// How one tile is painted: palette colors, ground sprite and whether snow can settle on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paint {
    pub top: Swatch,
    pub side: Swatch,
    pub sprite: &'static str,
    pub kind: f32,
}

/// Stable scatter of a tile index, so fields and forest variants never flicker between rebuilds.
pub fn scatter(index: usize) -> u32 {
    let mut h = (index as u32).wrapping_mul(0x9e37_79b1) ^ 0x85eb_ca6b;
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    h ^ (h >> 13)
}

/// Fertile land of a settled town on open plains, where its people farm.
pub fn is_field(terrain: &Terrain, index: usize, climate: &Climate) -> Option<usize> {
    let tile = &terrain.tiles[index];
    let town = usize::from(tile.town.checked_sub(1)?);
    let open = matches!(tile.biome, 5 | 9) && height(terrain, index) > SHORE;
    (climate.settled.get(town) == Some(&true)
        && tile.elevation > terrain.sea_level
        && tile.freshwater == Freshwater::None
        && open
        && tile.fertility > FIELD_FERTILITY
        && !terrain.towns.iter().any(|site| site.tile == index)
        && !climate.is_cleared(index)
        && scatter(index) % 7 < 2)
        .then_some(town)
}

fn swatch(palette: &Palette, name: &str) -> Swatch {
    palette.get(name).unwrap_or(palette.ink)
}

/// What a tile is painted with.
pub fn paint(terrain: &Terrain, palette: &Palette, climate: &Climate, index: usize) -> Paint {
    let tile = &terrain.tiles[index];
    let land = tile.elevation > terrain.sea_level;
    if !land {
        let x = index % terrain.width;
        let y = index / terrain.width;
        let coast = (0..6).any(|edge| {
            neighbour(terrain, x, y, edge)
                .is_some_and(|n| terrain.tiles[n].elevation > terrain.sea_level)
        });
        let (water, sprite) = if coast {
            (palette.shallow_water, SHALLOW)
        } else {
            (palette.deep_water, DEEP)
        };
        return Paint {
            top: water,
            side: water,
            sprite,
            kind: WATER,
        };
    }
    let top = height(terrain, index);
    let rise = (top - SHORE) / ((TERRACES - 1) as f32 * TERRACE);
    let town = terrain
        .towns
        .iter()
        .position(|site| site.tile == index)
        .filter(|&town| climate.settled.get(town) == Some(&true));
    let beach = |ground: &Ground| Paint {
        top: ground.top(rise),
        side: ground.side,
        sprite: BEACH,
        kind: BARE,
    };
    let Some(ground) = palette.biome(tile.biome) else {
        return beach(&palette.beach);
    };
    if town.is_some() && !climate.paved {
        return Paint {
            top: swatch(palette, "soil_light"),
            side: ground.side,
            sprite: BEACH,
            kind: BARE,
        };
    }
    if town.is_some() {
        return Paint {
            top: palette.town.top(rise),
            side: palette.town.side,
            sprite: PLAZA,
            kind: BARE,
        };
    }
    if tile.freshwater != Freshwater::None {
        return Paint {
            top: palette.shallow_water,
            side: ground.side,
            sprite: SHALLOW,
            kind: WATER,
        };
    }
    if (top <= SHORE && !palette.wetland(tile.biome)) || tile.biome == 4 {
        return beach(if tile.biome == 4 {
            ground
        } else {
            &palette.beach
        });
    }
    if let Some(town) = is_field(terrain, index, climate) {
        return Paint {
            top: swatch(palette, climate.field(town)),
            side: ground.side,
            sprite: FIELD,
            kind: BARE,
        };
    }
    let sprite = match tile.biome {
        1..=3 => SCREE,
        6 | 8 => FORESTS[scatter(index) as usize % 2],
        7 => MARSH,
        _ => MEADOW,
    };
    Paint {
        top: ground.top(rise),
        side: ground.side,
        sprite,
        kind: OPEN,
    }
}

/// Builds the whole island. Deterministic: the same terrain always gives the same mesh.
pub fn build(terrain: &Terrain, palette: &Palette, atlas: &Atlas, climate: &Climate) -> ReliefMesh {
    let mut mesh = ReliefMesh::default();
    let corners: [[f32; 2]; 6] = std::array::from_fn(corner);
    for y in 0..terrain.height {
        for x in 0..terrain.width {
            let index = y * terrain.width + x;
            let [cx, cz] = center(terrain, x, y);
            let top = height(terrain, index);
            let paint = paint(terrain, palette, climate, index);
            let cell = atlas.get(paint.sprite);
            let detail = cell.map_or([1.0, PLAIN], |cell| [1.0 / cell.luma.max(0.01), paint.kind]);
            let origin = cell.map_or([0.0; 2], |cell| cell.origin);
            push_top(
                &mut mesh,
                [cx, top, cz],
                &corners,
                paint.top,
                origin,
                detail,
            );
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
                        paint.side,
                    );
                }
            }
        }
    }
    mesh
}

fn push_top(
    mesh: &mut ReliefMesh,
    centre: [f32; 3],
    corners: &[[f32; 2]; 6],
    color: Swatch,
    origin: [f32; 2],
    detail: [f32; 2],
) {
    let base = mesh.positions.len() as u32;
    let linear = color.linear();
    mesh.positions.push(centre);
    for c in corners {
        mesh.positions
            .push([centre[0] + c[0], centre[1], centre[2] + c[1]]);
    }
    mesh.normals.extend([[0.0, 1.0, 0.0]; 7]);
    mesh.colors.extend([linear; 7]);
    mesh.uvs.extend([origin; 7]);
    mesh.ground.extend([detail; 7]);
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
    mesh.uvs.extend([[0.0; 2]; 4]);
    mesh.ground.extend([[1.0, PLAIN]; 4]);
    mesh.indices
        .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn island() -> (Terrain, Palette) {
        (Terrain::generate(42), Palette::load().unwrap())
    }

    fn build(terrain: &Terrain, palette: &Palette) -> ReliefMesh {
        super::build(terrain, palette, &Atlas::load().unwrap(), &Climate::calm())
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
            "pale_gold",
            "soil_light",
            "leaf_light",
            "sand_dark",
        ]
        .iter()
        .map(|name| palette.get(name).unwrap().linear())
        .collect();
        assert!(mesh.colors.iter().all(|c| swatches.contains(c)));
    }

    #[test]
    fn every_tile_centre_finds_its_own_tile_and_the_ground_under_it() {
        let terrain = Terrain::generate(7);
        for index in 0..terrain.tiles.len() {
            let [x, z] = center(&terrain, index % terrain.width, index / terrain.width);
            assert_eq!(tile_at(&terrain, x, z), Some(index));
            assert_eq!(
                ground_at(&terrain, x + 0.1, z - 0.1),
                height(&terrain, index)
            );
        }
        assert_eq!(tile_at(&terrain, -1_000.0, 0.0), None);
        assert_eq!(ground_at(&terrain, 0.0, 1_000.0), 0.0);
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

    #[test]
    fn every_ground_sprite_is_in_the_atlas() {
        let atlas = Atlas::load().unwrap();
        for sprite in SPRITES {
            let cell = atlas
                .get(sprite)
                .unwrap_or_else(|| panic!("{sprite} missing"));
            assert!(cell.luma > 0.0, "{sprite} is blank");
        }
    }

    #[test]
    fn tops_carry_ground_detail_and_sides_stay_plain() {
        let (terrain, palette) = island();
        let mesh = build(&terrain, &palette);
        assert_eq!(mesh.uvs.len(), mesh.positions.len());
        assert_eq!(mesh.ground.len(), mesh.positions.len());
        for (normal, ground) in mesh.normals.iter().zip(&mesh.ground) {
            if normal[1] == 1.0 {
                assert!(ground[1] == OPEN || ground[1] == BARE || ground[1] == WATER);
                assert!(ground[0].is_finite() && ground[0] >= 1.0);
            } else {
                assert_eq!(ground[1], PLAIN);
            }
        }
        let open = mesh.ground.iter().filter(|g| g[1] == OPEN).count();
        assert!(open > 0, "some ground can hold snow");
    }

    #[test]
    fn fields_follow_the_season_and_dry_out_in_a_drought() {
        let (terrain, palette) = island();
        let calm = Climate::calm();
        let fields: Vec<(usize, usize)> = (0..terrain.tiles.len())
            .filter_map(|i| is_field(&terrain, i, &calm).map(|town| (i, town)))
            .collect();
        assert!(
            fields.len() > 10,
            "settled towns farm, got {}",
            fields.len()
        );
        let town = fields[0].1;
        let mut dry = calm;
        dry.dry[town] = true;
        let mut harvest = calm;
        harvest.season = crate::seasons::Season::Harvest;
        for (index, owner) in fields {
            let spring = paint(&terrain, &palette, &calm, index).top;
            assert_eq!(spring, palette.get("grass_light").unwrap());
            assert_eq!(
                paint(&terrain, &palette, &harvest, index).top,
                palette.get("pale_gold").unwrap()
            );
            let parched = paint(&terrain, &palette, &dry, index).top;
            assert_eq!(parched == palette.get("sand_dark").unwrap(), owner == town);
        }
    }

    #[test]
    fn a_town_nobody_lives_in_has_no_fields_and_no_plaza() {
        let (terrain, palette) = island();
        let mut climate = Climate::calm();
        climate.settled[0] = false;
        let site = terrain.towns[0].tile;
        assert_ne!(paint(&terrain, &palette, &climate, site).sprite, PLAZA);
        assert_eq!(
            paint(&terrain, &palette, &Climate::calm(), site).sprite,
            PLAZA
        );
        assert!((0..terrain.tiles.len()).all(|i| is_field(&terrain, i, &climate) != Some(0)));
    }
}
