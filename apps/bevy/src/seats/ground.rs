//! The ground a scene outdoors stands on: a round piece of land out at sea, level where the
//! scene is and rolling away behind it, with a shore. What is trodden shows as bare earth.
use std::f32::consts::TAU;

use crate::kit::buildings::Drum;
use crate::scenery::{Builder, Point};
use crate::seasons::Season;

/// What kind of place it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ground {
    /// Grass with trodden earth in the middle: a door, a yard.
    Yard,
    /// Paved, in the squares of a town.
    Plaza,
    /// Ploughed in rows.
    Field,
    /// Sand down to the water, which is on the near side.
    Shore,
    /// Grass and nothing else.
    Meadow,
}

/// How far the land reaches, in units of the kit (a person is 0.075 tall).
pub const REACH: f32 = 2.6;
/// How far the ground is level.
pub const LEVEL: f32 = 0.62;
const AROUND: usize = 112;
const RINGS: usize = 46;

/// An even scatter from 0 to 1 for a place on the ground.
fn chance(a: usize, b: usize) -> f32 {
    (crate::relief::scatter(a * 131 + b * 7 + 11) % 1000) as f32 / 1000.0
}

impl Ground {
    /// How far the land reaches in this direction: an uneven coast.
    fn coast(self, a: f32) -> f32 {
        let wave = (a * 3.0 + 0.7).sin() * 0.05 + (a * 5.0).sin() * 0.03 + (a * 9.0).sin() * 0.015;
        let near = if self == Ground::Shore {
            // The sea comes in close in front.
            1.0 - 0.86 * a.cos().max(0.0).powi(2).min(1.0)
        } else {
            1.0
        };
        REACH * (1.0 + wave) * near.max(0.16)
    }

    /// How high the land is at a place. Hills only behind, so nothing hides the scene.
    pub fn height(self, x: f32, z: f32) -> f32 {
        let far = (x * x + z * z).sqrt();
        let coast = self.coast(x.atan2(z));
        let past = ((far - LEVEL) / 0.9).clamp(0.0, 1.0);
        let behind = ((0.35 - z) / 1.2).clamp(0.0, 1.0);
        let roll = 0.5 + 0.5 * ((x * 2.3 + 0.6).sin() * (z * 1.9 - 0.4).cos());
        let hill = past * past * behind * (0.05 + 0.2 * roll);
        // It comes down to the water in the last stretch.
        let edge = ((coast - far) / 0.22).clamp(0.0, 1.0);
        hill * edge - 0.09 * (1.0 - edge) * (1.0 - edge)
    }

