//! The island as one 3D relief, built from the simulation's own hex terrain.
//!
//! Each land tile is a hexagonal column whose height is its elevation in terraces, so the map reads
//! as a diorama with exaggerated relief (Biblia de arte v2, §3). Sea tiles are flat hexes at sea
//! level; the ones touching land are shallow. Only side faces that can be seen are built.
//! Tops carry the packed pixel art as ground detail (`atlas`), chosen by biome and by what the
//! towns do with the land: fields change color with the season and dry out in a drought.
//! The geometry is a pure function of the terrain and the climate, so it is tested without a window.
use strata_sim::demo_world::MAX_TOWNS;
use strata_sim::terrain::{Freshwater, Terrain, TownSite};

use crate::deeds::Whose;
use crate::palette::{Ground, Palette, Swatch};
use crate::roads::{Made, Roads};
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
/// Ploughed land: snow lies in its furrows and leaves the ridges bare.
pub const TILLED: f32 = 1.25;
/// Ground people walk all day, a plaza or the earth of a yard: snow is left only in patches.
pub const TRODDEN: f32 = 1.4;
/// Patterned ground that never holds snow: water, sand, roads, what has just burnt.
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
    let biome = climate.biome(terrain, index);
    let open = matches!(biome, 5 | 9) && height(terrain, index) > SHORE;
    (climate.settled.get(town) == Some(&true)
        && tile.elevation > terrain.sea_level
        && tile.freshwater == Freshwater::None
        && open
        // What a town has cleared it sows, poor as the soil of a wood is.
        && (tile.fertility > FIELD_FERTILITY || biome != tile.biome)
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
    let field = is_field(terrain, index, climate);
    paint_land(terrain, palette, climate, index, rise, true, field)
}

/// Whether a tile is in the share of its town's land, in percent, that something lies on. It
/// lies in drifts, so what is left of it as it goes is a few patches and not a speckle.
fn patchy(terrain: &Terrain, index: usize, share: u8) -> bool {
    if share == 0 {
        return false;
    }
    let [x, z] = center(terrain, index % terrain.width, index / terrain.width);
    // Noise gathers round its middle: this spreads it so a half is about half the land.
    let drift = crate::ground::noise(x * 0.42, z * 0.42, 77) * 0.75 + 0.5;
    drift * 100.0 < f32::from(share)
}

