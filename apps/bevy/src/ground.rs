//! The shape of the land. The simulation counts in hexagons; the island is drawn as one rolling
//! surface that passes through every tile's height at its centre and slopes between them, so
//! the grid is the game's bookkeeping and not what the eye sees.
//!
//! Everything that stands on the island asks this file how high the ground is under it: the
//! relief samples `surface` for its mesh, and houses, trees, people and animals are set down
//! with `settle`, `stand` or `found`.
use crate::relief::{self, ReliefMesh, RADIUS, ROW, SPACING};
use crate::scenery::Point;
use strata_sim::terrain::{Freshwater, Terrain};

/// How far a tile's height reaches: nothing at a neighbour's centre, so each centre keeps its
/// own tile's height exactly.
const REACH: f32 = 1.0;
/// The bed of the sea beside land, and out in open water. The water lies at 0 over both.
const SHALLOWS: f32 = -0.07;
const DEEP: f32 = -0.25;
/// A town's plaza is levelled ground: flat to here from its centre, eased out over `EASE`.
pub const LEVEL: f32 = 0.43;
const EASE: f32 = 0.45;
/// Low swells and small bumps, so no slope is a ruled line and no shore follows a hexagon.
const SWELL: f32 = 0.028;
const BUMP: f32 = 0.008;
/// How far a border between two kinds of ground strays from the edge of its tile.
pub const STRAY: f32 = 0.17;
/// A stream: half its width, how far the banks ease in, and how deep it cuts.
const STREAM: f32 = 0.13;
const BANK: f32 = 0.2;
const CUT: f32 = 0.035;
/// A pond with no stream in or out.
const POND: f32 = 0.27;
/// How much narrower a stream is where it springs from the ground than where it runs, and how
/// much wider on each side it opens by the time it reaches the sea.
const SPRING: f32 = 0.075;
const MOUTH: f32 = 0.3;

fn hash(x: i32, z: i32, salt: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (z as u32).wrapping_mul(0x85EB_CA77)
        ^ salt.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h & 0xFFFF) as f32 / 65535.0
}

/// Smooth noise in -1..1 that belongs to the place, not to the tile: the same at the same
/// point whoever asks.
pub fn noise(x: f32, z: f32, salt: u32) -> f32 {
    let (fx, fz) = (x.floor(), z.floor());
    let (tx, tz) = (x - fx, z - fz);
    let (sx, sz) = (tx * tx * (3.0 - 2.0 * tx), tz * tz * (3.0 - 2.0 * tz));
    let (ix, iz) = (fx as i32, fz as i32);
    let near = hash(ix, iz, salt) * (1.0 - sx) + hash(ix + 1, iz, salt) * sx;
    let far = hash(ix, iz + 1, salt) * (1.0 - sx) + hash(ix + 1, iz + 1, salt) * sx;
    (near * (1.0 - sz) + far * sz) * 2.0 - 1.0
}

/// A point moved a little, the same way for everyone: what makes a border wander.
pub fn strayed(x: f32, z: f32) -> [f32; 2] {
    [
        x + STRAY * (noise(x * 2.1, z * 2.1, 11) + 0.5 * noise(x * 5.3, z * 5.3, 12)) / 1.5,
        z + STRAY * (noise(x * 2.1, z * 2.1, 13) + 0.5 * noise(x * 5.3, z * 5.3, 14)) / 1.5,
    ]
}

fn xy(terrain: &Terrain, index: usize) -> (usize, usize) {
    (index % terrain.width, index / terrain.width)
}

fn is_sea(terrain: &Terrain, index: usize) -> bool {
    terrain.tiles[index].elevation <= terrain.sea_level
}

/// Fresh water that is drawn: a town paves over the stream on its own tile.
fn is_fresh(terrain: &Terrain, index: usize) -> bool {
    !is_sea(terrain, index)
        && terrain.tiles[index].freshwater != Freshwater::None
        && !is_site(terrain, index)
}

fn around(terrain: &Terrain, index: usize) -> impl Iterator<Item = Option<usize>> + '_ {
    let (x, y) = xy(terrain, index);
    (0..6).map(move |edge| relief::neighbour(terrain, x, y, edge))
}

