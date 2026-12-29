//! What the island's crises look like (DESIGN §3.5 and the rule layers of the simulation: fire,
//! floods, volcano, drought, blight, epidemics, funerals, rebellion and war). Every model is a
//! state the simulation really has, so the view can show a disaster where it happens instead of
//! only naming it in a panel (ART_BIBLE §09: damage state is part of a building's anatomy).
use super::buildings::{door, window};
use super::{extrude, Builder, Frame, Model, Point};

/// The footprint and wall height of an ordinary house, as `scenery::towns` builds it.
const HOUSE: Point = [0.24, 0.13, 0.18];
const ROOF_RISE: f32 = 0.1;

pub const MODELS: &[Model] = &[
    Model {
        id: "disaster_fire_house",
        nombre: "Casa en llamas",
        build: fire_house,
    },
    Model {
        id: "disaster_burnt_house",
        nombre: "Casa calcinada",
        build: burnt_house,
    },
    Model {
        id: "disaster_flood_house",
        nombre: "Casa inundada",
        build: flood_house,
    },
    Model {
        id: "disaster_ash_house",
        nombre: "Casa bajo la ceniza",
        build: ash_house,
    },
    Model {
        id: "disaster_lava_vent",
        nombre: "Boca de lava",
        build: |b| vent(b, true),
    },
    Model {
        id: "disaster_cold_vent",
        nombre: "Boca de lava apagada",
        build: |b| vent(b, false),
    },
    Model {
        id: "disaster_dust",
        nombre: "Polvo de obra",
        build: dust_ring,
    },
    Model {
        id: "disaster_smoke",
        nombre: "Columna de humo",
        build: smoke_column,
    },
    Model {
        id: "disaster_flames",
        nombre: "Llamas de un tejado",
        build: flames,
    },
    Model {
        id: "disaster_pall",
        nombre: "Humo de un incendio",
        build: pall,
    },
    Model {
        id: "disaster_smoulder",
        nombre: "Rescoldo",
        build: smoulder,
    },
    Model {
        id: "disaster_drought_field",
        nombre: "Campo agrietado",
        build: drought_field,
    },
    Model {
        id: "disaster_blight_field",
        nombre: "Cosecha con plaga",
        build: blight_field,
    },
    Model {
        id: "disaster_quarantine",
        nombre: "Tienda de cuarentena",
        build: |b| quarantine(b, "berry"),
    },
    Model {
        id: "disaster_pyre",
        nombre: "Pira funeraria",
        build: pyre,
    },
    Model {
        id: "disaster_barricade",
        nombre: "Barricada",
        build: barricade,
    },
    Model {
        id: "disaster_war_camp",
        nombre: "Campamento de guerra",
        build: war_camp,
    },
    Model {
        id: "disaster_shroud",
        nombre: "Amortajado",
        build: shroud,
    },
];

fn house(b: &mut Builder, at: Point, wall: &str, roof: &str, ends: &str) {
    let (wall, roof, ends, wood) = (
        b.color(wall),
        b.color(roof),
        b.color(ends),
        b.color("wood_dark"),
    );
    b.block(at, 0.0, HOUSE, wall, None);
    b.gable(at, 0.0, HOUSE, ROOF_RISE, roof, ends);
    // The same door and window as the houses of the towns, so the house is known for one.
    let z = at[2] + HOUSE[2] / 2.0 + 0.004;
    door(b, [at[0] - 0.05, at[1]], [0.05, 0.08], z, wood);
    window(b, [at[0] + 0.055, at[1] + 0.04], [0.045, 0.045], z);
}

/// A tongue of fire: a hot cone with a brighter heart beside it. It leaps, leans and its heart
/// changes side; `beat` keeps the flames of one fire out of step with each other.
pub(crate) fn flame(b: &mut Builder, at: Point, size: f32, beat: f32) {
    let (fire, heart) = (b.color("lava_hot"), b.color("pale_gold"));
    let leap = 1.0 + 0.3 * b.wave(beat);
    let side = if b.wave(beat + 0.3) < 0.0 { -1.0 } else { 1.0 };
    let lean = 0.006 * size * b.wave(beat + 0.55);
    b.cone(
        [at[0] + lean, at[1], at[2]],
        0.022 * size,
        0.07 * size * leap,
        4,
        fire,
        0.5,
    );
    b.cone(
        [at[0] + side * 0.012 * size, at[1], at[2] + 0.012 * size],
        0.011 * size,
        0.04 * size * (2.0 - leap),
        4,
        heart,
        0.0,
    );
}

/// The dark pall of something burning that should not be. See `plume`.
pub(crate) fn smoke(b: &mut Builder, at: Point, puffs: usize, size: f32) {
    let tones = ["ash_dark", "ash_mid", "rock_mid", "rock_light"].map(|name| b.color(name));
    plume(b, at, puffs, size, tones, &[(0.0, 0.62), (2.6, 0.5)]);
}