/// What the land of a tile is painted with, at a height between the shore (0) and the peaks (1).
/// `whole` paints the tile as one flat piece, water and strand included; otherwise only its
/// dry ground, for a relief that draws streams and shores where they really run.
fn paint_land(
    terrain: &Terrain,
    palette: &Palette,
    climate: &Climate,
    index: usize,
    rise: f32,
    whole: bool,
    field: Option<usize>,
) -> Paint {
    let tile = &terrain.tiles[index];
    let biome = climate.biome(terrain, index);
    let top = height(terrain, index);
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
    let Some(ground) = palette.biome(biome) else {
        return beach(&palette.beach);
    };
    if town.is_some_and(|town| !climate.paved[town]) {
        return Paint {
            top: swatch(palette, "soil_light"),
            side: ground.side,
            sprite: BEACH,
            kind: TRODDEN,
        };
    }
    if town.is_some() {
        return Paint {
            top: palette.town.top(rise),
            side: palette.town.side,
            sprite: PLAZA,
            kind: TRODDEN,
        };
    }
    if whole && tile.freshwater != Freshwater::None {
        return Paint {
            top: palette.shallow_water,
            side: ground.side,
            sprite: SHALLOW,
            kind: WATER,
        };
    }
    if (whole && top <= SHORE && !palette.wetland(biome)) || biome == 4 {
        return beach(if biome == 4 { ground } else { &palette.beach });
    }
    let owner = usize::from(tile.town).checked_sub(1);
    let share = |of: &[u8; MAX_TOWNS]| owner.and_then(|t| of.get(t)).copied().unwrap_or(0);
    if patchy(terrain, index, share(&climate.ash)) {
        // An eruption's ash lies over field, meadow and wood alike.
        return Paint {
            top: swatch(
                palette,
                if field.is_some() {
                    "rock_dark"
                } else {
                    "rock_mid"
                },
            ),
            side: ground.side,
            sprite: if field.is_some() { FIELD } else { SCREE },
            kind: BARE,
        };
    }
    if let Some(town) = field {
        let burnt = scatter(index * 5 + 1) % 100 < u32::from(climate.scorched[town]);
        let crop = if burnt {
            "warm_charcoal"
        } else {
            climate.field(town)
        };
        return Paint {
            top: swatch(palette, crop),
            side: ground.side,
            sprite: FIELD,
            kind: if burnt { BARE } else { TILLED },
        };
    }
    let sprite = match biome {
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

/// What one small piece of ground is painted with: the tile it falls to (borders wander, so not
/// always the tile it lies in) and that tile's field if it is one, then how high it is, how
/// level (1 flat, 0 a wall) and how much of a stream runs over it.
fn face(
    terrain: &Terrain,
    palette: &Palette,
    climate: &Climate,
    (owner, field): (usize, Option<usize>),
    (high, up, wet): (f32, f32, f32),
    road: Option<Made>,
) -> Paint {
    let water = Paint {
        top: palette.shallow_water,
        side: palette.shallow_water,
        sprite: SHALLOW,
        kind: WATER,
    };
    if wet > 0.5 {
        return water;
    }
    let tile = &terrain.tiles[owner];
    let rise = ((high - SHORE) / ((TERRACES - 1) as f32 * TERRACE)).clamp(0.0, 1.0);
    let sand = Paint {
        top: palette.beach.top(rise),
        side: palette.beach.side,
        sprite: BEACH,
        kind: BARE,
    };
    // A road, but for the plaza it comes to.
    let is_plaza = || {
        let here = |site: &TownSite| site.tile == owner;
        (terrain.towns.iter().position(here))
            .is_some_and(|town| climate.settled.get(town) == Some(&true))
    };
    if let Some(made) = road.filter(|_| tile.elevation > terrain.sea_level && !is_plaza()) {
        let (top, sprite) = match made {
            Made::Trail => ("soil_light", BEACH),
            Made::Cart => ("road_light", BEACH),
            Made::Paved => ("road_light", PLAZA),
            Made::Asphalt => ("rock_dark", PLAZA),
        };
        return Paint {
            top: swatch(palette, top),
            side: palette.beach.side,
            sprite,
            // Trodden all winter: no snow lies on it.
            kind: BARE,
        };
    }
    // The bank of a stream, and the strand: whatever the sea leaves is sand, whoever's tile.
    if wet > 0.0 {
        return sand;
    }
    let sea = tile.elevation <= terrain.sea_level;
    let marsh = !sea && palette.wetland(tile.biome);
    if sea || (high < STRAND && !marsh) {
        return sand;
    }
    let mut paint = paint_land(terrain, palette, climate, owner, rise, false, field);
    // Ground too steep to hold soil shows the rock under it.
    if up < STEEP && paint.sprite != PLAZA {
        paint = Paint {
            top: paint.side,
            side: paint.side,
            sprite: SCREE,
            kind: PLAIN,
        };
    }
    paint
}

/// How high the sea's sand reaches up the shore, and below what tilt the ground is bare rock.
const STRAND: f32 = 0.05;
const STEEP: f32 = 0.8;
/// How deep the water is before it is drawn as deep water, and how shallow before it foams.
const DROP_OFF: f32 = -0.14;
/// How much the edge of deep water wanders, in depth.
const SHELF: f32 = 0.05;
const SURF: f32 = -0.012;

/// The lie of the land: everything about the relief that only the terrain decides, worked out
/// once. Seasons, fields and towns repaint it; they do not reshape it.
#[derive(Debug, Clone, PartialEq)]
pub struct Lay {
    origin: [f32; 2],
    /// Points of the lattice across and down.
    pub across: usize,
    pub rows: usize,
    heights: Vec<f32>,
    cells: Vec<Cell>,
    /// What the terrain was, to know when a new island needs a new lie.
    mark: (usize, u64),
}

/// One cell of the lattice.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Cell {
    /// The tile it is painted as. Off the map there is nothing to paint.
    owner: Option<u16>,
    /// Open sea all over: one flat sheet of deep water.
    open: bool,
    /// Whether it is in a stream (255), on its bank (1) or dry (0).
    wet: u8,
}

fn mark(terrain: &Terrain) -> (usize, u64) {
    let mut hash = 0xCBF2_9CE4_8422_2325_u64;
    for tile in &terrain.tiles {
        for byte in [
            tile.elevation,
            tile.biome,
            u8::from(tile.freshwater != Freshwater::None),
        ] {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3);
        }
    }
    for site in &terrain.towns {
        hash = (hash ^ site.tile as u64).wrapping_mul(0x0100_0000_01B3);
    }
    (terrain.width, hash)
}

