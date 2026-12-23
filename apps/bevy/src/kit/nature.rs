//! Nature: trees, bushes, rocks, crops and water plants of the island's biomes (ART_BIBLE §08).
use super::Model;

pub const MODELS: &[Model] = &[Model {
    id: "nature_pine",
    nombre: "Pino",
    build: |b| {
        b.trunk([0.0, 0.0, 0.0], 0.07);
        let (low, high) = (b.color("leaf_dark"), b.color("leaf_mid"));
        b.cone([0.0, 0.05, 0.0], 0.075, 0.12, 6, low, 0.0);
        b.cone([0.0, 0.12, 0.0], 0.055, 0.1, 6, high, 0.5);
    },
}];
