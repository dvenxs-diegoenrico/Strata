//! What stands in the yards, the fields and the harbours of the later eras, in place of the
//! firewood, the barrels and the haystacks of the first (`forms::FORMS` says which for which).
use super::buildings::{card, cylinder, door, front, hip, pane, Color, Drum};
use super::disasters::smoke;
use super::props::hull;
use super::shapes::ball;
use super::{set, Builder, Model, Point};
use std::f32::consts::{FRAC_PI_2, TAU};

pub const MODELS: &[Model] = &[
    Model {
        id: "prop_platform_scale",
        nombre: "Báscula de plataforma",
        build: |b| scale(b, false),
    },
    Model {
        id: "prop_digital_scale",
        nombre: "Báscula digital",
        build: |b| scale(b, true),
    },
    Model {
        id: "prop_rotary_line",
        nombre: "Tendedero giratorio",
        build: rotary_line,
    },
    Model {
        id: "prop_drying_box",
        nombre: "Secadero solar",
        build: drying_box,
    },
    Model {
        id: "prop_coal_box",
        nombre: "Carbonera",
        build: coal_box,
    },
    Model {
        id: "prop_gas_bottles",
        nombre: "Bombonas de gas",
        build: gas_bottles,
    },
    Model {
        id: "prop_home_battery",
        nombre: "Batería doméstica",
        build: home_battery,
    },
    Model {
        id: "prop_milk_churns",
        nombre: "Lecheras",
        build: milk_churns,
    },
    Model {
        id: "prop_bins",
        nombre: "Cubos de basura",
        build: bins,
    },
    Model {
        id: "prop_rain_tank",
        nombre: "Depósito de lluvia",
        build: rain_tank,
    },
    Model {
        id: "prop_bird_scarer",
        nombre: "Espantapájaros de cintas",
        build: bird_scarer,
    },
    Model {
        id: "prop_field_sensor",
        nombre: "Sonda de campo",
        build: field_sensor,
    },
    Model {
        id: "prop_square_bales",
        nombre: "Pacas de paja",
        build: square_bales,
    },
    Model {
        id: "prop_round_bales",
        nombre: "Rulos de paja",
        build: |b| round_bales(b, false),
    },
    Model {
        id: "prop_wrapped_bales",
        nombre: "Rulos envueltos",
        build: |b| round_bales(b, true),
    },
    Model {
        id: "prop_tractor",
        nombre: "Tractor",
        build: tractor,
    },
    Model {
        id: "prop_field_robot",
        nombre: "Robot de labranza",
        build: field_robot,
    },
    Model {
        id: "prop_pallet",
        nombre: "Palé de sacos",
        build: pallet,
    },
    Model {
        id: "prop_grain_box",
        nombre: "Contenedor de grano",
        build: grain_box,
    },
    Model {
        id: "prop_steamer",
        nombre: "Vapor",
        build: |b| ship(b, 2),
    },
    Model {
        id: "prop_motor_ship",
        nombre: "Motonave",
        build: |b| ship(b, 3),
    },
    Model {
        id: "prop_electric_ship",
        nombre: "Barco eléctrico",
        build: |b| ship(b, 6),
    },
    Model {
        id: "era2_farm",
        nombre: "Granja de ladrillo",
        build: |b| farm(b, 2),
    },
    Model {
        id: "era3_farm",
        nombre: "Nave agrícola",
        build: |b| farm(b, 3),
    },
    Model {
        id: "era6_farm",
        nombre: "Granja de invernadero",
        build: |b| farm(b, 6),
    },
    Model {
        id: "era2_fishing_hut",
        nombre: "Lonja de ladrillo",
        build: |b| fishery(b, 2),
    },
    Model {
        id: "era3_fishing_hut",
        nombre: "Lonja con cámara fría",
        build: |b| fishery(b, 3),
    },
    Model {
        id: "era6_fishing_hut",
        nombre: "Criadero marino",
        build: |b| fishery(b, 6),
    },
    Model {
        id: "era2_flood_house",
        nombre: "Casa de ladrillo inundada",
        build: |b| flooded(b, "building_house_brick"),
    },
    Model {
        id: "era3_flood_house",
        nombre: "Casa moderna inundada",
        build: |b| flooded(b, "building_house_modern"),
    },
    Model {
        id: "era6_flood_house",
        nombre: "Casa solar inundada",
        build: |b| flooded(b, "building_house_eco"),
    },
];

/// A wheel standing on the ground, its axle along x.
fn wheel(b: &mut Builder, x: f32, z: f32, r: f32, wide: f32) {
    let (tyre, hub) = (b.color("soft_black"), b.color("pale_gold"));
    cylinder(
        b,
        [x - wide / 2.0, r, z],
        [x + wide / 2.0, r, z],
        r,
        10,
        tyre,
        Some(tyre),
    );
    let half = wide / 2.0 + 0.001;
    cylinder(
        b,
        [x - half, r, z],
        [x + half, r, z],
        r * 0.45,
        8,
        hub,
        Some(hub),
    );
}