impl Lay {
    /// Whether this is the lie of that terrain.
    pub fn fits(&self, terrain: &Terrain) -> bool {
        self.mark == mark(terrain)
    }

    pub fn of(terrain: &Terrain) -> Self {
        use crate::ground::{self, lattice, lattice_point};
        let (origin, across, rows) = lattice(terrain);
        let at = |i: usize, j: usize| lattice_point(origin, i, j);
        let shape = ground::Shape::of(terrain);
        let heights: Vec<f32> = (0..rows * across)
            .map(|n| {
                let [x, z] = at(n % across, n / across);
                shape.surface(terrain, x, z)
            })
            .collect();
        let streams = ground::Streams::of(terrain);
        let open = ground::open_sea(terrain);
        // Both triangles of a cell are painted alike, from the cell's middle: borders then
        // run in small even steps instead of a sawtooth of single triangles.
        let cells = (0..rows * across)
            .map(|n| {
                let (i, j) = (n % across, n / across);
                let (a, b) = (at(i, j), at(i + 1, j + 1));
                let (mx, mz) = ((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0);
                let Some(home) = tile_at(terrain, mx, mz) else {
                    return Cell {
                        owner: None,
                        open: false,
                        wet: 0,
                    };
                };
                let [sx, sz] = ground::strayed(mx, mz);
                let wet = if open[home] {
                    0.0
                } else {
                    streams.water(terrain, mx, mz)
                };
                Cell {
                    owner: Some(tile_at(terrain, sx, sz).unwrap_or(home) as u16),
                    open: open[home],
                    wet: match wet {
                        w if w > 0.5 => 255,
                        w if w > 0.0 => 1,
                        _ => 0,
                    },
                }
            })
            .collect();
        Self {
            origin,
            across,
            rows,
            heights,
            cells,
            mark: mark(terrain),
        }
    }

    /// Where a point of the lattice is, on the land.
    pub fn point(&self, i: usize, j: usize) -> [f32; 3] {
        let [x, z] = crate::ground::lattice_point(self.origin, i, j);
        [x, self.high(i, j), z]
    }

    /// The point of the lattice at or before a place on the map.
    pub fn nearest(&self, x: f32, z: f32) -> (usize, usize) {
        let down = |v: f32, unit: f32| (v / unit).max(0.0) as usize;
        (
            down(x - self.origin[0], crate::ground::STEP),
            down(z - self.origin[1], crate::ground::STEP * 0.866_025_4),
        )
    }

    pub fn high(&self, i: usize, j: usize) -> f32 {
        self.heights[j.min(self.rows - 1) * self.across + i.min(self.across - 1)]
    }

    /// The slope at a lattice point, from the points round it: the land is shaded as one smooth
    /// form, not facet by facet.
    pub fn normal(&self, i: usize, j: usize) -> [f32; 3] {
        use crate::ground::STEP;
        let high = |i: usize, j: usize| self.high(i, j);
        let dx = (high(i + 1, j) - high(i.saturating_sub(1), j)) / (2.0 * STEP);
        let (a, b) = if j % 2 == 1 {
            (i, i + 1)
        } else {
            (i.saturating_sub(1), i)
        };
        let below = j.saturating_sub(1);
        let dz = ((high(a, j + 1) + high(b, j + 1)) - (high(a, below) + high(b, below)))
            / (4.0 * STEP * 0.866_025_4);
        let len = (dx * dx + 1.0 + dz * dz).sqrt();
        [-dx / len, 1.0 / len, -dz / len]
    }
}

/// The two triangles of a cell, between its row and the next; which way they lean depends on
/// which of the two rows is the shifted one.
pub fn halves(i: usize, j: usize) -> [[(usize, usize); 3]; 2] {
    if j.is_multiple_of(2) {
        [
            [(i, j), (i, j + 1), (i + 1, j)],
            [(i + 1, j), (i, j + 1), (i + 1, j + 1)],
        ]
    } else {
        [
            [(i, j), (i, j + 1), (i + 1, j + 1)],
            [(i, j), (i + 1, j + 1), (i + 1, j)],
        ]
    }
}

/// What a triangle of the lattice is painted with: the land there, unless it is all under
/// water, and the water of the sea over it, unless it is all dry.
pub type Coats = (Option<Paint>, Option<Paint>);

/// Paints the island as the climate has it.
pub struct Brush<'a> {
    lay: &'a Lay,
    terrain: &'a Terrain,
    palette: &'a Palette,
    climate: &'a Climate,
    roads: &'a Roads,
    /// Asked once a tile, not once a triangle.
    fields: Vec<Option<usize>>,
    /// Whose each tile is, while the map colors the land by owner; else empty.
    owners: &'a [Option<Whose>],
    foam: Swatch,
}

