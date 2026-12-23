//! Buildings: homes and the civic and working buildings of a town (ART_BIBLE §09).
use super::Model;

pub const MODELS: &[Model] = &[Model {
    id: "building_house",
    nombre: "Casa",
    build: |b| {
        let size = [0.24, 0.13, 0.18];
        let (wall, roof, ends, door) = (
            b.color("bone"),
            b.color("terracotta"),
            b.color("wood_mid"),
            b.color("wood_dark"),
        );
        b.block([0.0; 3], 0.0, size, wall, None);
        b.gable([0.0; 3], 0.0, size, 0.1, roof, ends);
        let z = size[2] / 2.0 + 0.004;
        b.face(
            &[
                [-0.025, 0.0, z],
                [0.025, 0.0, z],
                [0.025, 0.08, z],
                [-0.025, 0.08, z],
            ],
            door,
            [0.0; 3],
        );
    },
}];
