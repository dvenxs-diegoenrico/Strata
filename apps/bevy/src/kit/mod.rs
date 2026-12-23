//! The model kit: small 3D models of what lives on the island (people, nature, buildings, tools
//! and objects), built in code from flat faces painted with the official palette, like the houses
//! and trees of `scenery`. The toon material gives them their light bands and their ink.
//!
//! Every model is a pure function that draws itself at the origin, standing on the ground (y = 0)
//! and facing +z, at the scale of the game: one unit is one hex across, a person is 0.075 tall and
//! a house is about 0.24 wide. `sheet` lays a whole group out on a plate for the catalog renders
//! (`--captura x.png --catalogo <grupo>`), each model enlarged to the same size so tools and
//! houses can be compared side by side.
pub mod buildings;
pub mod figures;
pub mod nature;
pub mod props;
pub mod tools;

use crate::palette::Palette;
use crate::relief::ReliefMesh;
pub(crate) use crate::scenery::{Builder, Point};

/// One model of the kit.
pub struct Model {
    /// Stable id, in the naming of the art pipeline where one exists (`building_mill`).
    pub id: &'static str,
    /// What it is, in Spanish, for the catalog legend.
    pub nombre: &'static str,
    pub(crate) build: fn(&mut Builder),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Figures,
    Nature,
    Buildings,
    Tools,
    Props,
}

impl Group {
    pub const ALL: [Group; 5] = [
        Group::Figures,
        Group::Nature,
        Group::Buildings,
        Group::Tools,
        Group::Props,
    ];

    /// The name used on the command line and in file names.
    pub fn key(self) -> &'static str {
        match self {
            Group::Figures => "personajes",
            Group::Nature => "naturaleza",
            Group::Buildings => "edificios",
            Group::Tools => "herramientas",
            Group::Props => "objetos",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|group| group.key() == key)
    }

    pub fn models(self) -> &'static [Model] {
        match self {
            Group::Figures => figures::MODELS,
            Group::Nature => nature::MODELS,
            Group::Buildings => buildings::MODELS,
            Group::Tools => tools::MODELS,
            Group::Props => props::MODELS,
        }
    }
}

/// A model's mesh at the origin, and the color names it asked for that the palette lacks.
pub fn build(model: &Model, palette: &Palette) -> (ReliefMesh, Vec<String>) {
    let mut b = Builder::new(palette);
    (model.build)(&mut b);
    let missing = b.missing.take();
    (b.mesh, missing)
}

/// Lowest and highest corner of a mesh.
pub fn bounds(mesh: &ReliefMesh) -> (Point, Point) {
    let mut low = [f32::MAX; 3];
    let mut high = [f32::MIN; 3];
    for p in &mesh.positions {
        for axis in 0..3 {
            low[axis] = low[axis].min(p[axis]);
            high[axis] = high[axis].max(p[axis]);
        }
    }
    (low, high)
}

/// Where a tool or a part is drawn: an origin, a size and a lean. Tools are written once,
/// upright with the handle along +y, and a frame puts them on the ground for the catalog or in a
/// figure's hand, leaning forward.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Frame {
    pub origin: Point,
    pub scale: f32,
    /// Lean toward +z, radians (0 upright).
    pub lean: f32,
    /// Turn around the vertical axis, radians.
    pub yaw: f32,
}

impl Frame {
    pub fn ground(scale: f32) -> Self {
        Self {
            origin: [0.0; 3],
            scale,
            lean: 0.0,
            yaw: 0.0,
        }
    }

    pub fn at(origin: Point, scale: f32, lean: f32, yaw: f32) -> Self {
        Self {
            origin,
            scale,
            lean,
            yaw,
        }
    }

    /// A point of the part, in its own units, as a point of the world.
    pub fn p(&self, x: f32, y: f32, z: f32) -> Point {
        let (ls, lc) = self.lean.sin_cos();
        let (y, z) = (y * lc - z * ls, y * ls + z * lc);
        let (ys, yc) = self.yaw.sin_cos();
        let (x, z) = (x * yc - z * ys, x * ys + z * yc);
        [
            self.origin[0] + x * self.scale,
            self.origin[1] + y * self.scale,
            self.origin[2] + z * self.scale,
        ]
    }
}