/// A panel tilted to the sun: `at` is the middle of its lower edge.
pub(super) fn panel(b: &mut Builder, at: Point, wide: f32, deep: f32, rise: f32) {
    let (glass, rim) = (b.color("muted_blue"), b.color("rock_light"));
    let half = wide / 2.0;
    card(
        b,
        &[
            [at[0] - half, at[1], at[2]],
            [at[0] + half, at[1], at[2]],
            [at[0] + half, at[1] + rise, at[2] - deep],
            [at[0] - half, at[1] + rise, at[2] - deep],
        ],
        glass,
    );
    b.beam(
        [at[0] - half, at[1], at[2]],
        [at[0] + half, at[1], at[2]],
        0.003,
        rim,
    );
}

/// A small light that goes on and off.
pub(super) fn blink(b: &mut Builder, at: Point, beat: f32) {
    let lit = if b.wave(beat) > -0.2 {
        b.color("pale_gold")
    } else {
        b.color("brass")
    };
    ball(b, at, [0.003; 3], 0.0, [lit; 3]);
}

fn scale(b: &mut Builder, digital: bool) {
    let (iron, plate, post) = if digital {
        ("rock_light", "bone", "plaster_shadow")
    } else {
        ("rock_dark", "rock_light", "cloth_madder_dark")
    };
    let (iron, plate, post) = (b.color(iron), b.color(plate), b.color(post));
    b.block([0.0; 3], 0.0, [0.07, 0.012, 0.055], iron, Some(plate));
    b.block(
        [0.0, 0.0, -0.034],
        0.0,
        [0.014, 0.085, 0.01],
        post,
        Some(post),
    );
    if digital {
        let (screen, light) = (b.color("soft_black"), b.color("water_foam"));
        b.block(
            [0.0, 0.085, -0.03],
            0.0,
            [0.04, 0.024, 0.008],
            post,
            Some(post),
        );
        front(b, [-0.017, 0.017], [0.089, 0.105], -0.0255, screen);
        let shown = 0.008 + 0.004 * b.wave(0.0);
        front(b, [-0.013, shown], [0.094, 0.1], -0.025, light);
    } else {
        // The dial, and the hand that trembles as something is set down.
        let (face, hand) = (b.color("bone"), b.color("soft_black"));
        cylinder(
            b,
            [0.0, 0.1, -0.038],
            [0.0, 0.1, -0.026],
            0.02,
            10,
            post,
            Some(face),
        );
        let a = 0.5 * b.wave(0.0);
        b.beam(
            [0.0, 0.1, -0.024],
            [0.015 * a.sin(), 0.1 + 0.015 * a.cos(), -0.024],
            0.003,
            hand,
        );
    }
}

fn rotary_line(b: &mut Builder) {
    let (post, cord) = (b.color("rock_light"), b.color("rock_mid"));
    let high = 0.082;
    b.beam([0.0; 3], [0.0, high, 0.0], 0.006, post);
    let sway = 0.12 * b.wave(0.0);
    let arm = |n: usize, r: f32| -> Point {
        let a = sway + n as f32 * FRAC_PI_2;
        [r * a.cos(), high + 0.002, r * a.sin()]
    };
    for n in 0..4 {
        b.beam([0.0, high - 0.02, 0.0], arm(n, 0.054), 0.003, post);
        for r in [0.032, 0.052] {
            b.beam(arm(n, r), arm(n + 1, r), 0.0016, cord);
        }
    }
    for (n, (dye, long)) in [
        ("cloth_indigo_light", 0.036),
        ("bone", 0.044),
        ("cloth_madder_light", 0.03),
        ("cloth_slate_light", 0.04),
    ]
    .into_iter()
    .enumerate()
    {
        let (from, to) = (arm(n, 0.052), arm(n + 1, 0.052));
        let on = |t: f32, drop: f32| -> Point {
            [
                from[0] + (to[0] - from[0]) * t,
                from[1] - drop,
                from[2] + (to[2] - from[2]) * t,
            ]
        };
        let color = b.color(dye);
        card(
            b,
            &[on(0.2, 0.0), on(0.8, 0.0), on(0.8, long), on(0.2, long)],
            color,
        );
    }
}