impl<'a> Brush<'a> {
    pub fn new(
        lay: &'a Lay,
        terrain: &'a Terrain,
        palette: &'a Palette,
        climate: &'a Climate,
        roads: &'a Roads,
    ) -> Self {
        Self {
            lay,
            terrain,
            palette,
            climate,
            roads,
            fields: (0..terrain.tiles.len())
                .map(|index| is_field(terrain, index, climate))
                .collect(),
            owners: &[],
            foam: palette.get("water_foam").unwrap_or(palette.shallow_water),
        }
    }

    /// The same, with the land colored by owner.
    pub fn owned(self, owners: &'a [Option<Whose>]) -> Self {
        Self { owners, ..self }
    }

    fn colored(&self, index: usize, mut paint: Paint) -> Paint {
        let whose = self.owners.get(index).copied().flatten();
        if let Some(whose) = whose.filter(|_| paint.kind != WATER) {
            paint.top = whose.over(paint.top);
        }
        paint
    }

    /// What a tile's own ground is painted with, low on the shore. All that a change of climate
    /// can change of the relief changes this, or the number that stands for the roads by it.
    pub fn tile(&self, index: usize) -> (Paint, u64) {
        let field = self.fields[index];
        let paint = paint_land(
            self.terrain,
            self.palette,
            self.climate,
            index,
            0.0,
            false,
            field,
        );
        (self.colored(index, paint), self.roads.mark_of(index))
    }

