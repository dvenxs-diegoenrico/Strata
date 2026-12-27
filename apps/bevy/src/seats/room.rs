//! A room with its near wall left out, as each era builds it: logs, timber and plaster, brick and
//! paper, plain plaster, glass, white modules and a wall that grows.
use crate::kit::buildings::{cylinder, front, slab};
use crate::kit::shapes::ball;
use crate::scenery::{Builder, Point};

type Color = [f32; 4];

/// What the room is for: it gives its size and its windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Use {
    Home,
    /// Where a trade works, learns or heals.
    Shop,
    /// High and long, with tall windows.
    Chapel,
    /// Where the town is ruled: wide, high and with tall windows.
    Hall,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Room {
    pub look: u8,
    pub usage: Use,
}

/// What an era builds with, by the names of the palette.
struct Fabric {
    wall: &'static str,
    /// The lower part of the wall.
    foot: &'static str,
    beam: &'static str,
    floor: [&'static str; 2],
}

const FABRICS: [Fabric; 7] = [
    Fabric {
        wall: "wood_mid",
        foot: "wood_mid",
        beam: "wood_dark",
        floor: ["soil_light", "soil_mid"],
    },
    Fabric {
        wall: "aged_paper",
        foot: "aged_paper",
        beam: "wood_dark",
        floor: ["wood_light", "wood_mid"],
    },
    Fabric {
        wall: "cloth_moss_light",
        foot: "wood_dark",
        beam: "wood_mid",
        floor: ["wood_mid", "wood_dark"],
    },
    Fabric {
        wall: "parchment",
        foot: "muted_blue",
        beam: "bone",
        floor: ["aged_paper", "rock_light"],
    },
    Fabric {
        wall: "bone",
        foot: "bone",
        beam: "warm_charcoal",
        floor: ["wood_light", "thatch_mid"],
    },
    Fabric {
        wall: "bone",
        foot: "plaster_shadow",
        beam: "cloth_slate_light",
        floor: ["rock_light", "plaster_shadow"],
    },
    Fabric {
        wall: "bone",
        foot: "wood_light",
        beam: "wood_light",
        floor: ["wood_light", "sand_light"],
    },
];

impl Room {
    /// Half its width, its depth to the back wall and the height of its walls.
    pub fn size(&self) -> [f32; 3] {
        match self.usage {
            Use::Home => [0.23, 0.15, 0.135],
            Use::Shop => [0.25, 0.16, 0.14],
            Use::Chapel => [0.23, 0.24, 0.21],
            Use::Hall => [0.29, 0.2, 0.17],
        }
    }

    pub(crate) fn draw(&self, b: &mut Builder) {
        let look = usize::from(self.look).min(FABRICS.len() - 1);
        let fabric = &FABRICS[look];
        let [half, deep, high] = self.size();
        let near = 0.17;
        let (wall, foot, beam) = (
            b.color(fabric.wall),
            b.color(fabric.foot),
            b.color(fabric.beam),
        );
        self.floor(b, look, [half, deep, near]);
        // A thick wall behind and one at each side, cut lower towards the near end so that the
        // light and the eye come in.
        let thick = 0.012;
        let window = look >= 4;
        if look == 0 {
            logs(b, [half, deep, high, near], wall, beam);
        } else {
            b.block(
                [0.0, 0.0, -deep - thick / 2.0],
                0.0,
                [half * 2.0 + thick * 2.0, high, thick],
                wall,
                Some(beam),
            );
            for side in [-1.0, 1.0] {
                let x = side * (half + thick / 2.0);
                let mid = (near - 0.05 - deep) / 2.0;
                b.block(
                    [x, 0.0, mid],
                    0.0,
                    [thick, high, near - 0.05 + deep],
                    wall,
                    Some(beam),
                );
                b.block(
                    [x, 0.0, near - 0.025],
                    0.0,
                    [thick, high * 0.35, 0.05],
                    wall,
                    Some(beam),
                );
                // The lower part, in its own color, stands a hair out.
                if fabric.foot != fabric.wall {
                    b.block(
                        [side * (half - 0.001), 0.0, mid],
                        0.0,
                        [0.003, high * 0.36, near - 0.05 + deep],
                        foot,
                        Some(beam),
                    );
                }
            }
            if fabric.foot != fabric.wall {
                b.block(
                    [0.0, 0.0, -deep + 0.001],
                    0.0,
                    [half * 2.0, high * 0.36, 0.003],
                    foot,
                    Some(beam),
                );
            }
        }
        match look {
            1 => timbers(b, [half, deep, high], beam),
            2 => rails(b, [half, deep, high], beam),
            5 => seams(b, [half, deep, high], beam),
            6 => greenery(b, [half, deep, high]),
            _ => {}
        }
        let z = -deep + 0.0035;
        if self.usage == Use::Chapel {
            for x in [-0.15, 0.15] {
                tall_window(b, x, [0.05, 0.075, 0.115], z, self.look);
            }
        } else if self.usage == Use::Hall {
            for x in [-0.235, 0.235] {
                tall_window(b, x, [0.058, 0.052, 0.085], z, self.look);
            }
        } else if window {
            // Wide and low, and the rest of the wall left for shelves and pictures.
            let wide = half * 0.52;
            pane(b, [-half * 0.63, 0.05], [wide, high * 0.5], z, beam);
        } else {
            pane(b, [-half * 0.5, 0.062], [0.066, 0.046], z, beam);
        }
    }