fn drying_box(b: &mut Builder) {
    let (shell, trim, glass) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("window_glass"),
    );
    b.block([0.0; 3], 0.0, [0.075, 0.062, 0.045], shell, Some(trim));
    front(b, [-0.03, 0.03], [0.01, 0.052], 0.0235, glass);
    // The washing goes round behind the glass.
    for (n, dye) in ["cloth_indigo", "cloth_madder", "cloth_ochre"]
        .into_iter()
        .enumerate()
    {
        let a = (b.phase() + n as f32 / 3.0) * TAU;
        let color = b.color(dye);
        let (x, y) = (0.012 * a.cos(), 0.031 + 0.01 * a.sin());
        front(
            b,
            [x - 0.006, x + 0.006],
            [y - 0.005, y + 0.005],
            0.0245,
            color,
        );
    }
    panel(b, [0.0, 0.066, 0.022], 0.072, 0.042, 0.02);
}

fn coal_box(b: &mut Builder) {
    let (brick, trim, coal, shine) = (
        b.color("terracotta"),
        b.color("cloth_madder_dark"),
        b.color("soft_black"),
        b.color("warm_charcoal"),
    );
    b.block(
        [0.0, 0.0, -0.028],
        0.0,
        [0.1, 0.05, 0.01],
        brick,
        Some(trim),
    );
    for x in [-0.045, 0.045] {
        b.block([x, 0.0, 0.0], 0.0, [0.01, 0.036, 0.06], brick, Some(trim));
    }
    b.block(
        [0.0, 0.0, 0.028],
        0.0,
        [0.08, 0.016, 0.006],
        trim,
        Some(trim),
    );
    for (x, y, z, r) in [
        (-0.022, 0.012, 0.0, 0.02),
        (0.02, 0.013, -0.004, 0.021),
        (0.0, 0.024, -0.012, 0.018),
        (0.004, 0.01, 0.014, 0.014),
    ] {
        ball(b, [x, y, z], [r, r * 0.8, r], 0.3, [coal, coal, shine]);
    }
    // The shovel left against the wall.
    let (handle, blade) = (b.color("wood_mid"), b.color("rock_mid"));
    b.beam([0.056, 0.012, 0.02], [0.05, 0.07, -0.006], 0.004, handle);
    b.block(
        [0.057, 0.0, 0.022],
        0.0,
        [0.016, 0.016, 0.004],
        blade,
        Some(blade),
    );
}

fn gas_bottles(b: &mut Builder) {
    let (cap, slab) = (b.color("rock_light"), b.color("rock_mid"));
    b.block([0.0; 3], 0.0, [0.1, 0.006, 0.045], slab, Some(slab));
    for (x, paint) in [(-0.026, "cloth_ochre"), (0.022, "terracotta")] {
        let paint = b.color(paint);
        Drum::new([x, 0.006, 0.0], [0.018, 0.018], 0.042, 10).draw(b, paint, Some(paint));
        b.cone([x, 0.048, 0.0], 0.018, 0.012, 10, paint, 0.0);
        Drum::new([x, 0.054, 0.0], [0.008, 0.008], 0.01, 8).draw(b, cap, Some(cap));
    }
    let hose = b.color("soft_black");
    b.beam([0.022, 0.062, 0.0], [0.05, 0.05, -0.018], 0.003, hose);
}

fn home_battery(b: &mut Builder) {
    let (shell, trim, seam) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("water_shallow"),
    );
    b.block([0.0; 3], 0.0, [0.085, 0.008, 0.035], trim, Some(trim));
    for x in [-0.021, 0.021] {
        b.block(
            [x, 0.008, 0.0],
            0.0,
            [0.036, 0.066, 0.026],
            shell,
            Some(trim),
        );
        // How full it is: the bar of light rises and falls.
        let full = 0.034 + 0.016 * b.wave(x * 4.0);
        front(
            b,
            [x - 0.003, x + 0.003],
            [0.016, 0.016 + full],
            0.014,
            seam,
        );
    }
    blink(b, [0.0, 0.066, 0.014], 0.3);
}

fn milk_churns(b: &mut Builder) {
    let (tin, dark, lid) = (
        b.color("rock_light"),
        b.color("rock_mid"),
        b.color("plaster_shadow"),
    );
    for (x, z) in [(-0.02, 0.0), (0.016, -0.012), (0.012, 0.024)] {
        Drum::new([x, 0.0, z], [0.014, 0.014], 0.032, 10).draw(b, tin, None);
        Drum::new([x, 0.032, z], [0.014, 0.008], 0.01, 10).draw(b, dark, None);
        Drum::new([x, 0.042, z], [0.0095, 0.0095], 0.006, 10).draw(b, lid, Some(lid));
        b.prism([x, 0.01, z], 0.0148, 0.003, 10, dark, dark, 0.0);
    }
}