/// Wood smoke from a kitchen fire: pale, and paler as it goes up. Single billows, since every
/// hearth of the island is redrawn at every step.
pub(crate) fn hearth_smoke(b: &mut Builder, at: Point, puffs: usize, size: f32) {
    let tones = ["rock_mid", "rock_light", "plaster_shadow", "bone"].map(|name| b.color(name));
    plume(b, at, puffs, size, tones, &[]);
}

/// Smoke: round billows that swell out of the fire, climb, are carried to one side, lose their
/// dark as they mix with the air, and break up and thin away at the top. Everything about a
/// billow depends only on how far it has climbed, and through a loop each climbs to where the
/// next one was: the column never stops rising and has no seam. `tones` go from the dark of
/// the fire to the pale of the open air; `bursts` are the smaller billows on each one's side
/// (which way round, and their share of its size).
fn plume(
    b: &mut Builder,
    at: Point,
    puffs: usize,
    size: f32,
    tones: [[f32; 4]; 4],
    bursts: &[(f32, f32)],
) {
    let [deep, dark, mid, pale] = tones.map(crate::surface::airy);
    let ease = |t: f32| {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    for n in 0..puffs {
        let t = n as f32 + b.phase();
        // How far up its life it is: 0 leaving the fire, 1 gone.
        let u = t / puffs as f32;
        let radius = (0.018 + 0.0072 * t) * size * ease(t / 0.7) * ease((1.0 - u) / 0.4);
        if radius < 0.0012 {
            continue;
        }
        let climb = (0.034 * t + 0.002 * t * (t - 1.0).max(0.0)) * size;
        // It rolls from side to side on its way, more as the wind gets hold of it.
        let roll = 0.007 * t.min(3.0) * size;
        let c = [
            at[0] + (0.012 * t + 0.0008 * t * t) * size + roll * (t * 2.3).sin(),
            at[1] + climb + radius * 0.9,
            at[2] - 0.006 * t * size + roll * (t * 1.7).cos() * 0.8 - roll * 0.8,
        ];
        let shades = if u < 0.3 {
            [deep, dark, mid]
        } else if u < 0.62 {
            [dark, mid, mid]
        } else {
            [mid, pale, pale]
        };
        billow(b, c, radius, t, shades);
        // Smaller billows burst from its side, and stand further off as it comes apart.
        for &(round, share) in bursts {
            let turn = t * 1.9 + round;
            let off = radius * (0.72 + 0.55 * u);
            let side = [
                c[0] + off * turn.cos(),
                c[1] + radius * 0.28 * (t * 2.9 + turn).sin(),
                c[2] + off * turn.sin(),
            ];
            let small = radius * share * (1.0 - 0.45 * u);
            if small > 0.0012 {
                billow(b, side, small, t + turn, shades);
            }
        }
    }
}

/// One round of a cloud of smoke, with few faces and a smooth light: a town has hundreds.
fn billow(b: &mut Builder, c: Point, r: f32, turn: f32, [under, flank, top]: [[f32; 4]; 3]) {
    const RINGS: [f32; 5] = [-90.0, -38.0, 5.0, 45.0, 90.0];
    const SIDES: usize = 7;
    let at = |ring: usize, k: usize| -> (Point, Point) {
        let (up, out) = RINGS[ring].to_radians().sin_cos();
        let round = turn + (ring as f32 * 0.5 + k as f32) * std::f32::consts::TAU / SIDES as f32;
        let n = [out * round.cos(), up, out * round.sin()];
        (
            [c[0] + n[0] * r, c[1] + n[1] * r * 0.88, c[2] + n[2] * r],
            n,
        )
    };
    for ring in 0..RINGS.len() - 1 {
        let tone = [under, flank, flank, top][ring];
        for k in 0..SIDES {
            let quad = [
                at(ring, k),
                at(ring, k + 1),
                at(ring + 1, k + 1),
                at(ring + 1, k),
            ];
            match ring {
                0 => b.curved(&quad[1..], tone, c),
                3 => b.curved(&quad[..3], tone, c),
                _ => b.curved(&quad, tone, c),
            }
        }
    }
}

fn fire_house(b: &mut Builder) {
    house(b, [0.0; 3], "plaster_shadow", "roof_dark", "warm_charcoal");
    let top = HOUSE[1] + ROOF_RISE * 0.55;
    flame(b, [-0.06, top, 0.0], 1.5, 0.0);
    flame(b, [0.05, top - 0.01, 0.03], 1.1, 0.37);
    flame(b, [0.1, HOUSE[1] * 0.4, HOUSE[2] / 2.0 + 0.01], 0.9, 0.74);
    smoke(b, [-0.02, HOUSE[1] + ROOF_RISE + 0.02, -0.03], 4, 1.0);
}

/// The fire on the roof of a house and at its front, with no house under them:
/// they are set over the house of any era while it burns.
fn flames(b: &mut Builder) {
    let ridge = HOUSE[1] + ROOF_RISE * 0.5;
    for (n, (x, y, z, size)) in [
        (-0.075, ridge - 0.02, 0.015, 1.5),
        (-0.02, ridge + 0.005, -0.02, 2.0),
        (0.045, ridge, 0.02, 1.7),
        (0.09, ridge - 0.025, -0.03, 1.2),
        (0.01, HOUSE[1] - 0.015, 0.075, 1.1),
        (-0.055, 0.05, HOUSE[2] / 2.0 + 0.008, 0.8),
        (0.055, 0.07, HOUSE[2] / 2.0 + 0.008, 0.7),
    ]
    .into_iter()
    .enumerate()
    {
        flame(b, [x, y, z], size, n as f32 * 0.29);
    }
    // A burning beam that has come down in front of the door.
    let ember = b.color("lava_hot");
    let foot = HOUSE[2] / 2.0 + 0.05;
    b.block([-0.05, 0.0, foot], 0.5, [0.07, 0.012, 0.014], ember, None);
}

/// The smoke over those flames, on its own: it goes with the wind and not with the house.
fn pall(b: &mut Builder) {
    // Where it leaves the fire it is thick, and always there.
    let tones =
        ["soft_black", "ash_dark", "ash_mid"].map(|name| crate::surface::airy(b.color(name)));
    billow(b, [0.0, 0.02, 0.0], 0.022, 0.0, tones);
    smoke(b, [0.0; 3], 6, 1.5);
}

/// What is left of a fire, days after: a thread of smoke out of the embers.
fn smoulder(b: &mut Builder) {
    let ash = b.color("soft_black");
    b.prism([0.0; 3], 0.045, 0.004, 7, ash, ash, 0.3);
    smoke(b, [-0.02, 0.02, 0.0], 5, 0.55);
    smoke(b, [0.06, 0.015, -0.03], 3, 0.35);
}

fn burnt_house(b: &mut Builder) {
    let (char_dark, char_mid, ash) = (
        b.color("soft_black"),
        b.color("warm_charcoal"),
        b.color("ash_mid"),
    );
    let [w, _, d] = HOUSE;
    // A bed of ash and four walls burnt down to different heights.
    b.block([0.0; 3], 0.0, [w + 0.04, 0.008, d + 0.04], ash, Some(ash));
    let walls = [
        ([0.0, 0.0, -d / 2.0], [w, 0.09, 0.02]),
        ([-w / 2.0, 0.0, 0.0], [0.02, 0.12, d]),
        ([w / 2.0, 0.0, 0.0], [0.02, 0.05, d]),
        ([-0.07, 0.0, d / 2.0], [0.1, 0.06, 0.02]),
    ];
    for (at, size) in walls {
        b.block(at, 0.0, size, char_mid, Some(char_dark));
    }
    // Two roof beams that fell across the room, and embers that still glow and fade.
    b.beam(
        [-w / 2.0, 0.12, -0.04],
        [0.09, 0.012, 0.06],
        0.014,
        char_dark,
    );
    let back = -d / 2.0 + 0.02;
    b.beam([-0.02, 0.012, back], [0.06, 0.09, back], 0.012, char_dark);
    let ember = b.color("lava_hot");
    let glow = 1.0 + 0.5 * b.wave(0.0);
    let size = [0.03 * glow, 0.006, 0.02 * glow];
    b.block([0.02, 0.008, 0.0], 0.3, size, ember, Some(ember));
    // It still smokes.
    smoke(b, [-0.03, 0.03, -0.02], 2, 0.4);
}

fn flood_house(b: &mut Builder) {
    let (deep, top, foam) = (
        b.color("water_mid"),
        b.color("water_shallow"),
        b.color("water_foam"),
    );
    b.prism([0.0; 3], 0.21, 0.05, 10, deep, top, 0.2);
    house(b, [0.0; 3], "bone", "terracotta", "wood_mid");
    // A foam line that swells and shrinks where the water meets the walls.
    let [w, _, d] = HOUSE;
    let swell = 0.006 * b.wave(0.0);
    let line = [w + 0.016 + swell, 0.006, d + 0.016 + swell];
    b.block([0.0, 0.05, 0.0], 0.0, line, foam, Some(foam));
    // What floats away: a crate that bobs and turns, a plank that drifts along the wall.
    let (crate_wood, plank) = (b.color("wood_light"), b.color("wood_mid"));
    let bob = 0.006 * b.wave(0.2);
    let turn = 0.5 + 0.3 * b.wave(0.6);
    let size = [0.03, 0.028, 0.03];
    b.block(
        [0.15, 0.04 + bob, 0.09],
        turn,
        size,
        crate_wood,
        Some(crate_wood),
    );
    let drift = 0.02 * b.wave(0.45);
    b.beam(
        [-0.17 + drift, 0.056, 0.08],
        [-0.1 + drift, 0.056, 0.13],
        0.012,
        plank,
    );
    // A barrel rides low in the water, the surface moves in short crests, and a boat has
    // come to the door for whoever is still inside.
    let ride = 0.004 * b.wave(0.7);
    super::props::barrel_at(b, [-0.15, 0.008 + ride, -0.08]);
    for (n, (x, z)) in [(0.13, -0.1), (-0.05, 0.17), (0.16, 0.02)]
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
    super::set(
        b,
        "prop_rowboat",
        [0.02, 0.04 + ride, d / 2.0 + 0.06],
        0.25,
        1.0,
    );
}

fn ash_house(b: &mut Builder) {
    let (ash, ash_dark) = (b.color("ash_mid"), b.color("ash_dark"));
    b.prism([0.0; 3], 0.2, 0.012, 10, ash_dark, ash, 0.1);
    house(b, [0.0; 3], "plaster_shadow", "ash_mid", "ash_dark");
    // Drifts against the walls, deeper on the side the wind left them; they build up through
    // the loop as the ash keeps falling.
    let fall = 1.0 + 0.25 * b.phase();
    b.block(
        [-0.13, 0.0, 0.03],
        0.2,
        [0.07, 0.045 * fall, 0.12],
        ash,
        Some(ash),
    );
    b.block(
        [0.06, 0.0, 0.1],
        -0.3,
        [0.1, 0.03 * fall, 0.05],
        ash,
        Some(ash),
    );
    b.cone([0.12, 0.0, -0.06], 0.045, 0.05 * fall, 6, ash_dark, 0.3);
}

/// A mouth of the volcano: a ragged cone open at the top, with the melt in it and running down
/// three gullies while it erupts. The same cone goes cold and black under its own ash.
fn vent(b: &mut Builder, hot: bool) {
    const SIDES: usize = 16;
    // How wide and how high the cone is, from the foot to the rim and down to the pool.
    const RINGS: [(f32, f32); 6] = [
        (0.27, 0.0),
        (0.2, 0.052),
        (0.145, 0.118),
        (0.1, 0.182),
        (0.078, 0.186),
        (0.05, 0.146),
    ];
    // The gullies: the widest at the front, where the lava reaches the ground.
    const GULLIES: [usize; 3] = [4, 9, 14];
    let (dark, mid, crust, ash) = (
        b.color("rock_dark"),
        b.color("ash_mid"),
        b.color("ash_dark"),
        b.color("rock_mid"),
    );
    let (lava, heart, cooled) = (
        b.color(if hot { "lava_hot" } else { "soft_black" }),
        b.color(if hot { "pale_gold" } else { "soft_black" }),
        b.color(if hot { "lava_dark" } else { "ash_dark" }),
    );
    // The rock is rough: each corner of the cone sits a little off its ring, always the same.
    let rough = |ring: usize, side: usize| {
        let h = (ring * 31 + (side % SIDES) * 17 + 5) as u32;
        let h = h.wrapping_mul(0x9e37_79b1);
        (h ^ (h >> 13)) % 101
    };
    let corner = |ring: usize, side: usize| {
        let (r, y) = RINGS[ring];
        let a = side as f32 * std::f32::consts::TAU / SIDES as f32;
        let off = rough(ring, side) as f32 / 50.0 - 1.0;
        let (r, y) = match ring {
            0 => (r * (1.0 + 0.07 * off), 0.0),
            5 => (r, y),
            _ => (r * (1.0 + 0.08 * off), y + 0.013 * off),
        };
        [r * a.cos(), y, r * a.sin()]
    };
    let middle = |ring: usize| [0.0, RINGS[ring].1 - 0.06, 0.0];
    for ring in 0..RINGS.len() - 1 {
        for side in 0..SIDES {
            let quad = [
                corner(ring, side),
                corner(ring, side + 1),
                corner(ring + 1, side + 1),
                corner(ring + 1, side),
            ];
            let color = match (ring, rough(ring + 7, side)) {
                (4, _) => cooled,
                (3, _) if hot => cooled,
                // Its own ash lies on the shoulders.
                (2 | 3, 0..=45) => ash,
                (_, 0..=38) => mid,
                (_, 39..=62) => crust,
                _ => dark,
            };
            // The inside of the crater looks in, the rest out.
            let within = if ring == 4 {
                [quad[0][0] * 1.6, 0.1, quad[0][2] * 1.6]
            } else {
                middle(ring)
            };
            b.face(&quad[..3], color, within);
            b.face(&[quad[0], quad[2], quad[3]], color, within);
        }
    }
    let pool: Vec<Point> = (0..SIDES).map(|side| corner(5, side)).collect();
    b.face(&pool, lava, [0.0; 3]);
    let core: Vec<Point> = pool
        .iter()
        .map(|p| [p[0] * 0.55, p[1] + 0.002, p[2] * 0.55])
        .collect();
    b.face(&core, heart, [0.0; 3]);
    // The lava runs down in lengths that follow one another: the bright ones move down the slope.
    let beat = (b.phase() * 6.0) as usize;
    for (n, side) in GULLIES.into_iter().enumerate() {
        // The side ones stop halfway.
        let last = if n == 0 { 0 } else { 1 };
        let across = |ring: usize, t: f32| {
            let (p, q) = (corner(ring, side), corner(ring, side + 1));
            [0, 1, 2].map(|k| p[k] + (q[k] - p[k]) * t)
        };
        let mut length = 0;
        for ring in (last..3).rev() {
            for part in 0..3 {
                let (t0, t1) = (part as f32 / 3.0, (part + 1) as f32 / 3.0);
                let at = |across_at: f32, down: f32| {
                    let (top, foot) = (across(ring + 1, across_at), across(ring, across_at));
                    let p = [0, 1, 2].map(|k| top[k] + (foot[k] - top[k]) * down);
                    let out = 1.0 + 0.012 / p[0].hypot(p[2]).max(0.05);
                    [p[0] * out, p[1] + 0.006, p[2] * out]
                };
                let color = match (length + 6 - beat) % 3 {
                    0 => heart,
                    1 => lava,
                    _ if hot => lava,
                    _ => cooled,
                };
                let quad = [at(0.18, t0), at(0.82, t0), at(0.82, t1), at(0.18, t1)];
                b.face(&quad, color, middle(ring));
                let edge = [at(0.02, t0), at(0.18, t0), at(0.18, t1), at(0.02, t1)];
                b.face(&edge, cooled, middle(ring));
                let edge = [at(0.82, t0), at(0.98, t0), at(0.98, t1), at(0.82, t1)];
                b.face(&edge, cooled, middle(ring));
                length += 1;
            }
        }
    }
    // Where the front one reaches the ground it spreads, and creeps on and back with the surge.
    let a = (GULLIES[0] as f32 + 0.5) * std::f32::consts::TAU / SIDES as f32;
    let creep = 0.33 + 0.012 * b.wave(0.0);
    for (reach, wide, tall, color) in [
        (creep, 0.115, 0.012, cooled),
        (creep - 0.022, 0.075, 0.017, lava),
        (creep - 0.045, 0.036, 0.021, heart),
    ] {
        let (from, to) = (0.24, reach);
        let (s, c) = a.sin_cos();
        let middle = (from + to) / 2.0;
        let turn = std::f32::consts::FRAC_PI_2 - a;
        let size = [wide, tall, to - from];
        b.block([middle * c, 0.0, middle * s], turn, size, color, None);
    }
    if !hot {
        smoke(b, [0.0, 0.15, 0.0], 4, 0.4);
        return;
    }
    flame(b, [0.02, 0.15, -0.01], 0.9, 0.2);
    flame(b, [-0.025, 0.15, 0.015], 0.7, 0.6);
    // It throws gobs of melt that rise and fall back, and smokes.
    for (n, (x, z)) in [(-0.03, 0.02), (0.04, -0.03), (0.0, 0.05), (-0.04, -0.04)]
        .into_iter()
        .enumerate()
    {
        let up = b.wave(n as f32 * 0.27).max(0.0);
        let at = [x * (1.0 + 1.6 * up), 0.16 + 0.12 * up, z * (1.0 + 1.6 * up)];
        b.block(at, n as f32, [0.013, 0.013, 0.013], lava, Some(heart));
    }
    smoke(b, [-0.02, 0.19, -0.02], 3, 0.6);
}

/// The dust that rises round a house when a storey is set on it: a ring of low billows that
/// swells, spreads and is gone.
fn dust_ring(b: &mut Builder) {
    let tones = ["dust", "parchment", "bone"].map(|name| crate::surface::airy(b.color(name)));
    // At rest it is seen half way.
    let u = if b.step.is_some() { b.phase() } else { 0.5 };
    let size = (u * std::f32::consts::PI).sin();
    for n in 0..9 {
        let a = n as f32 * std::f32::consts::TAU / 9.0;
        let uneven = 0.8 + 0.4 * (n as f32 * 2.4).sin().abs();
        let r = (0.004 + 0.03 * size * uneven).max(0.004);
        let out = 0.10 + 0.07 * u;
        billow(
            b,
            [
                out * a.cos(),
                r * 0.88 + 0.03 * u * (n % 2) as f32,
                out * a.sin(),
            ],
            r,
            a + u,
            tones,
        );
    }
}

fn smoke_column(b: &mut Builder) {
    let scorch = b.color("soft_black");
    b.prism([0.0; 3], 0.05, 0.006, 8, scorch, scorch, 0.0);
    flame(b, [0.0, 0.006, 0.0], 0.7, 0.0);
    smoke(b, [0.0, 0.05, 0.0], 7, 1.2);
}

/// A square of tilled ground the size of a field plot.
fn plot(b: &mut Builder, soil: &str, lid: &str) -> f32 {
    let (soil, lid) = (b.color(soil), b.color(lid));
    b.block([0.0; 3], 0.0, [0.3, 0.014, 0.22], soil, Some(lid));
    0.014
}

fn drought_field(b: &mut Builder) {
    let top = plot(b, "soil_mid", "soil_light");
    // Cracks open in the dry ground and what is left of the crop bends in the hot wind.
    let crack = b.color("soil_dark");
    let cracks = [
        ([-0.13, -0.08], [-0.03, -0.01]),
        ([-0.03, -0.01], [0.02, -0.09]),
        ([-0.03, -0.01], [-0.06, 0.09]),
        ([0.02, -0.09], [0.13, -0.05]),
        ([0.04, 0.02], [0.13, 0.08]),
        ([0.04, 0.02], [-0.03, -0.01]),
    ];
    let y = top + 0.001;
    for (from, to) in cracks {
        b.beam([from[0], y, from[1]], [to[0], y, to[1]], 0.008, crack);
    }
    let straw = b.color("thatch_dark");
    for (x, z) in [(-0.1, 0.04), (0.08, -0.02), (0.0, 0.07), (0.1, 0.06)] {
        let sway = 0.006 * b.wave(x * 3.0);
        let knee = [x + 0.012 + sway, top + 0.035, z];
        b.beam([x, top, z], knee, 0.006, straw);
        b.beam(
            knee,
            [x + 0.035 + sway * 2.0, top + 0.028, z + 0.01],
            0.006,
            straw,
        );
    }
    // The skull of a beast that died of thirst, a bush gone to twigs, and dust lifting in a
    // hot wind.
    let (bone, twig, dust) = (b.color("bone"), b.color("wood_mid"), b.color("dust"));
    b.block(
        [0.1, top, -0.07],
        0.5,
        [0.02, 0.014, 0.024],
        bone,
        Some(bone),
    );
    for side in [-1.0, 1.0] {
        b.beam(
            [0.1 + side * 0.008, top + 0.012, -0.074],
            [0.1 + side * 0.026, top + 0.024, -0.082],
            0.004,
            bone,
        );
    }
    for k in 0..5 {
        let a = 0.4 + k as f32 * 1.26;
        b.beam(
            [-0.11, top, -0.06],
            [-0.11 + 0.024 * a.cos(), top + 0.03, -0.06 + 0.024 * a.sin()],
            0.003,
            twig,
        );
    }
    let blow = b.phase();
    for n in 0..3 {
        let x = -0.14 + 0.28 * ((blow + n as f32 / 3.0) % 1.0);
        b.block(
            [x, top + 0.004 + 0.004 * n as f32, 0.02 + 0.03 * n as f32],
            0.0,
            [0.03, 0.002, 0.008],
            dust,
            Some(dust),
        );
    }
}

fn blight_field(b: &mut Builder) {
    let top = plot(b, "soil_dark", "soil_mid");
    // Rows of grain: sound on the left, and the blight eating its way across from the right.
    // Through the loop it takes two more columns, then the loop starts again.
    let (green, gold, sick, dead) = (
        b.color("grass_light"),
        b.color("pale_gold"),
        b.color("berry"),
        b.color("ash_dark"),
    );
    let spread = (b.phase() * 3.0) as usize;
    for row in 0..4 {
        let z = -0.075 + row as f32 * 0.05;
        for column in 0..7 {
            let x = -0.12 + column as f32 * 0.04;
            let reached = column + row / 2 + spread;
            let (stalk, ear, height) = if reached >= 6 {
                (dead, dead, 0.03)
            } else if reached >= 4 {
                (dead, sick, 0.045)
            } else {
                (green, gold, 0.06)
            };
            b.beam([x, top, z], [x, top + height, z], 0.008, stalk);
            b.cone([x, top + height, z], 0.01, 0.022, 4, ear, 0.5);
        }
    }
}

/// A pennant or banner on a pole at `foot`: `shape` is its outline at rest and the free edge
/// (the points to the right of the pole) lifts and falls in the wind.
fn flag(b: &mut Builder, foot: Point, shape: &[(f32, f32)], color: &str, beat: f32) {
    let frame = Frame::at(foot, 1.0, 0.0, 0.0);
    let fly = 0.012 * b.wave(beat);
    let flying: Vec<(f32, f32)> = shape
        .iter()
        .map(|&(x, y)| (x, if x > 0.02 { y + fly } else { y }))
        .collect();
    let color = b.color(color);
    extrude(b, &frame, &flying, -0.003, 0.003, color);
}

pub(super) fn quarantine(b: &mut Builder, color: &str) {
    // A sick-tent set apart from the town, a warning flag and a rope that keeps people away.
    let (cloth, shade, pole) = (
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("wood_dark"),
    );
    let size = [0.2, 0.03, 0.16];
    b.block([0.0; 3], 0.0, size, shade, None);
    b.gable([0.0; 3], 0.0, size, 0.1, cloth, shade);
    let dark = b.color("soft_black");
    let door = [[-0.03, 0.0, 0.084], [0.03, 0.0, 0.084], [0.0, 0.075, 0.084]];
    b.face(&door, dark, [0.0; 3]);
    b.beam([0.15, 0.0, 0.1], [0.15, 0.2, 0.1], 0.01, pole);
    let pennant = [(0.005, 0.14), (0.07, 0.155), (0.005, 0.195)];
    flag(b, [0.15, 0.0, 0.1], &pennant, color, 0.0);
    let rope = b.color("thatch_dark");
    let posts = [[-0.16, 0.13], [0.0, 0.16], [0.15, 0.1]];
    for post in posts {
        b.beam(
            [post[0], 0.0, post[1]],
            [post[0], 0.05, post[1]],
            0.01,
            pole,
        );
    }
    for pair in posts.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        b.beam(
            [from[0], 0.042, from[1]],
            [to[0], 0.042, to[1]],
            0.005,
            rope,
        );
    }
}