    fn floor(&self, b: &mut Builder, look: usize, [half, deep, near]: [f32; 3]) {
        let tones = FABRICS[look].floor.map(|name| b.color(name));
        let (wide, long) = (half * 2.0 + 0.024, near + deep + 0.012);
        let mid = (near - deep - 0.012) / 2.0;
        // The floor stands on a step, a little over the grass.
        b.block(
            [0.0, -0.03, mid],
            0.0,
            [wide, 0.029, long],
            tones[1],
            Some(tones[1]),
        );
        let boards = match look {
            0 => 0,
            3 | 5 => 6,
            _ => 9,
        };
        if boards == 0 {
            // Beaten earth, and a hide on it.
            b.block(
                [0.0, -0.002, mid],
                0.0,
                [half * 2.0, 0.0025, long - 0.014],
                tones[0],
                Some(tones[0]),
            );
            return;
        }
        let step = (long - 0.012) / boards as f32;
        for n in 0..boards {
            let z = -deep + step * (n as f32 + 0.5);
            if look == 3 || look == 5 {
                // Squares, light and dark in turn.
                let across = 9;
                let side = half * 2.0 / across as f32;
                for k in 0..across {
                    let tone = tones[(n + k) % 2];
                    let x = -half + side * (k as f32 + 0.5);
                    b.block(
                        [x, -0.002, z],
                        0.0,
                        [side * 0.98, 0.0025, step * 0.97],
                        tone,
                        Some(tone),
                    );
                }
            } else {
                // Boards that end at different places.
                let cut = half * (0.7 * ((n * 5 % 7) as f32 / 3.5 - 1.0));
                for (from, to) in [(-half, cut - 0.001), (cut + 0.001, half)] {
                    b.block(
                        [(from + to) / 2.0, -0.002, z],
                        0.0,
                        [to - from, 0.0025, step * 0.95],
                        tones[0],
                        Some(tones[0]),
                    );
                }
            }
        }
    }
}

/// Round logs laid one on another, with the ends showing at the near side.
fn logs(b: &mut Builder, [half, deep, high, near]: [f32; 4], bark: Color, post: Color) {
    let cut = b.color("wood_light");
    let radius = 0.0095;
    let count = (high / (radius * 1.8)) as usize;
    for n in 0..count {
        let y = radius + n as f32 * radius * 1.8;
        cylinder(
            b,
            [-half - 0.02, y, -deep - radius],
            [half + 0.02, y, -deep - radius],
            radius,
            10,
            bark,
            Some(cut),
        );
        // Lower towards the near end: a stair of logs.
        let reach = near - 0.012 * n as f32;
        for side in [-1.0, 1.0] {
            let x = side * (half + radius);
            cylinder(
                b,
                [x, y, -deep - 0.02],
                [x, y, reach.max(-deep + 0.06)],
                radius,
                10,
                bark,
                Some(cut),
            );
        }
    }
    for x in [-half + 0.006, half - 0.006] {
        b.beam(
            [x, 0.0, -deep + 0.006],
            [x, high, -deep + 0.006],
            0.01,
            post,
        );
    }
}

/// Posts, a rail and braces over white plaster.
fn timbers(b: &mut Builder, [half, deep, high]: [f32; 3], beam: Color) {
    let z = -deep + 0.002;
    for x in [-half + 0.006, -0.02, half * 0.5, half - 0.006] {
        b.block([x, 0.0, z], 0.0, [0.011, high, 0.006], beam, None);
    }
    for y in [0.0, high - 0.011] {
        b.block(
            [0.0, y, z],
            0.0,
            [half * 2.0, 0.011, 0.007],
            beam,
            Some(beam),
        );
    }
    slab(
        b,
        [half * 0.5, 0.05, z],
        [half - 0.01, high - 0.01, z],
        [1.0, 0.0, 0.0],
        [0.009, 0.005],
        beam,
    );
}

/// The picture rail and the stripes of the paper.
fn rails(b: &mut Builder, [half, deep, high]: [f32; 3], beam: Color) {
    let stripe = b.color("cloth_moss");
    let mut x = -half + 0.02;
    while x < half {
        front(
            b,
            [x - 0.0035, x + 0.0035],
            [high * 0.37, high - 0.012],
            -deep + 0.0012,
            stripe,
        );
        x += 0.026;
    }
    for y in [high * 0.36, high - 0.012] {
        b.block(
            [0.0, y, -deep + 0.002],
            0.0,
            [half * 2.0, 0.006, 0.008],
            beam,
            Some(beam),
        );
    }
}

/// The joints between white panels, and a line of light along the top.
fn seams(b: &mut Builder, [half, deep, high]: [f32; 3], joint: Color) {
    let light = b.color("water_foam");
    for n in -2_i32..=2 {
        let x = n as f32 * half * 0.4;
        b.block(
            [x, 0.0, -deep + 0.001],
            0.0,
            [0.0024, high, 0.003],
            joint,
            None,
        );
    }
    b.block(
        [0.0, high - 0.01, -deep + 0.003],
        0.0,
        [half * 1.96, 0.004, 0.006],
        light,
        Some(light),
    );
}

/// Shelves of plants on the wall.
fn greenery(b: &mut Builder, [half, deep, high]: [f32; 3]) {
    let (trough, leaves) = (
        b.color("wood_light"),
        ["leaf_mid", "leaf_light", "leaf_dark"].map(|name| b.color(name)),
    );
    for (row, y) in [high * 0.78, high * 0.28].into_iter().enumerate() {
        for side in [-1.0_f32, 1.0] {
            let mid = side * half * 0.82;
            b.block(
                [mid, y, -deep + 0.007],
                0.0,
                [half * 0.3, 0.008, 0.013],
                trough,
                Some(trough),
            );
            for k in 0..5 {
                let x = mid + (k as f32 - 2.0) * 0.013;
                let size = 0.0075 + 0.002 * ((k + row) % 3) as f32;
                let leaf = leaves[(k + row) % 3];
                ball(
                    b,
                    [x, y + 0.012, -deep + 0.009],
                    [size, size * 1.1, size * 0.8],
                    0.0,
                    [leaves[2], leaf, leaves[1]],
                );
            }
        }
    }
}

/// A window in the back wall: `at` is the middle of its sill, `size` its width and height.
fn pane(b: &mut Builder, at: [f32; 2], size: [f32; 2], z: f32, frame: Color) {
    let (glass, low, sill) = (
        b.color("window_glass"),
        b.color("window_glass_lo"),
        b.color("wood_light"),
    );
    let ([x, y], [w, h]) = (at, size);
    let rim = 0.005;
    b.block(
        [x, y - rim, z - 0.001],
        0.0,
        [w + rim * 2.0, h + rim * 2.0, 0.003],
        frame,
        Some(frame),
    );
    front(b, [x - w / 2.0, x + w / 2.0], [y, y + h], z + 0.0012, low);
    front(
        b,
        [x - w / 2.0, x + w / 2.0],
        [y + h * 0.42, y + h],
        z + 0.0018,
        glass,
    );
    let bars = ((w / 0.045) as i32).max(1);
    for n in 0..=bars {
        let at = x - w / 2.0 + w * n as f32 / bars as f32;
        b.block([at, y, z + 0.002], 0.0, [0.0035, h, 0.003], frame, None);
    }
    b.block(
        [x, y + h * 0.5, z + 0.002],
        0.0,
        [w, 0.0035, 0.003],
        frame,
        None,
    );
    b.block(
        [x, y - rim - 0.004, z + 0.004],
        0.0,
        [w + 0.022, 0.005, 0.014],
        sill,
        Some(sill),
    );
}

/// A tall window of colored glass with a pointed head. `size` is its sill, width and height.
fn tall_window(b: &mut Builder, x: f32, [sill, wide, high]: [f32; 3], z: f32, look: u8) {
    let stone = b.color(if look == 0 { "wood_dark" } else { "rock_light" });
    let glass = [
        "cloth_indigo_light",
        "pale_gold",
        "cloth_madder_light",
        "window_glass",
    ]
    .map(|name| b.color(name));
    let half = wide / 2.0;
    let arch = |grow: f32, z: f32| -> Vec<Point> {
        let (w, top) = (half + grow, sill + high + grow);
        vec![
            [x - w, sill - grow, z],
            [x + w, sill - grow, z],
            [x + w, top - w * 1.1, z],
            [x + w * 0.62, top - w * 0.42, z],
            [x, top, z],
            [x - w * 0.62, top - w * 0.42, z],
            [x - w, top - w * 1.1, z],
        ]
    };
    let behind = [x, sill + high / 2.0, z - 1.0];
    b.face(&arch(0.007, z), stone, behind);
    b.face(&arch(0.0, z + 0.0012), glass[3], behind);
    // The colors, in lozenges.
    for row in 0..4 {
        for column in 0..3 {
            let (cx, cy) = (
                x + (column as f32 - 1.0) * wide * 0.3,
                sill + high * (0.12 + 0.19 * row as f32),
            );
            let (w, h) = (wide * 0.13, high * 0.085);
            b.face(
                &[
                    [cx - w, cy, z + 0.002],
                    [cx, cy - h, z + 0.002],
                    [cx + w, cy, z + 0.002],
                    [cx, cy + h, z + 0.002],
                ],
                glass[(row + column) % 3],
                behind,
            );
        }
    }
    b.block(
        [x, sill, z + 0.0022],
        0.0,
        [0.003, high * 0.82, 0.002],
        stone,
        None,
    );
}