fn bins(b: &mut Builder) {
    for (x, paint, lid) in [
        (-0.021, "cloth_moss", "cloth_moss_dark"),
        (0.021, "cloth_slate", "cloth_slate_dark"),
    ] {
        let (paint, lid, tyre) = (b.color(paint), b.color(lid), b.color("soft_black"));
        b.block([x, 0.004, 0.0], 0.0, [0.032, 0.046, 0.032], paint, None);
        b.block([x, 0.05, 0.001], 0.0, [0.036, 0.006, 0.038], lid, Some(lid));
        b.beam(
            [x - 0.014, 0.052, -0.02],
            [x + 0.014, 0.052, -0.02],
            0.004,
            lid,
        );
        b.beam(
            [x - 0.016, 0.005, -0.014],
            [x + 0.016, 0.005, -0.014],
            0.01,
            tyre,
        );
    }
}

fn rain_tank(b: &mut Builder) {
    let (shell, rib, tap, leaf) = (
        b.color("cloth_moss"),
        b.color("cloth_moss_dark"),
        b.color("brass"),
        b.color("leaf_mid"),
    );
    Drum::new([0.0; 3], [0.026, 0.026], 0.064, 12).draw(b, shell, Some(rib));
    for y in [0.014, 0.03, 0.046] {
        b.prism([0.0, y, 0.0], 0.0272, 0.003, 12, rib, rib, 0.0);
    }
    // It feeds the plants on its lid, and the tap drips.
    let tones = [b.shade(leaf), leaf, b.tint(leaf)];
    ball(b, [0.0, 0.068, 0.0], [0.02, 0.01, 0.02], 0.0, tones);
    b.beam([0.0, 0.014, 0.025], [0.0, 0.014, 0.036], 0.004, tap);
    let drop = b.color("water_foam");
    let y = 0.011 - 0.008 * b.phase();
    ball(b, [0.0, y, 0.036], [0.0018; 3], 0.0, [drop; 3]);
}

fn bird_scarer(b: &mut Builder) {
    let post = b.color("rock_light");
    b.beam([0.0; 3], [0.0, 0.085, 0.0], 0.005, post);
    b.beam([-0.03, 0.082, 0.0], [0.03, 0.082, 0.0], 0.003, post);
    // Strips of foil that flash as the wind turns them.
    for (n, x) in [-0.028, -0.009, 0.01, 0.028].into_iter().enumerate() {
        let color = b.color(
            [
                "water_foam",
                "cloth_madder_light",
                "pale_gold",
                "water_foam",
            ][n],
        );
        let fly = 0.012 * b.wave(n as f32 * 0.27);
        card(
            b,
            &[
                [x - 0.004, 0.081, 0.0],
                [x + 0.004, 0.081, 0.0],
                [x + 0.004, 0.046, 0.006 + fly],
                [x - 0.004, 0.046, 0.006 + fly],
            ],
            color,
        );
    }
}

fn field_sensor(b: &mut Builder) {
    let (post, shell) = (b.color("rock_light"), b.color("bone"));
    b.beam([0.0; 3], [0.0, 0.08, 0.0], 0.005, post);
    b.block(
        [0.0, 0.05, 0.004],
        0.0,
        [0.016, 0.02, 0.01],
        shell,
        Some(shell),
    );
    panel(b, [0.0, 0.074, 0.014], 0.034, 0.024, 0.014);
    blink(b, [0.0, 0.06, 0.011], 0.0);
    // Cups that count the wind.
    let cup = b.color("cloth_madder");
    for n in 0..3 {
        let a = (b.phase() + n as f32) * TAU / 3.0;
        let at = [0.014 * a.cos(), 0.094, 0.014 * a.sin()];
        b.beam([0.0, 0.094, 0.0], at, 0.002, post);
        ball(b, at, [0.004; 3], 0.0, [cup; 3]);
    }
    b.beam([0.0, 0.08, 0.0], [0.0, 0.096, 0.0], 0.003, post);
}

fn square_bales(b: &mut Builder) {
    let (hay, pale, twine) = (
        b.color("thatch_mid"),
        b.color("pale_gold"),
        b.color("thatch_dark"),
    );
    for (x, y, z, yaw) in [
        (-0.03, 0.0, -0.014, 0.0_f32),
        (0.03, 0.0, -0.014, 0.05),
        (-0.028, 0.0, 0.02, -0.04),
        (0.03, 0.0, 0.02, 0.0),
        (-0.012, 0.028, 0.002, 0.08),
        (0.01, 0.056, 0.004, 1.4),
    ] {
        b.block([x, y, z], yaw, [0.054, 0.028, 0.03], hay, Some(pale));
        let (s, c) = yaw.sin_cos();
        for d in [-0.014, 0.014] {
            b.block(
                [x + d * c, y, z + d * s],
                yaw,
                [0.0024, 0.0286, 0.0306],
                twine,
                Some(twine),
            );
        }
    }
}

