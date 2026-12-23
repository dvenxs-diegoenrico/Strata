//! Objects: what stands in streets, fields and harbours (carts, barrels, fences, boats...).
use super::Model;

pub const MODELS: &[Model] = &[Model {
    id: "prop_barrel",
    nombre: "Barril",
    build: |b| {
        let (staves, hoop, lid) = (
            b.color("wood_mid"),
            b.color("rock_dark"),
            b.color("wood_light"),
        );
        b.prism([0.0; 3], 0.022, 0.05, 8, staves, lid, 0.0);
        b.prism([0.0, 0.012, 0.0], 0.0235, 0.005, 8, hoop, hoop, 0.0);
        b.prism([0.0, 0.034, 0.0], 0.0235, 0.005, 8, hoop, hoop, 0.0);
    },
}];