/// The height a tile pulls the land towards: its own top, or the sea bed.
fn pull(terrain: &Terrain, index: usize) -> f32 {
    if !is_sea(terrain, index) {
        return relief::height(terrain, index);
    }
    let coast = around(terrain, index)
        .flatten()
        .any(|next| !is_sea(terrain, next));
    if coast {
        SHALLOWS
    } else {
        DEEP
    }
}

fn centre(terrain: &Terrain, index: usize) -> [f32; 2] {
    let (x, y) = xy(terrain, index);
    relief::center(terrain, x, y)
}

fn is_site(terrain: &Terrain, index: usize) -> bool {
    terrain.towns.iter().any(|site| site.tile == index)
}

pub fn to_segment(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let (abx, abz) = (b[0] - a[0], b[1] - a[1]);
    let t = (((p[0] - a[0]) * abx + (p[1] - a[1]) * abz) / (abx * abx + abz * abz).max(1e-9))
        .clamp(0.0, 1.0);
    (p[0] - a[0] - abx * t).hypot(p[1] - a[1] - abz * t)
}

fn inside(p: [f32; 2], a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> bool {
    let side =
        |u: [f32; 2], v: [f32; 2]| (v[0] - u[0]) * (p[1] - u[1]) - (v[1] - u[1]) * (p[0] - u[0]);
    let (d1, d2, d3) = (side(a, b), side(b, c), side(c, a));
    !((d1 < 0.0 || d2 < 0.0 || d3 < 0.0) && (d1 > 0.0 || d2 > 0.0 || d3 > 0.0))
}

/// How far along a piece of stream the point nearest to `p` is, from 0 at `a` to 1 at `b`.
fn part_way(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let (abx, abz) = (b[0] - a[0], b[1] - a[1]);
    let along = (p[0] - a[0]) * abx + (p[1] - a[1]) * abz;
    (along / (abx * abx + abz * abz).max(1e-9)).clamp(0.0, 1.0)
}

/// Whether a stream springs up on this tile: one end of it is here, and the sea is not beside.
pub fn is_spring(terrain: &Terrain, index: usize) -> bool {
    if !is_fresh(terrain, index) || terrain.tiles[index].freshwater != Freshwater::River {
        return false;
    }
    let beside = |is: fn(&Terrain, usize) -> bool| {
        let next = around(terrain, index).flatten();
        next.filter(|&next| is(terrain, next)).count()
    };
    beside(is_fresh) == 1 && beside(is_sea) == 0
}

/// How far a point is from the water of one freshwater tile: its streams run from its centre
/// to each freshwater tile beside it, a lake fills the ground between three of them, an end
/// by the sea runs out to it and a tile alone is a pond. A stream begins as a thread at its
/// spring, and opens where it meets the sea.
fn to_water(terrain: &Terrain, index: usize, p: [f32; 2]) -> f32 {
    let here = centre(terrain, index);
    let next: Vec<Option<usize>> = around(terrain, index).collect();
    let fresh: Vec<bool> = next
        .iter()
        .map(|n| n.is_some_and(|n| is_fresh(terrain, n)))
        .collect();
    let streams = fresh.iter().filter(|&&on| on).count();
    let thin = |spring: bool| if spring { SPRING } else { 0.0 };
    let mine = thin(is_spring(terrain, index));
    let mut best = f32::MAX;
    for edge in 0..6 {
        if !fresh[edge] {
            continue;
        }
        let Some(tile) = next[edge] else { continue };
        let a = centre(terrain, tile);
        let away = to_segment(p, here, a);
        // The same from both ends: each tile measures the piece that joins them.
        if away < best {
            let t = part_way(p, here, a);
            let narrow = mine * (1.0 - t) + thin(is_spring(terrain, tile)) * t;
            best = best.min(away + narrow);
        }
        if fresh[(edge + 1) % 6] {
            if let Some(b) = next[(edge + 1) % 6] {
                if inside(p, here, a, centre(terrain, b)) {
                    return 0.0;
                }
            }
        }
    }
    if streams < 2 {
        let sea = next.iter().flatten().find(|&&n| is_sea(terrain, n));
        match sea {
            Some(&sea) => {
                let sea = centre(terrain, sea);
                let t = part_way(p, here, sea);
                best = best.min(to_segment(p, here, sea) - MOUTH * t * t);
            }
            None if streams == 0 => {
                best = best.min((p[0] - here[0]).hypot(p[1] - here[1]) - (POND - STREAM))
            }
            None => {}
        }
    }
    best
}

/// Which tiles have fresh water on them or beside them, worked out once for a whole mesh.
pub struct Streams(Vec<bool>);

impl Streams {
    pub fn of(terrain: &Terrain) -> Self {
        Self(
            (0..terrain.tiles.len())
                .map(|index| {
                    is_fresh(terrain, index)
                        || around(terrain, index)
                            .flatten()
                            .any(|next| is_fresh(terrain, next))
                })
                .collect(),
        )
    }

    /// `water`, without looking where there is none.
    pub fn water(&self, terrain: &Terrain, x: f32, z: f32) -> f32 {
        match relief::tile_at(terrain, x, z) {
            Some(index) if self.0[index] => water(terrain, x, z),
            _ => 0.0,
        }
    }
}

/// Which tiles are open sea: sea, with only sea beside them and no coast beside those. Their
/// bed is level and deep all over, so the water on them is one flat sheet of one color.
pub fn open_sea(terrain: &Terrain) -> Vec<bool> {
    let far = |index: usize| {
        is_sea(terrain, index)
            && around(terrain, index)
                .flatten()
                .all(|next| is_sea(terrain, next))
    };
    (0..terrain.tiles.len())
        .map(|index| far(index) && around(terrain, index).flatten().all(far))
        .collect()
}

/// The pull and the plaza of every tile, worked out once for a whole mesh.
pub struct Shape {
    pull: Vec<f32>,
    site: Vec<bool>,
    streams: Streams,
}

impl Shape {
    pub fn of(terrain: &Terrain) -> Self {
        Self {
            pull: (0..terrain.tiles.len()).map(|i| pull(terrain, i)).collect(),
            site: (0..terrain.tiles.len())
                .map(|i| is_site(terrain, i))
                .collect(),
            streams: Streams::of(terrain),
        }
    }

    /// `settle`, the same to the last bit, for setting down many things at once.
    pub fn settle(&self, terrain: &Terrain, at: Point) -> Point {
        let flat = relief::ground_at(terrain, at[0], at[2]);
        let level = self.surface(terrain, at[0], at[2]).max(0.0);
        [at[0], at[1] - flat + level, at[2]]
    }

    /// `stand`, the same to the last bit.
    pub fn stand(&self, terrain: &Terrain, at: Point) -> Point {
        [at[0], self.surface(terrain, at[0], at[2]).max(0.0), at[2]]
    }

    /// `surface`, the same to the last bit.
    pub fn surface(&self, terrain: &Terrain, x: f32, z: f32) -> f32 {
        shaped(
            terrain,
            x,
            z,
            |tile| self.pull[tile],
            |tile| self.site[tile],
            |x, z| self.streams.water(terrain, x, z),
        )
    }
}

/// The tile a point is on, or the tile of the map's edge nearest to it.
fn nearest(terrain: &Terrain, x: f32, z: f32) -> usize {
    let row = (z / ROW + terrain.height as f32 / 2.0)
        .round()
        .clamp(0.0, terrain.height as f32 - 1.0) as usize;
    let shift = if row % 2 == 1 { 0.5 } else { 0.0 };
    let column = (x / SPACING + terrain.width as f32 / 2.0 - shift)
        .round()
        .clamp(0.0, terrain.width as f32 - 1.0) as usize;
    row * terrain.width + column
}

/// How much of a stream, lake or pond a point is in: 0 on dry land, rising over the bank to 1
/// in the water. Over 0.5 it is drawn as water.
pub fn water(terrain: &Terrain, x: f32, z: f32) -> f32 {
    let Some(index) = relief::tile_at(terrain, x, z) else {
        return 0.0;
    };
    let p = strayed(x, z);
    let wide = STREAM + 0.035 * noise(x * 1.3, z * 1.3, 21);
    let mut nearest = f32::MAX;
    for tile in std::iter::once(index).chain(around(terrain, index).flatten()) {
        if is_fresh(terrain, tile) {
            nearest = nearest.min(to_water(terrain, tile, p));
        }
    }
    ((wide + BANK * 0.5 - nearest) / BANK).clamp(0.0, 1.0)
}

/// The height of the land at a point, bed of the sea included (below 0). At a tile's centre it
/// is that tile's height; between centres it slopes.
pub fn surface(terrain: &Terrain, x: f32, z: f32) -> f32 {
    shaped(
        terrain,
        x,
        z,
        |tile| pull(terrain, tile),
        |tile| is_site(terrain, tile),
        |x, z| water(terrain, x, z),
    )
}

fn shaped(
    terrain: &Terrain,
    x: f32,
    z: f32,
    pull: impl Fn(usize) -> f32,
    is_site: impl Fn(usize) -> bool,
    water: impl Fn(f32, f32) -> f32,
) -> f32 {
    // Just off the map the land carries on from the edge tile, so the rim has no wall; further
    // out nothing reaches and the sea is deep.
    let index = nearest(terrain, x, z);
    let (mut sum, mut weight) = (0.0, 0.0);
    // How much of a plaza this point is, and the height that plaza is levelled to.
    let (mut level, mut floor) = (0.0_f32, 0.0);
    for tile in std::iter::once(index).chain(around(terrain, index).flatten()) {
        let [cx, cz] = centre(terrain, tile);
        let d = (x - cx).hypot(z - cz);
        if d >= REACH {
            continue;
        }
        let fall = REACH * REACH - d * d;
        let w = fall * fall;
        if is_site(tile) {
            let flat = ((LEVEL + EASE - d) / EASE).clamp(0.0, 1.0);
            let flat = flat * flat * (3.0 - 2.0 * flat);
            if flat > level {
                (level, floor) = (flat, pull(tile));
            }
        }
        sum += w * pull(tile);
        weight += w;
    }
    let mut h = if weight > 0.0 { sum / weight } else { DEEP };
    let rough = SWELL * noise(x * 1.7, z * 1.7, 1) + BUMP * noise(x * 6.1, z * 6.1, 2);
    h = (h + rough) * (1.0 - level) + floor * level;
    h - CUT * water(x, z)
}

/// What a foot, a wheel or a hull rests on at a point: the land, or the water over it.
pub fn level(terrain: &Terrain, x: f32, z: f32) -> f32 {
    surface(terrain, x, z).max(0.0)
}

/// A point that was set down on its tile as if the tile were flat, moved to where the land
/// really is under it. What was above the ground stays as far above it.
pub fn settle(terrain: &Terrain, at: Point) -> Point {
    let flat = relief::ground_at(terrain, at[0], at[2]);
    [at[0], at[1] - flat + level(terrain, at[0], at[2]), at[2]]
}

/// A point on the ground itself: where somebody walking is standing.
pub fn stand(terrain: &Terrain, at: Point) -> Point {
    [at[0], level(terrain, at[0], at[2]), at[2]]
}

/// The corners of the ground a building of this span takes, standing at a point.
fn under((low, high): (Point, Point), at: Point, yaw: f32, scale: f32) -> [[f32; 2]; 4] {
    let (s, c) = yaw.sin_cos();
    [
        [low[0], low[2]],
        [high[0], low[2]],
        [high[0], high[2]],
        [low[0], high[2]],
    ]
    .map(|p| {
        let (px, pz) = (p[0] * scale, p[1] * scale);
        [at[0] + px * c - pz * s, at[2] + px * s + pz * c]
    })
}

/// How high the floor of a building is: it clears the highest ground anywhere under it, eaves
/// included. What belongs to the building, like the smoke of its hearth, is measured from here.
pub fn floor(terrain: &Terrain, span: (Point, Point), at: Point, yaw: f32, scale: f32) -> f32 {
    under(span, at, yaw, scale)
        .iter()
        .fold(level(terrain, at[0], at[2]), |top, p| {
            top.max(level(terrain, p[0], p[1]))
        })
}

/// Lays something thin over the land, like the trodden earth of a yard: every point of it
/// rises and falls with the ground, instead of cutting into the slope or hanging over it.
pub fn drape(into: &mut ReliefMesh, terrain: &Terrain, part: &ReliefMesh, at: Point, yaw: f32) {
    let first = into.positions.len();
    let flat = relief::ground_at(terrain, at[0], at[2]);
    crate::kit::place(into, part, at, yaw);
    for point in &mut into.positions[first..] {
        point[1] += level(terrain, point[0], point[2]) - flat;
    }
}

/// Sets a building down on sloping ground the way builders do: level, at the height of the
/// highest ground under it, on a footing of packed earth that fills the gap on the low side.
#[allow(clippy::too_many_arguments)]
pub fn found(
    into: &mut ReliefMesh,
    terrain: &Terrain,
    part: &ReliefMesh,
    span: (Point, Point),
    at: Point,
    yaw: f32,
    scale: f32,
    earth: [f32; 4],
) {
    // The ground a building takes is given, not measured from `part`: a mill whose sails are
    // turning stands on the same footing as the mill at rest.
    if part.positions.is_empty() {
        return;
    }
    let raised = bed(into, terrain, span, at, yaw, scale, earth);
    crate::kit::place_scaled(into, part, raised, yaw, scale);
}

/// The footing of a building without the building, and where its floor is: for one whose drawing
/// is shared with its neighbours, whatever the slope each of them stands on.
pub fn bed(
    into: &mut ReliefMesh,
    terrain: &Terrain,
    span: (Point, Point),
    at: Point,
    yaw: f32,
    scale: f32,
    earth: [f32; 4],
) -> Point {
    let flat = relief::ground_at(terrain, at[0], at[2]);
    let top = floor(terrain, span, at, yaw, scale);
    // The footing is under the walls, not the eaves: as wide as the roof it would be a terrace.
    let corners = under(span, at, yaw, 0.8 * scale);
    let bottom = corners
        .iter()
        .fold(top, |a, p| a.min(level(terrain, p[0], p[1])));
    if top - bottom > 0.004 {
        footing(into, corners, top, bottom - 0.01, earth);
    }
    [at[0], at[1] - flat + top, at[2]]
}

fn footing(into: &mut ReliefMesh, corners: [[f32; 2]; 4], top: f32, bottom: f32, color: [f32; 4]) {
    let middle = [
        corners.iter().map(|c| c[0]).sum::<f32>() / 4.0,
        corners.iter().map(|c| c[1]).sum::<f32>() / 4.0,
    ];
    for k in 0..4 {
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let len = dx.hypot(dz).max(1e-6);
        // The side faces away from the middle, whichever way the corners turn.
        let out = [dz / len, -dx / len];
        let away = out[0] * ((a[0] + b[0]) / 2.0 - middle[0])
            + out[1] * ((a[1] + b[1]) / 2.0 - middle[1])
            > 0.0;
        let normal = if away {
            [out[0], 0.0, out[1]]
        } else {
            [-out[0], 0.0, -out[1]]
        };
        let base = into.positions.len() as u32;
        into.positions.extend([
            [a[0], top, a[1]],
            [b[0], top, b[1]],
            [b[0], bottom, b[1]],
            [a[0], bottom, a[1]],
        ]);
        into.normals.extend([normal; 4]);
        into.colors.extend([color; 4]);
        if away {
            into.indices
                .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        } else {
            into.indices
                .extend([base, base + 2, base + 1, base, base + 3, base + 2]);
        }
    }
}

/// The corners of the lattice the relief is drawn on: rows of points `STEP` apart, every other
/// row shifted half a step, so the ground is made of small even triangles.
pub const STEP: f32 = SPACING / 12.0;

/// The lattice that covers the map: its origin, and how many points across and down.
pub fn lattice(terrain: &Terrain) -> ([f32; 2], usize, usize) {
    let [x0, z0] = relief::center(terrain, 0, 0);
    let origin = [x0 - SPACING / 2.0, z0 - RADIUS];
    let wide = (terrain.width as f32 + 0.5) * SPACING;
    let deep = (terrain.height as f32 - 1.0) * ROW + 2.0 * RADIUS;
    let rows = (deep / (STEP * 0.866_025_4)).ceil() as usize + 1;
    (origin, (wide / STEP).ceil() as usize + 2, rows)
}

/// Where point `(i, j)` of the lattice is on the map.
pub fn lattice_point(origin: [f32; 2], i: usize, j: usize) -> [f32; 2] {
    let shift = if j % 2 == 1 { STEP / 2.0 } else { 0.0 };
    [
        origin[0] + i as f32 * STEP + shift,
        origin[1] + j as f32 * STEP * 0.866_025_4,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_land_passes_through_every_tile_and_never_jumps() {
        let terrain = Terrain::generate(42);
        // At a tile's centre the land is at that tile's height, give or take its swell.
        let rough = SWELL + BUMP + CUT;
        for index in 0..terrain.tiles.len() {
            let [x, z] = centre(&terrain, index);
            let h = surface(&terrain, x, z);
            if is_sea(&terrain, index) {
                assert!(h < 0.0, "sea tile {index} is above water: {h}");
            } else {
                assert!(
                    (h - relief::height(&terrain, index)).abs() <= rough + 1e-4,
                    "{index}"
                );
            }
        }
        // No cliffs out of nowhere: a short step never changes the height by much, across
        // tile edges included.
        // (Looked at inside the map: past its edge there is only open sea.)
        let [x0, z0] = centre(&terrain, terrain.width + 1);
        let mut steepest = 0.0_f32;
        for j in 0..400 {
            for i in 0..400 {
                let (x, z) = (x0 + i as f32 * 0.05, z0 + j as f32 * 0.043);
                let here = surface(&terrain, x, z);
                let step = (surface(&terrain, x + 0.01, z) - here)
                    .abs()
                    .max((surface(&terrain, x, z + 0.01) - here).abs());
                steepest = steepest.max(step);
                assert!(here.is_finite());
            }
        }
        assert!(
            steepest < 0.06,
            "the land jumps {steepest} in a hundredth of a tile"
        );
        // The quick way of asking, used for whole meshes, answers the same.
        let shape = Shape::of(&terrain);
        for k in 0..3_000 {
            let (x, z) = (x0 + (k % 61) as f32 * 0.31, z0 + (k / 61) as f32 * 0.37);
            assert_eq!(shape.surface(&terrain, x, z), surface(&terrain, x, z));
            let at = [x, 0.4, z];
            assert_eq!(shape.settle(&terrain, at), settle(&terrain, at));
            assert_eq!(shape.stand(&terrain, at), stand(&terrain, at));
        }
        // Off the map is open sea.
        assert!(surface(&terrain, -1_000.0, 0.0) < DEEP + SWELL + BUMP + 1e-4);
        assert_eq!(level(&terrain, -1_000.0, 0.0), 0.0);
    }

    #[test]
    fn a_plaza_is_level_and_things_settle_onto_the_land() {
        let terrain = Terrain::generate(42);
        for site in &terrain.towns {
            let [x, z] = centre(&terrain, site.tile);
            let h = relief::height(&terrain, site.tile);
            for k in 0..24 {
                let a = k as f32 * 0.2618;
                for r in [0.1, 0.25, 0.4] {
                    let at = surface(&terrain, x + r * a.cos(), z + r * a.sin());
                    assert!(
                        (at - h).abs() < 0.004,
                        "plaza of tile {} at {r}: {at} vs {h}",
                        site.tile
                    );
                }
            }
        }
        // What was authored on a flat tile keeps its height above the ground, wherever it is.
        let land = (0..terrain.tiles.len())
            .find(|&i| !is_sea(&terrain, i) && !is_fresh(&terrain, i))
            .unwrap();
        let [x, z] = centre(&terrain, land);
        let flat = relief::height(&terrain, land);
        for lift in [0.0, 0.3] {
            let at = settle(&terrain, [x + 0.3, flat + lift, z - 0.2]);
            assert!((at[1] - lift - level(&terrain, at[0], at[2])).abs() < 1e-5);
        }
        assert_eq!(stand(&terrain, [x, 9.0, z])[1], level(&terrain, x, z));
        // On the sea things float: they are not dragged to the bottom.
        let sea = (0..terrain.tiles.len())
            .find(|&i| is_sea(&terrain, i))
            .unwrap();
        let [sx, sz] = centre(&terrain, sea);
        assert_eq!(settle(&terrain, [sx, 0.0, sz])[1], 0.0);
    }

    #[test]
    fn streams_run_where_the_fresh_water_is_and_borders_wander() {
        // The map new games are played on: it has rivers.
        let terrain = Terrain::watersheds(42);
        let fresh: Vec<usize> = (0..terrain.tiles.len())
            .filter(|&i| is_fresh(&terrain, i))
            .collect();
        assert!(fresh.len() > 8, "this island has rivers");
        let mut wet = 0;
        for &index in &fresh {
            let [x, z] = centre(&terrain, index);
            // Water somewhere near the middle of every freshwater tile, narrower than the tile.
            let near = (0..49).any(|k| {
                let (dx, dz) = ((k % 7) as f32 - 3.0, (k / 7) as f32 - 3.0);
                water(&terrain, x + dx * 0.07, z + dz * 0.07) > 0.5
            });
            wet += usize::from(near);
        }
        assert_eq!(wet, fresh.len());
        // Dry land far from any fresh water stays dry.
        for index in 0..terrain.tiles.len() {
            let dry = !is_fresh(&terrain, index)
                && around(&terrain, index)
                    .flatten()
                    .all(|n| !is_fresh(&terrain, n));
            if dry {
                let [x, z] = centre(&terrain, index);
                assert_eq!(water(&terrain, x, z), 0.0);
            }
        }
        // A border strays, but never further than it says.
        let mut moved = 0.0_f32;
        for k in 0..2_000 {
            let (x, z) = (k as f32 * 0.137 - 40.0, k as f32 * 0.071 - 20.0);
            let [sx, sz] = strayed(x, z);
            moved = moved.max((sx - x).abs().max((sz - z).abs()));
            assert_eq!(strayed(x, z), [sx, sz]);
        }
        assert!(moved > STRAY * 0.4 && moved <= STRAY + 1e-5, "{moved}");
    }

    #[test]
    fn a_house_on_a_slope_stands_level_on_a_footing() {
        let terrain = Terrain::generate(42);
        let part = ReliefMesh {
            positions: vec![
                [-0.08, 0.0, -0.06],
                [0.08, 0.0, -0.06],
                [0.08, 0.1, 0.06],
                [-0.08, 0.1, 0.06],
            ],
            normals: vec![[0.0, 1.0, 0.0]; 4],
            colors: vec![[1.0; 4]; 4],
            indices: vec![0, 1, 2, 0, 2, 3],
            ..ReliefMesh::default()
        };
        let mut footed = 0;
        for index in 0..terrain.tiles.len() {
            if is_sea(&terrain, index) || is_site(&terrain, index) {
                continue;
            }
            let [x, z] = centre(&terrain, index);
            let at = [x + 0.25, relief::height(&terrain, index), z + 0.2];
            let mut out = ReliefMesh::default();
            let span = crate::kit::bounds(&part);
            found(&mut out, &terrain, &part, span, at, 0.7, 1.0, [0.5; 4]);
            let n = out.positions.len();
            let floor = out.positions[n - 4][1];
            // Level, and nowhere under it does the ground stand higher than its floor.
            assert_eq!(out.positions[n - 3][1], floor);
            for p in &out.positions[n - 4..] {
                assert!(level(&terrain, p[0], p[2]) <= floor + 0.012, "tile {index}");
            }
            assert!(floor >= level(&terrain, at[0], at[2]) - 1e-5);
            footed += usize::from(n > 4);
            // The footing reaches from the floor down into the ground.
            if n > 4 {
                let lowest = out.positions[..n - 4]
                    .iter()
                    .map(|p| p[1])
                    .fold(f32::MAX, f32::min);
                assert!(lowest < floor);
            }
        }
        assert!(footed > 0, "some houses stand on slopes");
    }

    #[test]
    fn a_yard_lies_on_the_slope_it_is_trodden_into() {
        let terrain = Terrain::generate(42);
        let part = ReliefMesh {
            positions: vec![[-0.2, 0.004, -0.2], [0.2, 0.004, -0.2], [0.0, 0.03, 0.2]],
            normals: vec![[0.0, 1.0, 0.0]; 3],
            colors: vec![[1.0; 4]; 3],
            indices: vec![0, 1, 2],
            ..ReliefMesh::default()
        };
        let mut uneven = 0;
        for index in (0..terrain.tiles.len()).filter(|&i| !is_sea(&terrain, i)) {
            let [x, z] = centre(&terrain, index);
            let at = [x + 0.22, relief::height(&terrain, index), z];
            let mut out = ReliefMesh::default();
            drape(&mut out, &terrain, &part, at, 0.5);
            for (p, own) in out.positions.iter().zip(&part.positions) {
                let over = p[1] - level(&terrain, p[0], p[2]);
                assert!((over - own[1]).abs() < 1e-4, "tile {index}: {over}");
            }
            uneven += usize::from((out.positions[0][1] - out.positions[1][1]).abs() > 0.01);
        }
        assert!(uneven > 0, "some yards lie on slopes");
    }
}