fn round_bales(b: &mut Builder, wrapped: bool) {
    let (side, end, core) = if wrapped {
        ("bone", "plaster_shadow", "cloth_moss_light")
    } else {
        ("thatch_mid", "pale_gold", "thatch_dark")
    };
    let (side, end, core) = (b.color(side), b.color(end), b.color(core));
    for (x, z) in [(-0.032, -0.014), (0.03, 0.012)] {
        let r = 0.03;
        cylinder(
            b,
            [x, r, z - 0.022],
            [x, r, z + 0.022],
            r,
            12,
            side,
            Some(end),
        );
        for s in [-1.0, 1.0] {
            let face = z + s * 0.0225;
            cylinder(
                b,
                [x, r, face - 0.0004],
                [x, r, face + 0.0004],
                0.012,
                8,
                core,
                Some(core),
            );
        }
    }
}

fn tractor(b: &mut Builder) {
    let (paint, dark, glass, iron) = (
        b.color("cloth_madder"),
        b.color("cloth_madder_dark"),
        b.color("window_glass"),
        b.color("rock_dark"),
    );
    b.block(
        [0.0, 0.026, 0.034],
        0.0,
        [0.036, 0.03, 0.062],
        paint,
        Some(dark),
    );
    b.block(
        [0.0, 0.026, -0.02],
        0.0,
        [0.05, 0.026, 0.048],
        paint,
        Some(dark),
    );
    b.block([0.0, 0.052, -0.02], 0.0, [0.044, 0.04, 0.042], glass, None);
    b.block(
        [0.0, 0.092, -0.02],
        0.0,
        [0.052, 0.006, 0.05],
        paint,
        Some(dark),
    );
    front(b, [-0.012, 0.012], [0.032, 0.05], 0.0655, iron);
    for x in [-0.034, 0.034] {
        wheel(b, x, -0.026, 0.032, 0.018);
        wheel(b, x * 0.8, 0.05, 0.018, 0.012);
    }
    b.beam([0.012, 0.056, 0.046], [0.012, 0.088, 0.046], 0.005, iron);
    if b.step.is_some() {
        smoke(b, [0.012, 0.092, 0.046], 2, 0.3);
    }
    // The plough it pulls.
    b.beam([0.0, 0.024, -0.044], [0.0, 0.024, -0.09], 0.006, iron);
    for x in [-0.022, 0.0, 0.022] {
        b.beam([x, 0.026, -0.082], [x, 0.002, -0.092], 0.007, iron);
    }
    b.beam([-0.026, 0.026, -0.082], [0.026, 0.026, -0.082], 0.006, dark);
}

fn field_robot(b: &mut Builder) {
    let (shell, trim, arm) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("rock_mid"),
    );
    b.block(
        [0.0, 0.02, 0.0],
        0.0,
        [0.05, 0.016, 0.07],
        shell,
        Some(trim),
    );
    for x in [-0.03, 0.03] {
        for z in [-0.024, 0.024] {
            wheel(b, x, z, 0.015, 0.01);
        }
    }
    panel(b, [0.0, 0.04, 0.03], 0.05, 0.056, 0.014);
    // The arm that weeds goes down and up.
    let dip = 0.008 * b.wave(0.0);
    b.beam([0.0, 0.032, 0.035], [0.0, 0.036, 0.056], 0.005, arm);
    b.beam([0.0, 0.036, 0.056], [0.0, 0.011 + dip, 0.062], 0.004, arm);
    blink(b, [0.0, 0.034, 0.037], 0.5);
}

fn pallet(b: &mut Builder) {
    let (wood, dark) = (b.color("wood_light"), b.color("wood_dark"));
    for z in [-0.028, 0.0, 0.028] {
        b.block([0.0, 0.0, z], 0.0, [0.09, 0.007, 0.01], dark, Some(dark));
    }
    b.block(
        [0.0, 0.007, 0.0],
        0.0,
        [0.092, 0.004, 0.07],
        wood,
        Some(wood),
    );
    let (paper, seam, mark) = (
        b.color("aged_paper"),
        b.color("dust"),
        b.color("cloth_ochre"),
    );
    for layer in 0..3 {
        for x in [-0.022, 0.022] {
            let y = 0.011 + layer as f32 * 0.015;
            let shift = if layer % 2 == 0 { 0.0 } else { 0.002 };
            b.block([x, y, shift], 0.0, [0.04, 0.014, 0.06], paper, Some(seam));
            front(
                b,
                [x - 0.01, x + 0.01],
                [y + 0.004, y + 0.01],
                0.031 + shift,
                mark,
            );
        }
    }
}

