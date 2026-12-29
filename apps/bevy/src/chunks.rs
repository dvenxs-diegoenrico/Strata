//! The ground in pieces. The relief is one surface (`relief`, `ground`); here it is cut into
//! squares, so the camera draws only those it sees, a change of season sends again only those it
//! repaints, and far ones are drawn with fewer triangles.
//!
//! No crack shows between neighbours, whatever detail each is drawn with: every point of the
//! lattice on the edge of a square, and on every border between two paints, is always there.
//! Between them, where the ground is one paint and near enough to a plane, small triangles are
//! joined into bigger ones. The colors are therefore the same at every distance.
use std::collections::BTreeMap;
use std::sync::Arc;

use bevy::camera::visibility::VisibilityRange;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::tasks::{block_on, poll_once, AsyncComputeTaskPool, Task};
use strata_sim::terrain::Terrain;

use crate::atlas::Atlas;
use crate::deeds::Whose;
use crate::look::ToonMaterial;
use crate::mirror;
use crate::pack::compact;
use crate::palette::Palette;
use crate::relief::{center, halves, Brush, Lay, Paint, ReliefMesh, PLAIN, SPACING, WATER};
use crate::roads::{Paths, Roads};
use crate::seasons::Climate;
use crate::sim::Sim;
use crate::{GroundArt, Paints, Relief, SeaTiles, WorldPart};

/// Cells of the lattice along the side of a square: 5.3 tiles, a power of two for the blocks.
/// Close to a town the camera sees 46 000 triangles of land; with squares twice as wide it would
/// be 127 000, and four times as wide 251 000.
pub const SIDE: usize = 64;

/// How finely the land of a square is drawn, from some distance of the camera on.
struct Detail {
    from: f32,
    /// The most cells along the side of a block joined into one.
    most: usize,
    /// How far a joined block may lie over the ground and under it, and how far its slope may
    /// turn from the true one. What stands on the ground stands on the true one, so the points
    /// that joined blocks are free to move are also sunk by `over`: thin things laid on the land
    /// are not covered by it.
    over: f32,
    under: f32,
    turn: f32,
}

/// Near, every triangle there is. Farther, the errors allowed are under half an art pixel.
const DETAILS: [Detail; 3] = [
    Detail {
        from: 0.0,
        most: 1,
        over: 0.0,
        under: 0.0,
        turn: 0.0,
    },
    Detail {
        from: 14.0,
        most: 8,
        over: 0.01,
        under: 0.012,
        turn: 0.08,
    },
    Detail {
        from: 36.0,
        most: 16,
        over: 0.02,
        under: 0.04,
        turn: 0.3,
    },
];

/// Land lower than this is never sunk: the shore stays where it is.
const DRY: f32 = 0.06;

/// Which square of the island an entity shows, and in how much detail.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub square: usize,
    pub detail: usize,
}

type Spot = (usize, usize);

/// A sheet of cells, each with the paint of its two triangles by number (0 is no triangle), and
/// which points of the lattice are drawn.
struct Sheet {
    wide: usize,
    paints: Vec<[u8; 2]>,
    drawn: Vec<bool>,
}

/// A square of cells drawn as one, or a single cell: its first cell and how many along its side.
type Block = (Spot, usize);

impl Sheet {
    fn new(wide: usize, tall: usize, paint: impl Fn(usize, usize) -> [u8; 2]) -> Self {
        let paints = (0..wide * tall)
            .map(|n| paint(n % wide, n / wide))
            .collect::<Vec<_>>();
        let mut sheet = Self {
            wide,
            paints,
            drawn: vec![false; (wide + 1) * (tall + 1)],
        };
        // A point where two paints meet is always drawn, and so are the borders between them.
        let mut found: Vec<Option<u8>> = vec![None; sheet.drawn.len()];
        for n in 0..wide * tall {
            let (i, j) = (n % wide, n / wide);
            for (corners, paint) in halves(i, j).into_iter().zip(sheet.paints[n]) {
                for (i, j) in corners {
                    let at = j * (wide + 1) + i;
                    match found[at] {
                        Some(other) if other != paint => sheet.drawn[at] = true,
                        _ => found[at] = Some(paint),
                    }
                }
            }
        }
        sheet
    }

    /// Draws every point of the edge, so that the neighbour may be drawn in any detail.
    fn edge(mut self) -> Self {
        let line = self.wide + 1;
        let last = self.drawn.len() / line - 1;
        for (n, drawn) in self.drawn.iter_mut().enumerate() {
            let (i, j) = (n % line, n / line);
            *drawn |= i == 0 || j == 0 || i + 1 == line || j == last;
        }
        self
    }

