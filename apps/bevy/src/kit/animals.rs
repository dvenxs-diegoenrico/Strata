//! The animals of a village: hens, sheep, a dog and a cat. They are set dressing, not agents of
//! the simulation, but they keep the world's proportions (a hen comes up to a shin, a sheep to
//! a hip) and each has one small movement of its own, so a yard is never quite still.
use super::{Builder, Model};

pub const MODELS: &[Model] = &[
    Model {
        id: "animal_hen",
        nombre: "Gallina",
        build: hen,
    },
    Model {
        id: "animal_sheep",
        nombre: "Oveja",
        build: sheep,
    },
    Model {
        id: "animal_dog",
        nombre: "Perro",
        build: dog,
    },
    Model {
        id: "animal_cat",
        nombre: "Gato",
        build: cat,
    },
];

/// A white hen that pecks at the ground: twice in a loop the head goes down and comes back.
fn hen(b: &mut Builder) {
    let (feather, wing, comb, beak, leg) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("berry"),
        b.color("pale_gold"),
        b.color("brass"),
    );
    for x in [-0.003, 0.003] {
        b.beam([x, 0.0, 0.0], [x, 0.006, 0.0], 0.0016, leg);
    }
    b.soft(
        [0.0, 0.005, -0.001],
        0.0,
        [0.011, 0.009, 0.017],
        0.003,
        feather,
        feather,
    );
    b.soft(
        [0.0, 0.007, -0.002],
        0.0,
        [0.0125, 0.005, 0.009],
        0.0015,
        wing,
        wing,
    );
    // The tail stands up behind.
    b.beam([0.0, 0.011, -0.008], [0.0, 0.017, -0.012], 0.005, feather);
    let down = (b.wave(0.0) * 2.0).clamp(0.0, 1.0) * if b.wave(0.25) > 0.0 { 1.0 } else { 0.0 };
    let head = [0.0, 0.013 - 0.008 * down, 0.008 + 0.003 * down];
    b.beam([0.0, 0.011, 0.005], head, 0.005, feather);
    b.soft(
        [head[0], head[1], head[2]],
        0.0,
        [0.006, 0.006, 0.006],
        0.0015,
        feather,
        comb,
    );
    b.beam(
        [0.0, head[1] + 0.003, head[2] + 0.003],
        [0.0, head[1] + 0.002, head[2] + 0.007],
        0.002,
        beak,
    );
}

/// A sheep that grazes: a ball of wool on four dark legs, the dark head down in the grass most
/// of the time and up to look around now and then.
fn sheep(b: &mut Builder) {
    let (wool, top, face, leg) = (
        b.color("bone"),
        b.color("hair_white"),
        b.color("warm_charcoal"),
        b.color("soft_black"),
    );
    for (x, z) in [
        (-0.007, 0.011),
        (0.007, 0.011),
        (-0.007, -0.011),
        (0.007, -0.011),
    ] {
        b.beam([x, 0.0, z], [x, 0.016, z], 0.0045, leg);
    }
    b.soft(
        [0.0, 0.014, 0.0],
        0.0,
        [0.022, 0.02, 0.036],
        0.006,
        wool,
        top,
    );
    b.soft(
        [0.0, 0.03, -0.004],
        0.0,
        [0.016, 0.006, 0.022],
        0.003,
        top,
        top,
    );
    // Up to look around for a third of the loop, down grazing for the rest.
    let up = if b.wave(0.1) > 0.5 { 1.0 } else { 0.0 };
    let head = [0.0, 0.008 + 0.018 * up, 0.024 - 0.002 * up];
    b.beam(
        [0.0, 0.024, 0.016],
        [head[0], head[1] + 0.005, head[2]],
        0.008,
        wool,
    );
    b.soft(head, 0.0, [0.009, 0.009, 0.013], 0.002, face, face);
    for x in [-0.006, 0.006] {
        b.beam(
            [x * 0.6, head[1] + 0.008, head[2] - 0.003],
            [x, head[1] + 0.007, head[2] - 0.004],
            0.003,
            face,
        );
    }
    b.soft(
        [0.0, 0.022, -0.02],
        0.0,
        [0.006, 0.006, 0.005],
        0.0015,
        wool,
        wool,
    );
}

/// A village dog, standing: brown, with a pale muzzle, pricked ears and a tail that wags.
fn dog(b: &mut Builder) {
    let (coat, pale, dark) = (
        b.color("wood_mid"),
        b.color("wood_light"),
        b.color("wood_dark"),
    );
    for (x, z) in [
        (-0.005, 0.01),
        (0.005, 0.01),
        (-0.005, -0.01),
        (0.005, -0.01),
    ] {
        b.beam([x, 0.0, z], [x, 0.013, z], 0.0038, coat);
    }
    b.soft(
        [0.0, 0.012, 0.0],
        0.0,
        [0.013, 0.012, 0.03],
        0.003,
        coat,
        coat,
    );
    b.soft(
        [0.0, 0.019, 0.016],
        0.0,
        [0.011, 0.011, 0.012],
        0.0025,
        coat,
        coat,
    );
    b.soft(
        [0.0, 0.02, 0.026],
        0.0,
        [0.006, 0.006, 0.008],
        0.0015,
        pale,
        pale,
    );
    b.beam([0.0, 0.024, 0.033], [0.0, 0.024, 0.035], 0.003, dark);
    for x in [-0.004, 0.004] {
        b.cone([x, 0.029, 0.014], 0.0028, 0.006, 4, dark, 0.5);
    }
    let wag = 0.008 * b.wave(0.0);
    b.beam([0.0, 0.022, -0.014], [wag, 0.032, -0.022], 0.0035, coat);
}

/// A ginger cat sitting upright with its tail curled round, watching: a pale chest and muzzle,
/// darker ears and stripes across the back, and only the tip of the tail moves.
fn cat(b: &mut Builder) {
    let (coat, chest, dark) = (
        b.color("cloth_ochre"),
        b.color("bone"),
        b.color("cloth_ochre_dark"),
    );
    b.soft(
        [0.0, 0.0, -0.002],
        0.0,
        [0.011, 0.013, 0.014],
        0.003,
        coat,
        coat,
    );
    for z in [-0.006, -0.001] {
        b.soft(
            [0.0, 0.006, z],
            0.0,
            [0.0116, 0.0075, 0.002],
            0.0005,
            dark,
            dark,
        );
    }
    b.soft(
        [0.0, 0.002, 0.004],
        0.0,
        [0.006, 0.009, 0.005],
        0.0015,
        chest,
        chest,
    );
    for x in [-0.0028, 0.0028] {
        b.beam([x, 0.0, 0.006], [x, 0.009, 0.005], 0.003, coat);
    }
    b.soft(
        [0.0, 0.012, 0.003],
        0.0,
        [0.01, 0.009, 0.009],
        0.0025,
        coat,
        coat,
    );
    b.soft(
        [0.0, 0.0125, 0.0075],
        0.0,
        [0.005, 0.004, 0.002],
        0.0008,
        chest,
        chest,
    );
    let ink = b.color("ink");
    for x in [-0.0024, 0.0024] {
        b.beam([x, 0.0172, 0.0074], [x, 0.0172, 0.0078], 0.0014, ink);
        b.cone([x * 1.35, 0.02, 0.003], 0.0024, 0.005, 4, dark, 0.5);
    }
    let flick = 0.004 * b.wave(0.0);
    b.beam([0.005, 0.002, -0.008], [0.012, 0.002, -0.002], 0.003, coat);
    b.beam(
        [0.012, 0.002, -0.002],
        [0.013 + flick, 0.005, 0.006],
        0.003,
        dark,
    );
}