fn grain_box(b: &mut Builder) {
    let (shell, trim, glass, grain) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("window_glass"),
        b.color("pale_gold"),
    );
    b.block([0.0; 3], 0.0, [0.09, 0.056, 0.06], shell, Some(trim));
    front(b, [-0.03, 0.03], [0.012, 0.046], 0.031, glass);
    front(b, [-0.028, 0.028], [0.014, 0.034], 0.0318, grain);
    b.block(
        [0.0, 0.056, 0.0],
        0.0,
        [0.04, 0.008, 0.03],
        trim,
        Some(trim),
    );
    blink(b, [0.038, 0.048, 0.031], 0.1);
}

/// The ship that carries a cargo, as big as the sailing boat it takes the place of.
fn ship(b: &mut Builder, look: u8) {
    let paint = match look {
        2 => ["warm_charcoal", "soft_black", "cloth_madder", "wood_mid"],
        3 => ["cloth_indigo", "cloth_indigo_dark", "bone", "rock_light"],
        _ => ["bone", "plaster_shadow", "water_shallow", "plaster_shadow"],
    };
    let paint = paint.map(|name| b.color(name));
    let d = 0.034;
    hull(b, [0.2, d, 0.064], paint);
    let (white, trim, glass) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("window_glass"),
    );
    match look {
        2 => {
            // A deckhouse, a tall funnel that smokes and a mast.
            let (funnel, band, mast) = (
                b.color("soft_black"),
                b.color("cloth_madder"),
                b.color("wood_dark"),
            );
            b.block(
                [-0.03, d * 0.6, 0.0],
                0.0,
                [0.06, 0.036, 0.036],
                white,
                Some(trim),
            );
            for x in [-0.044, -0.028, -0.012] {
                front(b, [x - 0.004, x + 0.004], [0.034, 0.046], 0.0185, glass);
            }
            Drum::new([-0.03, 0.054, 0.0], [0.011, 0.01], 0.05, 10).draw(b, funnel, Some(funnel));
            Drum::new([-0.03, 0.08, 0.0], [0.0114, 0.0112], 0.01, 10).draw(b, band, None);
            if b.step.is_some() {
                smoke(b, [-0.03, 0.112, 0.0], 3, 0.6);
            }
            b.beam([0.05, d * 0.5, 0.0], [0.05, 0.12, 0.0], 0.004, mast);
            b.beam([0.05, 0.12, 0.0], [0.088, d, 0.0], 0.0016, mast);
        }
        3 => {
            // The bridge aft, containers on the deck and a radar that turns.
            b.block(
                [-0.056, d * 0.6, 0.0],
                0.0,
                [0.036, 0.062, 0.042],
                white,
                Some(trim),
            );
            b.block(
                [-0.056, 0.068, 0.0],
                0.0,
                [0.038, 0.01, 0.044],
                glass,
                Some(trim),
            );
            for (n, x) in [-0.018, 0.016, 0.05].into_iter().enumerate() {
                for (level, dye) in [
                    ["terracotta", "cloth_ochre"],
                    ["cloth_moss", "cloth_madder"],
                    ["cloth_slate", "terracotta"],
                ][n]
                    .into_iter()
                    .enumerate()
                    .take(if n == 2 { 1 } else { 2 })
                {
                    let paint = b.color(dye);
                    let y = d * 0.6 + level as f32 * 0.018;
                    b.block([x, y, 0.0], 0.0, [0.03, 0.017, 0.034], paint, Some(paint));
                }
            }
            let a = b.phase() * TAU;
            let (dx, dz) = (0.012 * a.cos(), 0.012 * a.sin());
            b.beam([-0.056, 0.08, 0.0], [-0.056, 0.098, 0.0], 0.003, trim);
            b.beam(
                [-0.056 - dx, 0.098, -dz],
                [-0.056 + dx, 0.098, dz],
                0.004,
                white,
            );
        }
        _ => {
            // A low cabin, panels along the deck and two stiff wing sails.
            b.block(
                [-0.058, d * 0.6, 0.0],
                0.0,
                [0.032, 0.03, 0.036],
                glass,
                Some(white),
            );
            for x in [-0.022, 0.012, 0.046] {
                panel(b, [x, d + 0.004, 0.014], 0.028, 0.028, 0.004);
            }
            let turn = 0.5 + 0.15 * b.wave(0.0);
            let (s, c) = turn.sin_cos();
            for x in [-0.006, 0.03] {
                let reach = [0.014 * c, 0.014 * s];
                card(
                    b,
                    &[
                        [x - reach[0], d, -reach[1]],
                        [x + reach[0], d, reach[1]],
                        [x + reach[0] * 0.7, 0.14, reach[1] * 0.7],
                        [x - reach[0] * 0.7, 0.14, -reach[1] * 0.7],
                    ],
                    white,
                );
            }
        }
    }
}