    pub(crate) fn draw(self, b: &mut Builder, season: Season) {
        let grass = match season {
            Season::Spring => ["grass_mid", "grass_light", "grass_mid"],
            Season::Summer => ["grass_mid", "grass_mid", "grass_light"],
            Season::Harvest => ["grass_light", "thatch_mid", "grass_mid"],
            Season::Winter => ["grass_dark", "grass_mid", "grass_dark"],
        }
        .map(|name| b.color(name));
        let (sand, wet, earth, trodden) = (
            b.color("sand_mid"),
            b.color("sand_dark"),
            b.color("soil_light"),
            b.color("soil_mid"),
        );
        let point = |ring: usize, k: usize| -> (Point, Point) {
            let a = k as f32 * TAU / AROUND as f32;
            // Rings are close together where the scene is.
            let part = ring as f32 / RINGS as f32;
            let far = self.coast(a) * (0.3 * part + 0.7 * part * part);
            let (x, z) = (far * a.sin(), far * a.cos());
            const D: f32 = 0.02;
            let slope = |dx: f32, dz: f32| {
                (self.height(x + dx, z + dz) - self.height(x - dx, z - dz)) / (2.0 * D)
            };
            (
                [x, self.height(x, z), z],
                [-slope(D, 0.0), 1.0, -slope(0.0, D)],
            )
        };
        for ring in 0..RINGS {
            for k in 0..AROUND {
                let corners = [
                    point(ring, k),
                    point(ring, k + 1),
                    point(ring + 1, k + 1),
                    point(ring + 1, k),
                ];
                let mid = corners.iter().fold([0.0_f32; 3], |sum, (p, _)| {
                    std::array::from_fn(|i| sum[i] + p[i] / 4.0)
                });
                let far = (mid[0] * mid[0] + mid[2] * mid[2]).sqrt();
                let coast = self.coast(mid[0].atan2(mid[2]));
                // The shade of the grass changes in wide drifts, never cell by cell.
                // and their borders fray.
                let fray = 0.9 * (chance(ring, k) - 0.5);
                let drift =
                    (mid[0] * 4.1 + 0.2).sin() + (mid[2] * 3.7 + mid[0] * 1.9 - 1.6).sin() + fray;
                let turf = grass[if drift > 1.25 {
                    1
                } else if drift < -1.0 {
                    2
                } else {
                    0
                }];
                let bare =
                    0.34 + 0.05 * (mid[0].atan2(mid[2]) * 4.0).sin() + 0.05 * chance(k, ring);
                let color = if coast - far < 0.09 {
                    wet
                } else if coast - far < 0.2 || (self == Ground::Shore && mid[2] > -0.12) {
                    sand
                } else {
                    match self {
                        Ground::Yard if far < bare => earth,
                        Ground::Plaza if far < LEVEL * 0.86 => trodden,
                        Ground::Field if far < LEVEL * 0.9 => trodden,
                        _ => turf,
                    }
                };
                let under = [mid[0], mid[1] - 1.0, mid[2]];
                if ring == 0 {
                    b.curved(&[corners[0], corners[2], corners[3]], color, under);
                } else {
                    b.curved(&corners, color, under);
                }
            }
        }
        match self {
            Ground::Plaza => paving(b),
            Ground::Field => furrows(b, season),
            Ground::Yard => pebbles(b),
            _ => {}
        }
        self.tufts(b, season);
    }

    /// Blades of grass here and there, and a few flowers while it is warm.
    fn tufts(self, b: &mut Builder, season: Season) {
        let blades = match season {
            Season::Harvest => ["thatch_mid", "grass_light"],
            Season::Winter => ["grass_dark", "thatch_dark"],
            _ => ["grass_dark", "leaf_light"],
        }
        .map(|name| b.color(name));
        let petals = [
            "bone",
            "pale_gold",
            "cloth_madder_light",
            "cloth_indigo_light",
        ]
        .map(|name| b.color(name));
        // What is trodden, paved or ploughed has none.
        let bare = match self {
            Ground::Meadow => 0.0,
            Ground::Yard => 0.42,
            Ground::Plaza => 0.54,
            Ground::Field => 0.6,
            Ground::Shore => 0.1,
        };
        for n in 0..420 {
            let (a, far) = (chance(n, 1) * TAU, 1.5 * chance(n, 2).sqrt());
            let (x, z) = (far * a.sin(), far * a.cos());
            if far < bare || self.coast(a) - far < 0.24 || (self == Ground::Shore && z > -0.16) {
                continue;
            }
            let foot = [x, self.height(x, z) - 0.001, z];
            let size = 0.008 + 0.009 * chance(n, 4);
            let tone = blades[usize::from(chance(n, 5) > 0.6)];
            for k in 0..4 {
                let turn = k as f32 * 1.7 + chance(n, 6) * TAU;
                let lean = size * 0.55;
                let top = [
                    foot[0] + lean * turn.sin(),
                    foot[1] + size * (0.75 + 0.1 * k as f32),
                    foot[2] + lean * turn.cos(),
                ];
                b.beam(
                    [foot[0] + lean * 0.2 * turn.sin(), foot[1], foot[2]],
                    top,
                    0.0016,
                    tone,
                );
            }
            if n % 6 == 0 && matches!(season, Season::Spring | Season::Summer) {
                let head = [foot[0], foot[1] + size * 1.25, foot[2]];
                b.beam(foot, head, 0.0012, blades[0]);
                let tone = petals[n / 6 % petals.len()];
                crate::kit::shapes::ball(b, head, [0.0034, 0.0026, 0.0034], 0.0, [tone; 3]);
            }
        }
    }
}