    fn mark(&mut self, (i, j): Spot, side: usize) {
        let line = self.wide + 1;
        for (i, j) in [(i, j), (i + side, j), (i, j + side), (i + side, j + side)] {
            self.drawn[j * line + i] = true;
        }
    }

    /// Cuts a square into the biggest blocks of one paint that `fits` accepts.
    fn cut(
        &mut self,
        (i, j): Spot,
        side: usize,
        most: usize,
        fits: &impl Fn(Spot, usize) -> bool,
        out: &mut Vec<Block>,
    ) {
        let first = self.paints[j * self.wide + i];
        if side > 1 {
            let whole = first[0] == first[1]
                && (j..j + side).all(|j| {
                    self.paints[j * self.wide + i..][..side]
                        .iter()
                        .all(|&paint| paint == first)
                });
            if whole && first[0] == 0 {
                return;
            }
            if !(whole && side <= most && fits((i, j), side)) {
                let half = side / 2;
                for (di, dj) in [(0, 0), (half, 0), (0, half), (half, half)] {
                    self.cut((i + di, j + dj), half, most, fits, out);
                }
                return;
            }
        } else if first == [0; 2] {
            return;
        }
        self.mark((i, j), side);
        out.push(((i, j), side));
    }

    /// The triangles of a block, each with its paint. A joined block is a fan from its middle to
    /// every drawn point round it.
    fn triangles(&self, (at, side): Block, mut each: impl FnMut([Spot; 3], u8)) {
        let (i, j) = at;
        let paints = self.paints[j * self.wide + i];
        if side == 1 {
            for (corners, paint) in halves(i, j).into_iter().zip(paints) {
                if paint != 0 {
                    each(corners, paint);
                }
            }
            return;
        }
        let middle = (i + side / 2, j + side / 2);
        let round = (0..side)
            .map(|n| (i + n, j))
            .chain((0..side).map(|n| (i + side, j + n)))
            .chain((0..side).map(|n| (i + side - n, j + side)))
            .chain((0..side).map(|n| (i, j + side - n)))
            .filter(|&(i, j)| self.drawn[j * (self.wide + 1) + i]);
        let mut last = at;
        for next in round.skip(1).chain([at]) {
            each([middle, next, last], paints[0]);
            last = next;
        }
    }
}

/// Numbers for the paints of a sheet, from 1.
#[derive(Default)]
struct Numbers(Vec<Paint>);

impl Numbers {
    fn of(&mut self, paint: Option<Paint>) -> u8 {
        let Some(paint) = paint else {
            return 0;
        };
        let known = self.0.iter().position(|other| *other == paint);
        known.unwrap_or_else(|| {
            self.0.push(paint);
            self.0.len() - 1
        }) as u8
            + 1
    }
}

/// Lays triangles down as a mesh that has each vertex once.
struct Layer<'a> {
    atlas: &'a Atlas,
    line: usize,
    /// The vertex of each point, for each paint.
    known: Vec<Vec<u32>>,
    mesh: ReliefMesh,
}

impl<'a> Layer<'a> {
    fn new(atlas: &'a Atlas, line: usize) -> Self {
        Self {
            atlas,
            line,
            known: Vec::new(),
            mesh: ReliefMesh::default(),
        }
    }

    fn lay(
        &mut self,
        corners: [Spot; 3],
        number: u8,
        paint: &Paint,
        place: impl Fn(Spot) -> ([f32; 3], [f32; 3]),
    ) {
        let number = usize::from(number);
        if self.known.len() <= number {
            self.known.resize(number + 1, Vec::new());
        }
        for (i, j) in corners {
            let known = &mut self.known[number];
            known.resize(self.line * self.line, u32::MAX);
            let index = &mut known[j * self.line + i];
            if *index == u32::MAX {
                *index = self.mesh.positions.len() as u32;
                let (point, normal) = place((i, j));
                let cell = self.atlas.get(paint.sprite);
                self.mesh.positions.push(point);
                self.mesh.normals.push(normal);
                self.mesh.colors.push(paint.top.linear());
                self.mesh
                    .uvs
                    .push(cell.map_or([0.0; 2], |cell| cell.origin));
                self.mesh.ground.push(
                    cell.map_or([1.0, PLAIN], |cell| [1.0 / cell.luma.max(0.01), paint.kind]),
                );
            }
            self.mesh.indices.push(*index);
        }
    }
}

/// How many squares there are across and down.
fn squares(lay: &Lay) -> (usize, usize) {
    (
        (lay.across - 1).div_ceil(SIDE),
        (lay.rows - 1).div_ceil(SIDE),
    )
}

fn corner(lay: &Lay, square: usize) -> Spot {
    let (across, _) = squares(lay);
    (square % across * SIDE, square / across * SIDE)
}