/// The farmhouse a founder orders, as its era builds it.
fn farm(b: &mut Builder, look: u8) {
    match look {
        2 => {
            // A brick barn under slate, a wide door, and bales outside.
            let (wall, roof) = (b.color("terracotta"), b.color("rock_mid"));
            let size = [0.2, 0.1, 0.13];
            b.block([0.0; 3], 0.0, size, wall, None);
            hip(b, [0.0; 3], size, 0.06, roof);
            let z = size[2] / 2.0 + 0.004;
            door(b, [0.0, 0.0], [0.06, 0.075], z, b.color("cloth_moss_dark"));
            for x in [-0.068, 0.068] {
                pane(b, x, 0.04, [0.026, 0.032], z);
            }
            set(b, "prop_square_bales", [0.14, 0.0, 0.07], 0.4, 0.8);
        }
        3 => {
            // A metal shed with a rolling door, a silo and the tractor before it.
            let (wall, roof, rib) = (
                b.color("rock_light"),
                b.color("cloth_moss_dark"),
                b.color("rock_mid"),
            );
            let size = [0.2, 0.09, 0.13];
            b.block([-0.02, 0.0, -0.02], 0.0, size, wall, None);
            b.gable([-0.02, 0.0, -0.02], 0.0, size, 0.035, roof, wall);
            let z = -0.02 + size[2] / 2.0 + 0.004;
            front(b, [-0.06, 0.02], [0.0, 0.07], z, rib);
            for n in 0..5 {
                let y = 0.012 + n as f32 * 0.013;
                b.beam([-0.06, y, z + 0.001], [0.02, y, z + 0.001], 0.002, wall);
            }
            Drum::new([0.13, 0.0, -0.03], [0.032, 0.032], 0.15, 10).draw(b, wall, None);
            b.cone([0.13, 0.15, -0.03], 0.034, 0.025, 10, rib, 0.0);
            set(b, "prop_tractor", [0.06, 0.0, 0.11], 1.2, 0.9);
        }
        _ => {
            // A long glasshouse, green inside, a panelled service block and a robot at work.
            let (glass, bone, trim, leaf) = (
                b.color("window_glass"),
                b.color("bone"),
                b.color("plaster_shadow"),
                b.color("leaf_mid"),
            );
            let size = [0.16, 0.06, 0.13];
            b.block([-0.03, 0.0, 0.0], 0.0, size, glass, None);
            b.gable([-0.03, 0.0, 0.0], 0.0, size, 0.04, glass, glass);
            let z = size[2] / 2.0 + 0.002;
            for n in 0..5 {
                let x = -0.11 + n as f32 * 0.04;
                b.beam([x, 0.0, z], [x, size[1], z], 0.005, bone);
                if n < 4 {
                    let tone = if n % 2 == 0 { leaf } else { b.tint(leaf) };
                    front(b, [x + 0.006, x + 0.034], [0.004, 0.03], z, tone);
                }
            }
            b.beam([-0.11, size[1], z], [0.05, size[1], z], 0.005, bone);
            b.block(
                [0.095, 0.0, -0.01],
                0.0,
                [0.07, 0.07, 0.09],
                bone,
                Some(trim),
            );
            door(b, [0.095, 0.0], [0.03, 0.055], 0.037, b.color("rock_mid"));
            panel(b, [0.095, 0.074, 0.025], 0.06, 0.06, 0.03);
            set(b, "prop_field_robot", [0.03, 0.0, 0.12], 1.4, 0.9);
        }
    }
}