fn pyre(b: &mut Builder) {
    // Logs stacked crosswise, the dead in a shroud on top, and the first flames.
    let (log, log_dark, shroud) = (b.color("wood_mid"), b.color("wood_dark"), b.color("bone"));
    for layer in 0..3 {
        let y = 0.011 + layer as f32 * 0.022;
        for n in 0..3 {
            let offset = -0.035 + n as f32 * 0.035;
            if layer % 2 == 0 {
                b.beam([-0.075, y, offset], [0.075, y, offset], 0.02, log);
            } else {
                let x = offset * 1.6;
                b.beam([x, y, -0.05], [x, y, 0.05], 0.02, log_dark);
            }
        }
    }
    b.block(
        [0.0, 0.066, 0.0],
        0.0,
        [0.1, 0.018, 0.035],
        shroud,
        Some(shroud),
    );
    b.block(
        [0.058, 0.066, 0.0],
        0.0,
        [0.022, 0.024, 0.03],
        shroud,
        Some(shroud),
    );
    flame(b, [-0.07, 0.0, 0.055], 0.7, 0.0);
    flame(b, [0.07, 0.0, -0.05], 0.6, 0.45);
    // Flowers and a wreath laid on the shroud, fire taking at the other corners out of step
    // with the first, and the smoke going up.
    let (leaf, red, gold) = (b.color("leaf_mid"), b.color("berry"), b.color("pale_gold"));
    for n in 0..6 {
        let a = n as f32 * std::f32::consts::TAU / 6.0;
        let color = if n % 2 == 0 { leaf } else { red };
        b.cone(
            [-0.012 + 0.012 * a.cos(), 0.084, 0.012 * a.sin()],
            0.0055,
            0.005,
            5,
            color,
            a,
        );
    }
    for (x, z, color) in [(0.03, 0.006, gold), (-0.04, -0.008, red)] {
        b.cone([x, 0.084, z], 0.005, 0.006, 5, color, x * 40.0);
    }
    flame(b, [0.072, 0.0, 0.052], 0.55, 0.7);
    flame(b, [-0.068, 0.0, -0.052], 0.5, 0.25);
    smoke(b, [0.0, 0.09, 0.0], 3, 0.5);
}