/// Whether a block of cells is near enough to the four triangles it would be drawn with.
fn even(lay: &Lay, (i, j): Spot, side: usize, detail: &Detail) -> bool {
    let half = (side / 2) as f32;
    let of = |i: usize, j: usize| {
        let [x, _, z] = lay.normal(i, j);
        [lay.high(i, j), x, z]
    };
    let middle = of(i + side / 2, j + side / 2);
    let corners = [(0, 0), (side, 0), (side, side), (0, side)].map(|(di, dj)| of(i + di, j + dj));
    (0..=side).all(|dj| {
        // Every other row is shifted half a cell; so is the middle of the smallest block.
        let shift = |j: usize| if j.is_multiple_of(2) { 0.0 } else { 0.5 };
        (0..=side).all(|di| {
            let u = (di as f32 + shift(dj) - half - shift(side / 2)) / half;
            let v = dj as f32 / half - 1.0;
            // Which of the four, how far out from the middle, and where along its side.
            let (out, along, a, b) = if v.abs() >= u.abs() {
                let (a, b) = if v < 0.0 { (0, 1) } else { (3, 2) };
                (v.abs(), u, a, b)
            } else {
                let (a, b) = if u < 0.0 { (0, 3) } else { (1, 2) };
                (u.abs(), v, a, b)
            };
            let t = if out > 0.0 {
                (along / out + 1.0) / 2.0
            } else {
                0.5
            };
            let there = of(i + di, j + dj);
            let off = [0, 1, 2].map(|k| {
                let side = corners[a][k] * (1.0 - t) + corners[b][k] * t;
                middle[k] * (1.0 - out) + side * out - there[k]
            });
            off[0] <= detail.over
                && off[0] >= -detail.under
                && off[1].abs() <= detail.turn
                && off[2].abs() <= detail.turn
        })
    })
}

/// The land of one square in one detail, and the streams that run over it (the same in all, so
/// only the finest is used).
fn land_and_streams(
    lay: &Lay,
    brush: &Brush,
    atlas: &Atlas,
    square: usize,
    wanted: &[usize],
) -> Vec<(ReliefMesh, ReliefMesh)> {
    let (ci, cj) = corner(lay, square);
    let mut numbers = Numbers::default();
    let mut cells = Vec::with_capacity(SIDE * SIDE);
    for n in 0..SIDE * SIDE {
        let coats = brush.cell(ci + n % SIDE, cj + n / SIDE);
        cells.push(coats.map(|(land, _)| numbers.of(land)));
    }
    let draw = |&detail: &usize| {
        let detail = &DETAILS[detail];
        let mut sheet = Sheet::new(SIDE, SIDE, |i, j| cells[j * SIDE + i]).edge();
        // Points of an edge or a border are shared with what is drawn in other detail.
        let shared = sheet.drawn.clone();
        let place = |(i, j): Spot| {
            let mut point = lay.point(ci + i, cj + j);
            if point[1] > DRY && !shared[j * (SIDE + 1) + i] {
                point[1] -= detail.over;
            }
            (point, lay.normal(ci + i, cj + j))
        };
        let mut blocks = Vec::new();
        let fits = |(i, j): Spot, side| even(lay, (ci + i, cj + j), side, detail);
        sheet.cut((0, 0), SIDE, detail.most, &fits, &mut blocks);
        let mut land = Layer::new(atlas, SIDE + 1);
        let mut streams = Layer::new(atlas, SIDE + 1);
        for block in blocks {
            sheet.triangles(block, |corners, number| {
                let paint = &numbers.0[usize::from(number) - 1];
                let into = if paint.kind == WATER {
                    &mut streams
                } else {
                    &mut land
                };
                into.lay(corners, number, paint, place);
            });
        }
        (land.mesh, streams.mesh)
    };
    wanted.iter().map(draw).collect()
}

fn append(into: &mut ReliefMesh, other: ReliefMesh) {
    let first = into.positions.len() as u32;
    into.positions.extend(other.positions);
    into.normals.extend(other.normals);
    into.colors.extend(other.colors);
    into.uvs.extend(other.uvs);
    into.ground.extend(other.ground);
    into.indices.extend(other.indices.iter().map(|i| i + first));
}