/// Flat stones laid close, a few of them worn or missing.
fn paving(b: &mut Builder) {
    let tones = ["rock_light", "road_light", "rock_mid"].map(|name| b.color(name));
    const SIDE: f32 = 0.062;
    for row in -9_i32..=9 {
        for column in -9_i32..=9 {
            let shift = if row % 2 == 0 { 0.0 } else { SIDE / 2.0 };
            let (x, z) = (column as f32 * SIDE + shift, row as f32 * SIDE * 0.8);
            let luck = chance((row + 40) as usize, (column + 40) as usize);
            if x * x + z * z > 0.25 || luck > 0.95 {
                continue;
            }
            let tone = tones[(luck * 2.99) as usize];
            b.block(
                [x, -0.004, z],
                0.0,
                [SIDE * 0.93, 0.0056 + luck * 0.0012, SIDE * 0.74],
                tone,
                Some(tone),
            );
        }
    }
}

/// Rows of turned earth, with what grows on them in its season.
fn furrows(b: &mut Builder, season: Season) {
    let ridge = b.color("soil_dark");
    for row in -7_i32..=7 {
        let z = row as f32 * 0.07;
        let half = (0.27 - z * z).max(0.0).sqrt();
        if half < 0.1 {
            continue;
        }
        let ends = [[-half, 0.0, z], [half, 0.0, z]];
        crate::kit::shapes::tube(
            b,
            &[(ends[0], 0.004), ([0.0, 0.002, z], 0.011), (ends[1], 0.004)],
            8,
            ridge,
        );
        if season == Season::Winter {
            continue;
        }
        let tall = match season {
            Season::Spring => 0.012,
            Season::Summer => 0.026,
            _ => 0.038,
        };
        let mut x = -half + 0.03;
        while x < half - 0.02 {
            let luck = chance((row + 30) as usize, ((x + 2.0) * 100.0) as usize);
            // Nothing grows where the people of the scene are at work.
            if x.abs() > 0.13 || z.abs() > 0.09 {
                stalks(b, [x, 0.004, z], tall * (0.85 + 0.3 * luck), luck, season);
            }
            x += 0.021 + 0.01 * luck;
        }
    }
}

/// One plant of the crop: blades while it is green, stalks with a heavy ear when it is ripe.
fn stalks(b: &mut Builder, foot: Point, tall: f32, luck: f32, season: Season) {
    let crop = b.color(season.field());
    let ripe = season == Season::Harvest;
    let stem = if ripe { b.color("thatch_mid") } else { crop };
    for (k, size) in [0.82, 1.0, 0.9].into_iter().enumerate() {
        let turn = luck * 9.0 + k as f32 * 2.1;
        let lean = tall * if ripe { 0.12 } else { 0.34 };
        let from = [
            foot[0] + 0.003 * turn.sin(),
            foot[1],
            foot[2] + 0.003 * turn.cos(),
        ];
        let top = [
            from[0] + lean * turn.sin(),
            from[1] + tall * size,
            from[2] + lean * turn.cos(),
        ];
        b.beam(from, top, if ripe { 0.0013 } else { 0.0021 }, stem);
        if ripe {
            // The ear nods over to one side, the same for the whole field: the wind.
            let bent = [top[0] + 0.005, top[1] + 0.008, top[2] + 0.001];
            b.beam(top, bent, 0.0034, crop);
        }
    }
}

/// A few stones in the trodden earth.
fn pebbles(b: &mut Builder) {
    let (stone, top) = (b.color("rock_mid"), b.color("rock_light"));
    for n in 0..26 {
        let (a, far) = (chance(n, 3) * TAU, 0.2 + 0.3 * chance(n, 9));
        let size = 0.003 + 0.004 * chance(n, 5);
        Drum::new(
            [far * a.sin(), -0.001, far * a.cos()],
            [size, size * 0.6],
            size * 0.7,
            6,
        )
        .draw(b, stone, Some(top));
    }
}

/// A flat stone set in the grass, to step on.
pub(crate) fn stone(b: &mut Builder) {
    let (side, top) = (b.color("rock_mid"), b.color("rock_light"));
    Drum::new([0.0, -0.002, 0.0], [0.021, 0.019], 0.0045, 9)
        .shift([0.001, 0.0])
        .draw(b, side, Some(top));
}