fn barricade(b: &mut Builder) {
    // A street closed by a rebellion: an overturned cart, crates, sharpened stakes and a banner.
    let (plank, dark, crate_wood) = (
        b.color("wood_mid"),
        b.color("wood_dark"),
        b.color("wood_light"),
    );
    b.block([-0.02, 0.0, 0.0], 0.1, [0.2, 0.07, 0.03], plank, Some(dark));
    b.prism([-0.1, 0.03, 0.03], 0.035, 0.012, 8, dark, plank, 0.0);
    let size = [0.045, 0.045, 0.045];
    b.block([0.11, 0.0, 0.01], -0.3, size, crate_wood, Some(crate_wood));
    let size = [0.035, 0.035, 0.035];
    b.block([0.1, 0.045, 0.0], 0.4, size, crate_wood, Some(plank));
    b.prism([-0.14, 0.0, -0.01], 0.022, 0.05, 8, plank, crate_wood, 0.0);
    for n in 0..4 {
        let x = -0.09 + n as f32 * 0.055;
        b.beam([x, 0.0, -0.01], [x + 0.01, 0.1, 0.07], 0.01, dark);
    }
    b.beam([0.03, 0.0, -0.02], [0.03, 0.19, -0.02], 0.009, dark);
    let cloth = [(0.005, 0.12), (0.075, 0.13), (0.075, 0.18), (0.005, 0.185)];
    flag(b, [0.03, 0.0, -0.02], &cloth, "cloth_madder", 0.3);
    // Paving stones torn up to throw, a pitchfork ready to hand, and a fire in the barrel to
    // see the night through.
    let (stone, light) = (b.color("rock_mid"), b.color("rock_light"));
    for (x, z, turn) in [
        (0.02, 0.07, 0.2),
        (0.05, 0.08, 1.0),
        (0.035, 0.095, 0.6),
        (-0.04, 0.09, 1.4),
    ] {
        b.block([x, 0.0, z], turn, [0.016, 0.01, 0.014], stone, Some(light));
    }
    super::tools::pitchfork(
        b,
        &super::Frame::at([0.17, 0.0, 0.03], super::tools::U, 0.18, 0.7),
    );
    flame(b, [-0.14, 0.05, -0.01], 0.45, 0.1);
}