/// The level sea of every square: flat, so it is joined as far as its paint goes.
fn seas(lay: &Lay, brush: &Brush, atlas: &Atlas) -> Vec<ReliefMesh> {
    let (across, down) = squares(lay);
    let mut numbers = Numbers::default();
    let mut cells = Vec::with_capacity(across * down * SIDE * SIDE);
    for n in 0..across * down * SIDE * SIDE {
        let coats = brush.cell(n % (across * SIDE), n / (across * SIDE));
        cells.push(coats.map(|(_, sea)| numbers.of(sea)));
    }
    let wide = across * SIDE;
    // One sheet for the whole sea: a square sees which points of its edge its neighbours draw.
    let mut sheet = Sheet::new(wide, down * SIDE, |i, j| cells[j * wide + i]);
    let blocks: Vec<Vec<Block>> = (0..across * down)
        .map(|square| {
            let mut blocks = Vec::new();
            sheet.cut(corner(lay, square), SIDE, SIDE, &|_, _| true, &mut blocks);
            blocks
        })
        .collect();
    blocks
        .into_iter()
        .enumerate()
        .map(|(square, blocks)| {
            let (ci, cj) = corner(lay, square);
            let mut layer = Layer::new(atlas, SIDE + 1);
            for block in blocks {
                sheet.triangles(block, |corners, number| {
                    let paint = &numbers.0[usize::from(number) - 1];
                    let corners = corners.map(|(i, j)| (i - ci, j - cj));
                    layer.lay(corners, number, paint, |(i, j)| {
                        let [x, _, z] = lay.point(ci + i, cj + j);
                        ([x, 0.0, z], [0.0, 1.0, 0.0])
                    });
                });
            }
            layer.mesh
        })
        .collect()
}

/// The whole ground of an island: of each square, its land in every detail and its water.
pub struct Ground {
    pub land: Vec<[ReliefMesh; DETAILS.len()]>,
    pub water: Vec<ReliefMesh>,
}

pub fn ground(
    lay: &Lay,
    terrain: &Terrain,
    palette: &Palette,
    atlas: &Atlas,
    climate: &Climate,
) -> Ground {
    let roads = Roads::of(terrain, climate);
    let brush = Brush::new(lay, terrain, palette, climate, &roads);
    let mut water = seas(lay, &brush, atlas);
    let land = water
        .iter_mut()
        .enumerate()
        .map(|(square, water)| {
            let mut made = land_and_streams(lay, &brush, atlas, square, &ALL).into_iter();
            std::array::from_fn(|detail| {
                let (land, streams) = made.next().unwrap_or_default();
                if detail == 0 {
                    append(water, streams);
                }
                land
            })
        })
        .collect();
    Ground { land, water }
}

const ALL: [usize; DETAILS.len()] = [0, 1, 2];

/// The island as it is on the screen: its lie, what each tile is painted with, and the new paint
/// that is being made for it behind the scenes.
#[derive(Resource)]
pub struct Island {
    lay: Arc<Lay>,
    tiles: Vec<Seen>,
    /// The climate to paint next, once what is being made is on the screen.
    wanted: Option<Climate>,
    job: Option<Job>,
    /// Whose each tile is, while the land is colored by owner.
    owners: Arc<[Option<Whose>]>,
}

impl Island {
    pub fn owners(&self) -> &[Option<Whose>] {
        &self.owners
    }

    /// Asks for the land colored by owner, or with nobody's color if there are none.
    pub fn color(&mut self, owners: Arc<[Option<Whose>]>, climate: Climate) {
        self.owners = owners;
        self.ask(climate);
    }

    /// Asks for the land as this climate has it. What is being made is finished first: at full
    /// speed something changes every moment, and starting over each time would never end.
    pub fn ask(&mut self, climate: Climate) {
        self.wanted = Some(climate);
    }

    /// Whether the land on the screen is the last that was asked for.
    pub fn is_done(&self) -> bool {
        self.wanted.is_none() && self.job.is_none()
    }
}

/// What a tile is painted with and a number that stands for the roads by it.
type Seen = (Paint, u64);

/// Everything the land is made from, as it was when it was asked for.
struct Subject {
    lay: Arc<Lay>,
    terrain: Terrain,
    palette: Palette,
    atlas: Arc<Atlas>,
    climate: Climate,
    roads: Arc<Roads>,
    owners: Arc<[Option<Whose>]>,
}

type Made = Vec<(Piece, Mesh)>;

impl Subject {
    fn brush(&self) -> Brush<'_> {
        Brush::new(
            &self.lay,
            &self.terrain,
            &self.palette,
            &self.climate,
            &self.roads,
        )
        .owned(&self.owners)
    }

    /// What each tile is painted with, and the squares where that is not what it was.
    fn changes(&self, before: &[Seen]) -> (Vec<Seen>, Vec<usize>) {
        let brush = self.brush();
        let now = tiles(&brush, &self.terrain);
        let stale = stale(&self.lay, &self.terrain, before, &now);
        let squares = (0..stale.len()).filter(|&square| stale[square]).collect();
        (now, squares)
    }

    /// The land of these squares in every detail.
    fn make(&self, squares: &[usize]) -> Made {
        let brush = self.brush();
        let mut out = Vec::new();
        for &square in squares {
            let made = land_and_streams(&self.lay, &brush, &self.atlas, square, &ALL);
            for (detail, (land, _)) in made.into_iter().enumerate() {
                if !land.positions.is_empty() {
                    out.push((Piece { square, detail }, compact(land)));
                }
            }
        }
        out
    }
}