    /// The coats of the two triangles of a cell.
    pub fn cell(&self, i: usize, j: usize) -> [Coats; 2] {
        use crate::ground::noise;
        let lay = self.lay;
        if i + 1 >= lay.across || j + 1 >= lay.rows {
            return [(None, None); 2];
        }
        let cell = lay.cells[j * lay.across + i];
        let Some(owner) = cell.owner.map(usize::from) else {
            return [(None, None); 2];
        };
        let water = |top: Swatch, sprite: &'static str| Paint {
            top,
            side: top,
            sprite,
            kind: WATER,
        };
        let deep = water(self.palette.deep_water, DEEP);
        if cell.open {
            return [(None, Some(deep)); 2];
        }
        // A road is hardly wider than a cell, so each half of it is asked by itself.
        let road = |corners: [(usize, usize); 3]| {
            let [a, b, c] = corners.map(|(i, j)| lay.point(i, j));
            let (x, z) = ((a[0] + b[0] + c[0]) / 3.0, (a[2] + b[2] + c[2]) / 3.0);
            tile_at(self.terrain, x, z).and_then(|home| self.roads.over(home, x, z))
        };
        halves(i, j).map(|corners| {
            let tops = corners.map(|(i, j)| lay.high(i, j));
            let middle = (tops[0] + tops[1] + tops[2]) / 3.0;
            let lowest = tops[0].min(tops[1]).min(tops[2]);
            let highest = tops[0].max(tops[1]).max(tops[2]);
            let land = (highest > 0.0).then(|| {
                let up = corners.map(|(i, j)| lay.normal(i, j)[1]);
                let paint = face(
                    self.terrain,
                    self.palette,
                    self.climate,
                    (owner, self.fields[owner]),
                    (
                        middle,
                        (up[0] + up[1] + up[2]) / 3.0,
                        f32::from(cell.wet) / 255.0,
                    ),
                    road(corners),
                );
                self.colored(owner, paint)
            });
            let sea = (lowest < 0.004).then(|| {
                // The bed falls away in planes from tile to tile: its edge wanders like the rest.
                let [x, _, z] = lay.point(corners[0].0, corners[0].1);
                let wander =
                    SHELF * (noise(x * 1.9, z * 1.9, 31) + 0.5 * noise(x * 5.3, z * 5.3, 32));
                if middle > SURF {
                    water(self.foam, SHALLOW)
                } else if middle > DROP_OFF + wander {
                    water(self.palette.shallow_water, SHALLOW)
                } else {
                    deep
                }
            });
            (land, sea)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atlas::Atlas;

    fn island() -> (Terrain, Palette) {
        (Terrain::generate(42), Palette::load().unwrap())
    }

    /// The finest land and the water of the island, as they are drawn (`chunks`).
    fn parts(terrain: &Terrain, palette: &Palette) -> (ReliefMesh, ReliefMesh) {
        let atlas = Atlas::load().unwrap();
        crate::chunks::finest(terrain, palette, &atlas, &Climate::calm())
    }

    fn build(terrain: &Terrain, palette: &Palette) -> ReliefMesh {
        let (mut mesh, sea) = parts(terrain, palette);
        let first = mesh.positions.len() as u32;
        mesh.positions.extend(sea.positions);
        mesh.normals.extend(sea.normals);
        mesh.colors.extend(sea.colors);
        mesh.uvs.extend(sea.uvs);
        mesh.ground.extend(sea.ground);
        mesh.indices.extend(sea.indices.iter().map(|i| i + first));
        mesh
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
            assert!(
                dot > 0.0,
                "triangle {tri:?} winds against its normal: {a:?} {b:?} {c:?} {n:?}"
            );
        }
    }

    #[test]
    fn the_island_is_one_surface_with_the_sea_laid_over_it() {
        let (terrain, palette) = island();
        let started = std::time::Instant::now();
        let mesh = build(&terrain, &palette);
        println!(
            "{} tiles, {} triangles, built in {:?}",
            terrain.tiles.len(),
            mesh.triangles(),
            started.elapsed()
        );
        assert_eq!(mesh.positions.len(), mesh.indices.len());
        let mut land = 0;
        let mut water = 0;
        for tri in mesh.positions.chunks(3) {
            // Every piece of the land is where the surface says the land is.
            let flat = tri.iter().all(|p| p[1] == 0.0);
            let on = tri
                .iter()
                .all(|p| (p[1] - crate::ground::surface(&terrain, p[0], p[2])).abs() < 1e-5);
            assert!(flat || on, "a piece of ground hangs in the air: {tri:?}");
            if on && !flat {
                land += 1;
                // Nothing of the land is drawn where it is all under water.
                assert!(tri.iter().any(|p| p[1] > 0.0));
            } else {
                water += 1;
            }
            // No wall anywhere: the island has slopes, not sides.
            let n = cross(sub(tri[1], tri[0]), sub(tri[2], tri[0]));
            assert!(n[1].abs() > 1e-6, "a piece of ground stands on edge");
        }
        assert!(land > 0 && water > 0);
        // The land is drawn in pieces small and even: no hexagon of it is drawn whole. Only
        // open sea, which is flat and one color, is laid in sheets.
        let widest = mesh
            .positions
            .chunks(3)
            .filter(|t| t.iter().any(|p| p[1] != 0.0))
            .map(|t| (t[1][0] - t[0][0]).hypot(t[1][2] - t[0][2]))
            .fold(0.0_f32, f32::max);
        assert!(widest < RADIUS / 3.0, "{widest}");
        // Every point of the map has something drawn over it: the sheets leave no hole.
        let mut covered = vec![false; terrain.tiles.len() * 16];
        for tri in mesh.positions.chunks(3) {
            let (lx, hx) = (
                tri.iter().map(|p| p[0]).fold(f32::MAX, f32::min),
                tri.iter().map(|p| p[0]).fold(f32::MIN, f32::max),
            );
            let (lz, hz) = (
                tri.iter().map(|p| p[2]).fold(f32::MAX, f32::min),
                tri.iter().map(|p| p[2]).fold(f32::MIN, f32::max),
            );
            let [x0, z0] = center(&terrain, 0, 0);
            let cell = |v: f32, origin: f32, unit: f32| ((v - origin) / unit * 4.0 + 2.0).floor();
            let inside = |p: [f32; 2]| {
                let side = |a: [f32; 3], b: [f32; 3]| {
                    (b[0] - a[0]) * (p[1] - a[2]) - (b[2] - a[2]) * (p[0] - a[0])
                };
                let (d1, d2, d3) = (
                    side(tri[0], tri[1]),
                    side(tri[1], tri[2]),
                    side(tri[2], tri[0]),
                );
                !((d1 < 0.0 || d2 < 0.0 || d3 < 0.0) && (d1 > 0.0 || d2 > 0.0 || d3 > 0.0))
            };
            for gz in cell(lz, z0, ROW) as i32..=cell(hz, z0, ROW) as i32 {
                for gx in cell(lx, x0, SPACING) as i32..=cell(hx, x0, SPACING) as i32 {
                    let (wide, deep) = (terrain.width as i32 * 4, terrain.height as i32 * 4);
                    if gx < 0 || gz < 0 || gx >= wide || gz >= deep {
                        continue;
                    }
                    // The sample at the middle of this quarter-tile square.
                    let p = [
                        x0 + (gx as f32 - 1.5) / 4.0 * SPACING,
                        z0 + (gz as f32 - 1.5) / 4.0 * ROW,
                    ];
                    if inside(p) {
                        covered[(gz * wide + gx) as usize] = true;
                    }
                }
            }
        }
        let (wide, deep) = (terrain.width * 4, terrain.height * 4);
        let holes = (0..wide * deep)
            .filter(|&n| {
                // Leave the rim of the map out: the lattice stops where the tiles stop.
                let (gx, gz) = (n % wide, n / wide);
                gx > 4 && gz > 4 && gx < wide - 5 && gz < deep - 5 && !covered[n]
            })
            .count();
        assert_eq!(holes, 0, "the ground has holes");
    }

    #[test]
    fn the_sea_is_parted_from_the_land_and_nothing_is_lost() {
        let (terrain, palette) = island();
        // That nothing is lost is checked by area, coat by coat (`chunks`).
        let (land, sea) = parts(&terrain, &palette);
        assert!(land.triangles() > 0 && sea.triangles() > 0);
        assert!(sea.ground.iter().all(|g| g[1] == WATER));
        assert!(land.ground.iter().all(|g| g[1] != WATER));
        // Where rivers run, their water goes too, up on the land as it is.
        let rivers = Terrain::watersheds(42);
        let (_, water) = parts(&rivers, &palette);
        assert!(water.positions.iter().any(|p| p[1] > 0.1));
        assert!(water.positions.iter().any(|p| p[1] == 0.0));
    }

    #[test]
    fn the_lie_of_the_land_is_the_terrains_alone() {
        let (terrain, _) = island();
        let lay = Lay::of(&terrain);
        assert_eq!(lay, Lay::of(&terrain));
        assert!(lay.fits(&terrain) && !lay.fits(&Terrain::generate(7)));
    }

    #[test]
    fn borders_between_grounds_do_not_follow_the_hexagons() {
        let (terrain, palette) = island();
        let mesh = build(&terrain, &palette);
        // Pieces of land painted as a tile other than the one they lie in: the wandering.
        let atlas = Atlas::load().unwrap();
        let climate = Climate::calm();
        let (mut strayed, mut plain) = (0, 0);
        for (k, tri) in mesh.positions.chunks(3).enumerate() {
            if tri.iter().all(|p| p[1] == 0.0) || mesh.ground[k * 3][1] != OPEN {
                continue;
            }
            let (cx, cz) = (
                (tri[0][0] + tri[1][0] + tri[2][0]) / 3.0,
                (tri[0][2] + tri[1][2] + tri[2][2]) / 3.0,
            );
            let Some(home) = tile_at(&terrain, cx, cz) else {
                continue;
            };
            let here = super::paint(&terrain, &palette, &climate, home);
            let cell = atlas.get(here.sprite).map(|cell| cell.origin);
            if cell == Some(mesh.uvs[k * 3]) {
                plain += 1;
            } else {
                strayed += 1;
            }
        }
        assert!(
            plain > strayed,
            "most ground is its own tile's: {plain} vs {strayed}"
        );
        assert!(strayed * 50 > plain, "borders wander: {strayed} of {plain}");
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
            "water_foam",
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
    fn the_ground_carries_its_detail_and_bare_rock_stays_plain() {
        let (terrain, palette) = island();
        let mesh = build(&terrain, &palette);
        assert_eq!(mesh.uvs.len(), mesh.positions.len());
        assert_eq!(mesh.ground.len(), mesh.positions.len());
        let kinds = [PLAIN, OPEN, BARE, WATER, TILLED, TRODDEN];
        let mut seen = [0usize; 6];
        for (ground, normal) in mesh.ground.iter().zip(&mesh.normals) {
            let kind = kinds
                .iter()
                .position(|k| *k == ground[1])
                .expect("a known kind");
            seen[kind] += 1;
            assert!(ground[0].is_finite() && ground[0] >= 1.0);
            if ground[1] == WATER {
                // Streams run down the slopes; only the sea lies dead level.
                assert!(normal[1] > 0.6);
            }
        }
        assert!(seen[1] > 0, "some ground can hold snow");
        assert!(seen[3] > 0, "there is water");
        assert!(seen[4] > 0, "snow lies in the furrows of the fields");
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