fn war_camp(b: &mut Builder) {
    // A town's levy in the field: a tent, the town's banner and the spears stacked ready.
    let (cloth, shade) = (b.color("cloth_slate_light"), b.color("cloth_slate_dark"));
    let size = [0.18, 0.02, 0.2];
    b.block([-0.05, 0.0, 0.0], 0.0, size, shade, None);
    b.gable([-0.05, 0.0, 0.0], 0.0, size, 0.12, cloth, shade);
    let dark = b.color("soft_black");
    let door = [
        [-0.085, 0.0, 0.104],
        [-0.015, 0.0, 0.104],
        [-0.05, 0.09, 0.104],
    ];
    b.face(&door, dark, [-0.05, 0.0, 0.0]);
    let pole = b.color("wood_dark");
    let foot = [0.11, 0.0, -0.06];
    b.beam(foot, [0.11, 0.26, -0.06], 0.011, pole);
    let banner = [(0.006, 0.16), (0.085, 0.175), (0.085, 0.25), (0.006, 0.25)];
    flag(b, foot, &banner, "cloth_madder", 0.6);
    let trim = [(0.006, 0.25), (0.085, 0.25), (0.085, 0.258), (0.006, 0.258)];
    flag(b, foot, &trim, "pale_gold", 0.6);
    // Three spears leaning together, and the cooking fire.
    let (shaft, steel) = (b.color("wood_mid"), b.color("rock_light"));
    let top = [0.12, 0.1, 0.08];
    for (x, z) in [(0.09, 0.05), (0.15, 0.06), (0.12, 0.12)] {
        b.beam([x, 0.0, z], top, 0.007, shaft);
    }
    b.cone(top, 0.01, 0.025, 4, steel, 0.0);
    let stone = b.color("rock_mid");
    b.prism([0.02, 0.0, 0.14], 0.022, 0.008, 6, stone, dark, 0.0);
    flame(b, [0.02, 0.008, 0.14], 0.5, 0.15);
}