/// A new coat of paint on its way.
struct Job {
    subject: Arc<Subject>,
    tiles: Vec<Seen>,
    /// The squares nobody has begun.
    left: Vec<usize>,
    at_work: Vec<Task<Made>>,
    made: Made,
}

/// How many squares a task makes, and how many tasks go at once. The browser has no threads to
/// spare: there it is a square at a time with a frame between.
const BATCH: (usize, usize) = if cfg!(target_arch = "wasm32") {
    (1, 1)
} else {
    (8, usize::MAX)
};

/// The ground on the screen: every square of land once for each detail, seen from as far as
/// that detail is for, and every square of water once.
#[allow(clippy::too_many_arguments)]
pub fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    terrain: &Terrain,
    palette: &Palette,
    atlas: &Atlas,
    climate: &Climate,
    land: Handle<ToonMaterial>,
    sea: Handle<ToonMaterial>,
) {
    let lay = Lay::of(terrain);
    let made = ground(&lay, terrain, palette, atlas, climate);
    for (square, details) in made.land.into_iter().enumerate() {
        for (detail, mesh) in details.into_iter().enumerate() {
            if mesh.positions.is_empty() {
                continue;
            }
            let until = DETAILS.get(detail + 1).map_or(f32::MAX, |next| next.from);
            commands.spawn((
                WorldPart,
                Relief,
                Piece { square, detail },
                VisibilityRange {
                    use_aabb: true,
                    ..VisibilityRange::abrupt(DETAILS[detail].from, until)
                },
                Mesh3d(meshes.add(compact(mesh))),
                MeshMaterial3d(land.clone()),
                Transform::default(),
            ));
        }
    }
    for (square, mesh) in made.water.into_iter().enumerate() {
        if !mesh.positions.is_empty() {
            commands.spawn((
                WorldPart,
                SeaTiles,
                mirror::Sea,
                // Flat, and under everything: it has no shadow to throw.
                NotShadowCaster,
                Piece { square, detail: 0 },
                Mesh3d(meshes.add(compact(mesh))),
                MeshMaterial3d(sea.clone()),
                Transform::default(),
            ));
        }
    }
    let roads = Roads::of(terrain, climate);
    let tiles = tiles(
        &Brush::new(&lay, terrain, palette, climate, &roads),
        terrain,
    );
    commands.insert_resource(Island {
        lay: Arc::new(lay),
        tiles,
        wanted: None,
        job: None,
        owners: Arc::from([]),
    });
}

fn tiles(brush: &Brush, terrain: &Terrain) -> Vec<Seen> {
    (0..terrain.tiles.len())
        .map(|index| brush.tile(index))
        .collect()
}

/// Repaints the land for a new climate behind the scenes: only the squares with a tile that
/// changed are made and sent again, and what was there stays until all of them are ready. The
/// water does not change.
pub fn repaint(
    sim: Res<Sim>,
    paints: Res<Paints>,
    art: Res<GroundArt>,
    mut island: ResMut<Island>,
    mut paths: ResMut<Paths>,
    mut meshes: ResMut<Assets<Mesh>>,
    pieces: Query<(&Piece, &Mesh3d), With<Relief>>,
) {
    if island.is_done() {
        return;
    }
    let island = &mut *island;
    if island.job.is_none() {
        let campaign = sim.world().campaign();
        let (Some(climate), Some(campaign)) = (island.wanted.take(), campaign) else {
            return;
        };
        // A new island is spawned, not repainted.
        debug_assert!(island.lay.fits(campaign.terrain()));
        let subject = Subject {
            lay: island.lay.clone(),
            terrain: campaign.terrain().clone(),
            roads: paths.of(sim.generation(), campaign.terrain(), &climate),
            palette: paints.0.clone(),
            atlas: art.atlas.clone(),
            climate,
            owners: island.owners.clone(),
        };
        let (tiles, left) = subject.changes(&island.tiles);
        island.job = Some(Job {
            subject: Arc::new(subject),
            tiles,
            left,
            at_work: Vec::new(),
            made: Vec::new(),
        });
    }
    let Some(job) = &mut island.job else {
        return;
    };
    let made = &mut job.made;
    job.at_work
        .retain_mut(|task| match block_on(poll_once(task)) {
            Some(squares) => {
                made.extend(squares);
                false
            }
            None => true,
        });
    while !job.left.is_empty() && job.at_work.len() < BATCH.1 {
        let squares = job.left.split_off(job.left.len().saturating_sub(BATCH.0));
        let subject = job.subject.clone();
        let task = AsyncComputeTaskPool::get().spawn(async move { subject.make(&squares) });
        job.at_work.push(task);
    }
    if job.at_work.is_empty() {
        put(&mut meshes, std::mem::take(&mut job.made), pieces.iter());
        island.tiles = std::mem::take(&mut job.tiles);
        island.job = None;
    }
}