/// A flat convex outline in the frame's x-y plane, given thickness from `z0` to `z1`: blades,
/// axe heads, signs.
pub(crate) fn extrude(
    b: &mut Builder,
    frame: &Frame,
    outline: &[(f32, f32)],
    z0: f32,
    z1: f32,
    color: [f32; 4],
) {
    let n = outline.len() as f32;
    let (cx, cy) = outline
        .iter()
        .fold((0.0, 0.0), |(sx, sy), &(x, y)| (sx + x / n, sy + y / n));
    let inside = frame.p(cx, cy, (z0 + z1) / 2.0);
    for z in [z0, z1] {
        let cap: Vec<Point> = outline.iter().map(|&(x, y)| frame.p(x, y, z)).collect();
        b.face(&cap, color, inside);
    }
    for k in 0..outline.len() {
        let (ax, ay) = outline[k];
        let (bx, by) = outline[(k + 1) % outline.len()];
        b.face(
            &[
                frame.p(ax, ay, z0),
                frame.p(bx, by, z0),
                frame.p(bx, by, z1),
                frame.p(ax, ay, z1),
            ],
            color,
            inside,
        );
    }
}

/// Size every model is enlarged to on a catalog sheet (its longest side), and the grid cell.
pub const SHOWN: f32 = 0.5;
pub const CELL: f32 = 0.8;
/// Rows stand farther apart than columns, so a model's name fits between it and the row in front.
pub const ROW: f32 = 1.1;
/// Height of the plate the models stand on.
pub const PLATE: f32 = 0.04;

/// A group laid out for a catalog render.
pub struct Sheet {
    pub mesh: ReliefMesh,
    /// Width (x) and depth (z) of the plate, centred on the origin.
    pub size: [f32; 2],
    pub columns: usize,
    /// The models in reading order: rows from the back, left to right.
    pub order: Vec<&'static Model>,
    /// Centre of each model's cell on the plate (x, z), in the same order.
    pub cells: Vec<[f32; 2]>,
}

/// Columns of the grid for `count` models: wider than deep, like the window.
pub fn columns(count: usize) -> usize {
    ((count as f32 * 1.6).sqrt().ceil() as usize).clamp(1, count.max(1))
}