/// One of the dead of a disaster, before the burial: wrapped in a sheet on a bier of two
/// poles, flowers laid on the breast and a candle burning at the head.
fn shroud(b: &mut Builder) {
    let (pole, sheet, fold, red, gold, wax, flame_color) = (
        b.color("wood_dark"),
        b.color("bone"),
        b.color("plaster_shadow"),
        b.color("berry"),
        b.color("pale_gold"),
        b.color("aged_paper"),
        b.color("lava_hot"),
    );
    for z in [-0.016, 0.016] {
        b.beam([-0.07, 0.012, z], [0.07, 0.012, z], 0.006, pole);
    }
    for x in [-0.05, 0.05] {
        b.beam([x, 0.0, -0.016], [x, 0.012, -0.016], 0.006, pole);
        b.beam([x, 0.0, 0.016], [x, 0.012, 0.016], 0.006, pole);
    }
    b.soft(
        [0.0, 0.014, 0.0],
        0.0,
        [0.1, 0.016, 0.03],
        0.005,
        fold,
        sheet,
    );
    b.soft(
        [0.036, 0.016, 0.0],
        0.0,
        [0.024, 0.02, 0.026],
        0.005,
        fold,
        sheet,
    );
    b.soft(
        [-0.042, 0.016, 0.0],
        0.0,
        [0.014, 0.018, 0.022],
        0.004,
        fold,
        sheet,
    );
    b.beam([0.018, 0.0305, -0.014], [0.018, 0.0305, 0.014], 0.003, fold);
    for (x, z, color) in [
        (0.002, 0.004, red),
        (-0.008, -0.004, gold),
        (-0.014, 0.006, red),
    ] {
        b.cone([x, 0.03, z], 0.005, 0.005, 5, color, x * 60.0);
    }
    b.beam([0.085, 0.0, 0.0], [0.085, 0.02, 0.0], 0.005, wax);
    let lit = 0.0012 * b.wave(0.0);
    b.cone([0.085 + lit, 0.02, 0.0], 0.0028, 0.009, 4, flame_color, 0.3);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::Palette;

    #[test]
    fn smoke_climbs_without_a_seam_and_thins_away_at_the_top() {
        let palette = Palette::load().unwrap();
        let at = |step| {
            let mut b = Builder::new(&palette);
            b.step = Some(step);
            smoke(&mut b, [0.0; 3], 6, 1.0);
            b.mesh
        };
        // The widest the column is at each height, over the whole loop.
        let width = |low: f32, high: f32| {
            (0..crate::kit::motion::STEPS)
                .flat_map(|step| at(step).positions)
                .filter(|p| (low..high).contains(&p[1]))
                .fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p[0]), b.max(p[0])))
        };
        let (foot, middle) = (width(0.0, 0.03), width(0.1, 0.16));
        assert!(middle.1 - middle.0 > foot.1 - foot.0, "it swells");
        // Nothing pops: from any drawing to the next, the last one to the first included, the
        // top moves less than a billow.
        let top = |step| crate::kit::bounds(&at(step)).1[1];
        for step in 0..crate::kit::motion::STEPS {
            let next = (step + 1) % crate::kit::motion::STEPS;
            assert!((top(next) - top(step)).abs() < 0.02, "it jumps at {step}");
        }
        // A kitchen's is lighter to draw than a burning house's.
        let mut b = Builder::new(&palette);
        hearth_smoke(&mut b, [0.0; 3], 6, 1.0);
        assert!(b.mesh.positions.len() * 2 < at(0).positions.len());
    }
}