/// Puts new land on the screen in place of the old.
fn put<'a>(
    meshes: &mut Assets<Mesh>,
    made: Made,
    pieces: impl Iterator<Item = (&'a Piece, &'a Mesh3d)>,
) {
    let mut made: BTreeMap<(usize, usize), Mesh> = made
        .into_iter()
        .map(|(piece, mesh)| ((piece.square, piece.detail), mesh))
        .collect();
    for (piece, handle) in pieces {
        if let Some(new) = made.remove(&(piece.square, piece.detail)) {
            if let Some(mut mesh) = meshes.get_mut(&handle.0) {
                *mesh = new;
            }
        }
    }
}

/// How far from its middle a tile's paint reaches, its borders' wandering included.
const REACH: f32 = 0.85 * SPACING;

/// The squares that have a tile painted otherwise than before.
fn stale(lay: &Lay, terrain: &Terrain, before: &[Seen], now: &[Seen]) -> Vec<bool> {
    let (across, down) = squares(lay);
    let mut stale = vec![false; across * down];
    for index in (0..now.len()).filter(|&index| before.get(index) != Some(&now[index])) {
        let [x, z] = center(terrain, index % terrain.width, index / terrain.width);
        let (i0, j0) = lay.nearest(x - REACH, z - REACH);
        let (i1, j1) = lay.nearest(x + REACH, z + REACH);
        for j in j0 / SIDE..=(j1 / SIDE).min(down - 1) {
            for i in i0 / SIDE..=(i1 / SIDE).min(across - 1) {
                stale[j * across + i] = true;
            }
        }
    }
    stale
}