pub fn sheet(group: Group, palette: &Palette) -> Sheet {
    let models = group.models();
    let columns = columns(models.len());
    let rows = models.len().div_ceil(columns).max(1);
    let size = [columns as f32 * CELL, rows as f32 * ROW];
    let mut b = Builder::new(palette);
    let (walls, lid) = (b.color("dust"), b.color("aged_paper"));
    b.block(
        [0.0, 0.0, 0.0],
        0.0,
        [size[0], PLATE, size[1]],
        walls,
        Some(lid),
    );
    let mut mesh = b.mesh;
    let cells: Vec<[f32; 2]> = (0..models.len())
        .map(|n| {
            [
                (n % columns) as f32 * CELL - size[0] / 2.0 + CELL / 2.0,
                (n / columns) as f32 * ROW - size[1] / 2.0 + ROW / 2.0,
            ]
        })
        .collect();
    for (n, model) in models.iter().enumerate() {
        let (part, _) = build(model, palette);
        if part.positions.is_empty() {
            continue;
        }
        let (low, high) = bounds(&part);
        let longest = (0..3)
            .map(|axis| high[axis] - low[axis])
            .fold(0.0, f32::max);
        let scale = SHOWN / longest.max(1e-4);
        let centre = [(low[0] + high[0]) / 2.0, low[1], (low[2] + high[2]) / 2.0];
        let cell = cells[n];
        let base = mesh.positions.len() as u32;
        mesh.positions.extend(part.positions.iter().map(|p| {
            [
                (p[0] - centre[0]) * scale + cell[0],
                (p[1] - centre[1]) * scale + PLATE,
                (p[2] - centre[2]) * scale + cell[1],
            ]
        }));
        mesh.normals.extend(&part.normals);
        mesh.colors.extend(&part.colors);
        mesh.indices.extend(part.indices.iter().map(|i| i + base));
    }
    Sheet {
        mesh,
        size,
        columns,
        order: models.iter().collect(),
        cells,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn palette() -> Palette {
        Palette::load().unwrap()
    }

    #[test]
    fn every_group_has_models_with_unique_ids_and_names() {
        let mut ids = BTreeSet::new();
        for group in Group::ALL {
            assert_eq!(Group::from_key(group.key()), Some(group));
            assert!(!group.models().is_empty(), "{} is empty", group.key());
            for model in group.models() {
                assert!(ids.insert(model.id), "{} appears twice", model.id);
                assert!(!model.nombre.is_empty());
            }
        }
        assert_eq!(Group::from_key("nada"), None);
    }

    #[test]
    fn every_model_is_solid_small_and_painted_from_the_palette() {
        let palette = palette();
        let swatches: BTreeSet<[u32; 4]> = palette_colors(&palette);
        for group in Group::ALL {
            for model in group.models() {
                let (mesh, missing) = build(model, &palette);
                let id = model.id;
                assert!(
                    missing.is_empty(),
                    "{id}: colors not in the palette: {missing:?}"
                );
                assert!(mesh.triangles() >= 8, "{id} is too simple to read");
                assert!(
                    mesh.triangles() <= 1_500,
                    "{id} has {} triangles",
                    mesh.triangles()
                );
                assert_eq!(mesh.positions.len(), mesh.normals.len(), "{id}");
                assert_eq!(mesh.positions.len(), mesh.colors.len(), "{id}");
                assert!(mesh
                    .indices
                    .iter()
                    .all(|&i| (i as usize) < mesh.positions.len()));
                assert!(
                    mesh.positions.iter().flatten().all(|v| v.is_finite()),
                    "{id}"
                );
                for normal in &mesh.normals {
                    let length = normal.iter().map(|v| v * v).sum::<f32>().sqrt();
                    assert!((length - 1.0).abs() < 1e-3, "{id}: normal {normal:?}");
                }
                assert!(
                    mesh.colors
                        .iter()
                        .all(|c| swatches.contains(&c.map(f32::to_bits))),
                    "{id} has a color that is not a palette swatch"
                );
                let (low, high) = bounds(&mesh);
                assert!(
                    low[1].abs() < 0.01,
                    "{id} does not stand on the ground: {}",
                    low[1]
                );
                for axis in 0..3 {
                    let side = high[axis] - low[axis];
                    assert!(side <= 1.0, "{id} is {side} units along axis {axis}");
                }
                assert!(high[1] - low[1] >= 0.01, "{id} is flat");
                // Built twice, the same mesh: no hidden state, no randomness.
                assert_eq!(mesh, build(model, &palette).0, "{id} is not deterministic");
            }
        }
    }

    fn palette_colors(palette: &Palette) -> BTreeSet<[u32; 4]> {
        palette
            .names()
            .filter_map(|name| palette.get(name))
            .map(|swatch| swatch.linear().map(f32::to_bits))
            .collect()
    }

    #[test]
    fn a_sheet_holds_every_model_inside_its_plate() {
        let palette = palette();
        for group in Group::ALL {
            let sheet = sheet(group, &palette);
            assert_eq!(sheet.order.len(), group.models().len());
            assert_eq!(sheet.cells.len(), sheet.order.len());
            assert!(sheet.columns >= 1 && sheet.columns <= sheet.order.len());
            let (low, high) = bounds(&sheet.mesh);
            assert!(low[0] >= -sheet.size[0] / 2.0 - 1e-4 && high[0] <= sheet.size[0] / 2.0 + 1e-4);
            assert!(low[2] >= -sheet.size[1] / 2.0 - 1e-4 && high[2] <= sheet.size[1] / 2.0 + 1e-4);
            assert!(high[1] <= PLATE + SHOWN + 1e-4);
        }
    }

    #[test]
    fn a_frame_leans_forward_and_turns() {
        let upright = Frame::ground(2.0);
        assert_eq!(upright.p(1.0, 1.0, 0.0), [2.0, 2.0, 0.0]);
        let leaning = Frame::at([0.0; 3], 1.0, std::f32::consts::FRAC_PI_2, 0.0);
        let tip = leaning.p(0.0, 1.0, 0.0);
        assert!(
            tip[1].abs() < 1e-6 && (tip[2] - 1.0).abs() < 1e-6,
            "{tip:?}"
        );
    }
}