/// The fishery on its pier, as its era builds it.
fn fishery(b: &mut Builder, look: u8) {
    let (leg, deck, plank) = match look {
        2 => ("wood_dark", "wood_mid", "wood_light"),
        3 => ("rock_dark", "rock_mid", "rock_light"),
        _ => ("rock_light", "plaster_shadow", "bone"),
    };
    let (leg, deck, plank) = (b.color(leg), b.color(deck), b.color(plank));
    let lift = 0.05;
    for x in [-0.09, 0.0, 0.09] {
        for z in [-0.07, 0.07] {
            b.beam([x, 0.0, z], [x, lift, z], 0.012, leg);
        }
    }
    b.block(
        [0.0, lift, 0.0],
        0.0,
        [0.22, 0.012, 0.17],
        deck,
        Some(plank),
    );
    let floor = lift + 0.012;
    let at = [-0.03, floor, -0.02];
    let z = at[2] + 0.054;
    match look {
        2 => {
            let (wall, roof) = (b.color("terracotta"), b.color("rock_mid"));
            let size = [0.13, 0.08, 0.1];
            b.block(at, 0.0, size, wall, None);
            hip(b, at, size, 0.045, roof);
            door(
                b,
                [at[0], floor],
                [0.036, 0.06],
                z,
                b.color("cloth_indigo_dark"),
            );
            // The hand crane that lands the catch.
            let (iron, crate_wood) = (b.color("rock_dark"), b.color("wood_light"));
            let sway = 0.01 * b.wave(0.0);
            b.beam(
                [0.075, floor, 0.03],
                [0.075, floor + 0.09, 0.03],
                0.007,
                iron,
            );
            b.beam(
                [0.075, floor + 0.09, 0.03],
                [0.09, floor + 0.085, 0.08],
                0.005,
                iron,
            );
            b.beam(
                [0.09, floor + 0.085, 0.08],
                [0.09 + sway, floor + 0.035, 0.08],
                0.002,
                iron,
            );
            b.block(
                [0.09 + sway, floor + 0.016, 0.08],
                0.0,
                [0.026, 0.02, 0.02],
                crate_wood,
                Some(crate_wood),
            );
        }
        3 => {
            let (wall, trim, fan) = (
                b.color("bone"),
                b.color("cloth_indigo"),
                b.color("rock_mid"),
            );
            let size = [0.13, 0.075, 0.1];
            b.block(at, 0.0, size, wall, Some(fan));
            front(
                b,
                [at[0] - 0.065, at[0] + 0.065],
                [floor + 0.06, floor + 0.075],
                z,
                trim,
            );
            door(b, [at[0], floor], [0.05, 0.052], z, b.color("rock_light"));
            // The cold room's fan on the roof.
            let hub = [at[0] + 0.03, floor + 0.09, at[2]];
            b.block(
                [hub[0], floor + 0.075, hub[2]],
                0.0,
                [0.036, 0.014, 0.036],
                fan,
                Some(fan),
            );
            let a = b.phase() * FRAC_PI_2;
            for n in 0..2 {
                let t = a + n as f32 * FRAC_PI_2;
                let (dx, dz) = (0.014 * t.cos(), 0.014 * t.sin());
                b.beam(
                    [hub[0] - dx, hub[1], hub[2] - dz],
                    [hub[0] + dx, hub[1], hub[2] + dz],
                    0.004,
                    wall,
                );
            }
            for (n, dye) in ["cloth_indigo", "cloth_ochre"].into_iter().enumerate() {
                let paint = b.color(dye);
                b.block(
                    [0.08, floor + n as f32 * 0.018, 0.04],
                    0.1 * n as f32,
                    [0.036, 0.017, 0.028],
                    paint,
                    Some(paint),
                );
            }
        }
        _ => {
            // Round pens where fish go about, under a panelled cabin.
            let (wall, trim, water, fish) = (
                b.color("bone"),
                b.color("plaster_shadow"),
                b.color("water_shallow"),
                b.color("cloth_ochre"),
            );
            b.block(at, 0.0, [0.1, 0.06, 0.08], wall, Some(trim));
            front(
                b,
                [at[0] - 0.04, at[0] + 0.01],
                [floor + 0.02, floor + 0.05],
                z - 0.01,
                water,
            );
            door(
                b,
                [at[0] + 0.03, floor],
                [0.026, 0.05],
                z - 0.01,
                b.color("rock_mid"),
            );
            panel(b, [at[0], floor + 0.064, 0.012], 0.09, 0.06, 0.028);
            for (n, (x, pz)) in [(0.07, -0.035), (0.07, 0.04)].into_iter().enumerate() {
                Drum::new([x, floor, pz], [0.032, 0.032], 0.02, 12).draw(b, trim, Some(water));
                let a = b.phase() * TAU + n as f32 * 2.0;
                let swim = [x + 0.018 * a.cos(), floor + 0.021, pz + 0.018 * a.sin()];
                ball(b, swim, [0.005, 0.002, 0.004], 0.0, [fish; 3]);
            }
        }
    }
}

/// A house of its era with the river up to its windows.
pub(super) fn flooded(b: &mut Builder, house: &str) {
    let (deep, top, foam): (Color, Color, Color) = (
        b.color("water_mid"),
        b.color("water_shallow"),
        b.color("water_foam"),
    );
    b.prism([0.0; 3], 0.21, 0.05, 10, deep, top, 0.2);
    set(b, house, [0.0; 3], 0.0, 0.9);
    // The surface moves in short crests, and what floated off drifts by.
    for (n, (x, z)) in [(0.13, -0.12), (-0.05, 0.17), (0.15, 0.08), (-0.16, -0.02)]
        .into_iter()
        .enumerate()
    {
        let slide = 0.012 * b.wave(n as f32 * 0.3);
        b.beam(
            [x - 0.02 + slide, 0.052, z],
            [x + 0.02 + slide, 0.052, z + 0.006],
            0.005,
            foam,
        );
    }
    let (box_color, bob) = (b.color("wood_light"), 0.006 * b.wave(0.2));
    let turn = 0.5 + 0.3 * b.wave(0.6);
    b.block(
        [0.12, 0.04 + bob, 0.13],
        turn,
        [0.03, 0.024, 0.03],
        box_color,
        Some(box_color),
    );
}