/// The finest ground of a whole island, its land and its water, with three vertices of its own
/// for each triangle: what the tests of the relief look at.
#[cfg(test)]
pub fn finest(
    terrain: &Terrain,
    palette: &Palette,
    atlas: &Atlas,
    climate: &Climate,
) -> (ReliefMesh, ReliefMesh) {
    let made = ground(&Lay::of(terrain), terrain, palette, atlas, climate);
    let unrolled = |parts: &mut dyn Iterator<Item = &ReliefMesh>| {
        let mut out = ReliefMesh::default();
        for part in parts {
            for &i in &part.indices {
                let i = i as usize;
                out.indices.push(out.positions.len() as u32);
                out.positions.push(part.positions[i]);
                out.normals.push(part.normals[i]);
                out.colors.push(part.colors[i]);
                out.uvs.push(part.uvs[i]);
                out.ground.push(part.ground[i]);
            }
        }
        out
    };
    (
        unrolled(&mut made.land.iter().map(|details| &details[0])),
        unrolled(&mut made.water.iter()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack::weld;
    use crate::seasons::Season;

    struct Made {
        terrain: Terrain,
        lay: Lay,
        palette: Palette,
        atlas: Atlas,
        ground: Ground,
    }

    fn made(terrain: Terrain) -> Made {
        let (palette, atlas) = (Palette::load().unwrap(), Atlas::load().unwrap());
        let started = std::time::Instant::now();
        let lay = Lay::of(&terrain);
        let laid = started.elapsed();
        let ground = ground(&lay, &terrain, &palette, &atlas, &Climate::calm());
        println!("lie in {laid:?}, everything in {:?}", started.elapsed());
        Made {
            terrain,
            lay,
            palette,
            atlas,
            ground,
        }
    }

    fn islands() -> [Made; 2] {
        // One with an indented coast and one with rivers.
        [Terrain::generate(42), Terrain::watersheds(42)].map(made)
    }

    fn corners(mesh: &ReliefMesh) -> impl Iterator<Item = [[f32; 3]; 3]> + '_ {
        mesh.indices
            .chunks(3)
            .map(|tri| [0, 1, 2].map(|k| mesh.positions[tri[k] as usize]))
    }

    /// The area a triangle takes on the map.
    fn plan([a, b, c]: [[f32; 3]; 3]) -> f64 {
        let v = |p: [f32; 3]| (f64::from(p[0] - a[0]), f64::from(p[2] - a[2]));
        let ((bx, bz), (cx, cz)) = (v(b), v(c));
        (bx * cz - bz * cx).abs() / 2.0
    }

    type Areas = BTreeMap<[u32; 4], f64>;

    fn add(areas: &mut Areas, color: [f32; 4], kind: f32, area: f64) {
        let [r, g, b, _] = color;
        *areas.entry([r, g, b, kind].map(f32::to_bits)).or_default() += area;
    }

    #[test]
    fn every_detail_paints_the_same_ground_the_same_colors() {
        for island in islands() {
            let climate = Climate::calm();
            let roads = Roads::of(&island.terrain, &climate);
            let brush = Brush::new(
                &island.lay,
                &island.terrain,
                &island.palette,
                &climate,
                &roads,
            );
            let (mut land, mut water) = (Areas::new(), Areas::new());
            for n in 0..island.lay.across * island.lay.rows {
                let (i, j) = (n % island.lay.across, n / island.lay.across);
                for (corners, coats) in halves(i, j).into_iter().zip(brush.cell(i, j)) {
                    for paint in [coats.0, coats.1].into_iter().flatten() {
                        let area = plan(corners.map(|(i, j)| island.lay.point(i, j)));
                        let into = if paint.kind == WATER {
                            &mut water
                        } else {
                            &mut land
                        };
                        add(into, paint.top.linear(), paint.kind, area);
                    }
                }
            }
            let measured = |parts: &mut dyn Iterator<Item = &ReliefMesh>| {
                let mut areas = Areas::new();
                for part in parts {
                    for (tri, corners) in part.indices.chunks(3).zip(corners(part)) {
                        let first = tri[0] as usize;
                        let (color, kind) = (part.colors[first], part.ground[first][1]);
                        // A triangle is one color all over.
                        assert!(tri.iter().all(|&i| part.colors[i as usize] == color));
                        add(&mut areas, color, kind, plan(corners));
                    }
                }
                areas
            };
            let same = |a: &Areas, b: &Areas| {
                assert!(a.keys().eq(b.keys()));
                for (key, area) in a {
                    assert!((area - b[key]).abs() < 1e-3 * area.max(1.0), "{area} {b:?}");
                }
            };
            for detail in ALL {
                same(
                    &land,
                    &measured(&mut island.ground.land.iter().map(|details| &details[detail])),
                );
            }
            same(&water, &measured(&mut island.ground.water.iter()));
        }
    }

    #[test]
    fn squares_of_any_detail_meet_without_a_crack() {
        for island in islands() {
            let step = crate::ground::STEP * 1.01;
            let far = island.lay.point(0, 0);
            // Neighbours in every mixture of details, and the streams that run between them.
            for turn in ALL {
                let land = island
                    .ground
                    .land
                    .iter()
                    .enumerate()
                    .map(|(square, details)| &details[(square * 2 + square / 7 + turn) % 3]);
                let mut surface = ReliefMesh::default();
                let mut sea = ReliefMesh::default();
                for part in land {
                    append(&mut surface, part.clone());
                }
                for part in &island.ground.water {
                    let mut part = part.clone();
                    let level = part.clone();
                    let is_sea = |tri: &[u32]| {
                        tri.iter().all(|&i| {
                            level.positions[i as usize][1] == 0.0
                                && level.normals[i as usize] == [0.0, 1.0, 0.0]
                        })
                    };
                    part.indices = level
                        .indices
                        .chunks(3)
                        .filter(|tri| !is_sea(tri))
                        .flatten()
                        .copied()
                        .collect();
                    append(&mut surface, part.clone());
                    part.indices = level
                        .indices
                        .chunks(3)
                        .filter(|tri| is_sea(tri))
                        .flatten()
                        .copied()
                        .collect();
                    append(&mut sea, part);
                }
                for sheet in [&surface, &sea] {
                    let mut sides: BTreeMap<[[u32; 3]; 2], usize> = BTreeMap::new();
                    for tri in corners(sheet) {
                        for k in 0..3 {
                            let mut side = [tri[k], tri[(k + 1) % 3]].map(|p| p.map(f32::to_bits));
                            side.sort_unstable();
                            *sides.entry(side).or_default() += 1;
                        }
                    }
                    assert!(sides.values().all(|&count| count <= 2));
                    // A side that only one triangle has is the rim of the sheet, which is drawn
                    // step by step (but for the rim of the map itself). A long one has points of
                    // its neighbour in its middle.
                    for ([a, b], _) in sides.iter().filter(|(_, &count)| count == 1) {
                        let [a, b] = [a, b].map(|p| p.map(f32::from_bits));
                        let long = (a[0] - b[0]).hypot(a[2] - b[2]);
                        let rim = [0, 2].iter().any(|&axis| {
                            a[axis] == b[axis] && a[axis].abs() >= far[axis].abs() - 0.2
                        });
                        assert!(long < step || rim, "a crack from {a:?} to {b:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn far_ground_has_fewer_triangles_and_does_not_rise_over_the_true_one() {
        let [island, _] = islands();
        let count = |detail: usize| -> [usize; 2] {
            let all = island.ground.land.iter().map(|details| &details[detail]);
            all.fold([0; 2], |[v, t], mesh| {
                [v + mesh.positions.len(), t + mesh.triangles()]
            })
        };
        let counts = ALL.map(count);
        let water: usize = island.ground.water.iter().map(|m| m.positions.len()).sum();
        println!("land {counts:?} vertices and triangles, water {water} vertices");
        assert!(counts[1][1] * 3 < counts[0][1] * 2 && counts[2][1] < counts[1][1]);
        for (detail, limits) in DETAILS.iter().enumerate() {
            let (mut over, mut under) = (0.0_f32, 0.0_f32);
            for mesh in island.ground.land.iter().map(|details| &details[detail]) {
                for tri in corners(mesh) {
                    // The middles of its sides and its own, against the lie of the land there.
                    for weights in [[1, 1, 0], [0, 1, 1], [1, 0, 1], [1, 1, 1]] {
                        let sum = weights.iter().sum::<i32>() as f32;
                        let at = [0, 1, 2].map(|axis| {
                            let part = |k: usize| tri[k][axis] * weights[k] as f32 / sum;
                            part(0) + part(1) + part(2)
                        });
                        let off = at[1] - crate::ground::surface(&island.terrain, at[0], at[2]);
                        over = over.max(off);
                        under = under.max(-off);
                    }
                }
            }
            println!("detail {detail}: {over} over the ground, {under} under it");
            // The small triangles themselves cut across bumps this much.
            let own = 0.012;
            assert!(over < limits.over + own && under < limits.over + limits.under + own);
        }
    }

    #[test]
    fn a_new_season_sends_again_only_the_squares_it_repaints() {
        let island = made(Terrain::generate(42));
        let mut meshes = Assets::<Mesh>::default();
        let mut harvest = Climate::calm();
        harvest.season = Season::Harvest;
        let mut shown = Vec::new();
        for (square, details) in island.ground.land.iter().enumerate() {
            for (detail, mesh) in details.iter().enumerate() {
                if !mesh.positions.is_empty() {
                    let handle = Mesh3d(meshes.add(compact(mesh.clone())));
                    shown.push((Piece { square, detail }, handle));
                }
            }
        }
        let count = meshes.len();
        let calm = Climate::calm();
        let roads = Arc::new(Roads::of(&island.terrain, &calm));
        let brush = Brush::new(&island.lay, &island.terrain, &island.palette, &calm, &roads);
        let before = tiles(&brush, &island.terrain);
        let subject = Subject {
            lay: Arc::new(island.lay),
            terrain: island.terrain,
            palette: island.palette,
            atlas: Arc::new(island.atlas),
            climate: harvest,
            roads,
            owners: Arc::from([]),
        };
        let started = std::time::Instant::now();
        let (_, squares) = subject.changes(&before);
        let made = subject.make(&squares);
        println!(
            "{} squares repainted in {:?}",
            squares.len(),
            started.elapsed()
        );
        let pieces = shown.iter().map(|(piece, mesh)| (piece, mesh));
        put(&mut meshes, made, pieces);
        assert_eq!(meshes.len(), count, "meshes are replaced, not piled up");
        let fresh = ground(
            &subject.lay,
            &subject.terrain,
            &subject.palette,
            &subject.atlas,
            &harvest,
        );
        let mut changed = 0;
        for (piece, handle) in &shown {
            let after = &fresh.land[piece.square][piece.detail];
            let on_screen = meshes.get(&handle.0).unwrap();
            assert_eq!(*on_screen, compact(after.clone()), "{piece:?}");
            changed += usize::from(*after != island.ground.land[piece.square][piece.detail]);
        }
        assert!(changed > 0 && changed < shown.len(), "{changed}");
        // The water is the same whatever the season.
        assert!(fresh.water == island.ground.water);
    }

    #[test]
    fn a_square_has_no_vertex_twice_and_small_indices() {
        let [island, _] = islands();
        let water = island.ground.water.iter();
        for mesh in island.ground.land.iter().flatten().chain(water) {
            // Where a stream and the sea share a square the two sheets may share a point.
            let extra = mesh.positions.len() - weld(mesh).positions.len();
            assert!(extra * 50 <= mesh.positions.len(), "{extra}");
            assert!(mesh.positions.len() <= usize::from(u16::MAX));
        }
    }
}
