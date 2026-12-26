//! How the models of the kit move. A loop is `STEPS` drawings long and plays at twelve drawings a
//! second, the "animación en dos" of the comic layer (ART_BIBLE §07: few frames, strong pose
//! changes, and motion only because something is happening).
//!
//! A model asks the builder which drawing it is on (`Builder::step`, `phase`, `wave`) and draws
//! that pose: a figure walks and works, a flame leaps, smoke climbs, a flag flies, water runs.
//! Plants need no code of their own: `sway` bends any model in the wind, more the higher up.
use super::{bounds, Builder, Model};
use crate::palette::Palette;
use crate::relief::ReliefMesh;

/// Drawings in one loop, and drawings per second.
pub const STEPS: u32 = 12;
pub const PER_SECOND: f32 = 12.0;

/// Added to a step, it asks an animal for its walk instead of what it does standing: a sheep
/// that is going somewhere steps and looks ahead, one that has stopped grazes.
pub const WALKING: u32 = 1 << 16;

/// The drawing of a loop that is on screen `seconds` after it began.
pub fn step_at(seconds: f32) -> u32 {
    (seconds.max(0.0) * PER_SECOND) as u32 % STEPS
}

/// Plants that the wind moves, by what their id says they are.
const SWAYS: [&str; 13] = [
    "pine",
    "tree",
    "oak",
    "palm",
    "bush",
    "reed",
    "wheat",
    "grass",
    "flower",
    "crop",
    "vegetable",
    "scrub",
    "hay",
];

/// Whether the wind bends this model. Rocks, stumps and anything burnt stiff stand still.
pub fn sways(id: &str) -> bool {
    id.starts_with("nature_")
        && SWAYS.iter().any(|word| id.contains(word))
        && !["dead", "burnt", "stump"]
            .iter()
            .any(|word| id.contains(word))
}

/// Bends a mesh in the wind: nothing at the foot, most at the top, a gust that travels through
/// the loop. The foot stays where it is, so a tree never slides on the ground.
pub fn sway(mesh: &mut ReliefMesh, step: u32, amount: f32) {
    let (low, high) = bounds(mesh);
    let tall = (high[1] - low[1]).max(1e-4);
    let phase = ((step & !WALKING) % STEPS) as f32 / STEPS as f32;
    for p in &mut mesh.positions {
        let up = ((p[1] - low[1]) / tall).clamp(0.0, 1.0);
        let gust = ((phase + up * 0.15) * std::f32::consts::TAU).sin();
        p[0] += amount * tall * up * up * gust;
    }
}

/// A model at one drawing of its loop.
pub fn build_at(model: &Model, palette: &Palette, step: u32) -> ReliefMesh {
    let mut b = Builder::new(palette);
    // The drawing of the loop, and whether it is the walk that is asked for.
    b.step = Some(((step & !WALKING) % STEPS) | (step & WALKING));
    (model.build)(&mut b);
    let mut mesh = b.mesh;
    if sways(model.id) {
        sway(&mut mesh, step, 0.05);
    }
    mesh
}

/// Whether a model moves at all: some drawing of its loop differs from the model at rest.
pub fn moves(model: &Model, palette: &Palette) -> bool {
    let rest = super::build(model, palette).0;
    (0..STEPS).any(|step| build_at(model, palette, step) != rest)
}
