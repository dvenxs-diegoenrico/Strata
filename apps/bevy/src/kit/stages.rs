//! What time does to anything built: it goes up, and then it grows old. These work on any
//! model of the kit, so every building has the whole of its life without a second model:
//! `raised` shows it part built inside its scaffold, `weathered` shows it after years of rain.
//! People, animals and plants have their own ages (`figures`, `dressing`, `scenery::youth`).
use super::{bounds, find, Builder, Model, Point};
use crate::palette::Palette;
use crate::relief::ReliefMesh;
use std::sync::atomic::{AtomicU8, Ordering};

/// How many drawings a building has on its way up: 0 is the ground staked out, `PARTS` is
/// the building finished.
pub const PARTS: u8 = 8;
/// How long a town's working building takes to raise, in days: a season.
pub const RAISE_DAYS: u32 = 84;
/// The ages a building shows, in years: new, lived in, old, ancient.
pub const AGES: [u32; 3] = [8, 30, 70];
/// The most a building weathers.
pub const WORN: u8 = 3;

/// A time of life to show every building at, whatever its own, for previews from the command
/// line (`--obra N`, `--desgaste N`); `NO_PREVIEW` when each building's own life decides, as in
/// play. Set once before the first frame and only read after.
static PART_PREVIEW: AtomicU8 = AtomicU8::new(NO_PREVIEW);
static WEAR_PREVIEW: AtomicU8 = AtomicU8::new(NO_PREVIEW);
const NO_PREVIEW: u8 = u8::MAX;

/// Shows every building this far up from now on.
pub fn preview_part(part: u8) {
    PART_PREVIEW.store(part.min(PARTS), Ordering::Relaxed);
}

/// Shows every building this weathered from now on.
pub fn preview_wear(wear: u8) {
    WEAR_PREVIEW.store(wear.min(WORN), Ordering::Relaxed);
}

/// The life a building is drawn at: its own, unless a preview asked for another.
pub fn shown((part, wear): (u8, u8)) -> (u8, u8) {
    let pick = |preview: &AtomicU8, own: u8| match preview.load(Ordering::Relaxed) {
        NO_PREVIEW => own,
        other => other,
    };
    (pick(&PART_PREVIEW, part), pick(&WEAR_PREVIEW, wear))
}

/// A building of the kit at one time of its life, drawn where it stands in the kit.
fn life(b: &mut Builder, id: &str, part: u8, wear: u8) {
    let Some(model) = find(id) else {
        return;
    };
    let palette = b.palette();
    let whole = super::build(model, palette).0;
    let now = if part < PARTS {
        raised(&whole, part, palette)
    } else {
        weathered(&whole, wear, palette)
    };
    super::place(&mut b.mesh, &now, [0.0; 3], 0.0);
}

/// The life of a building, shown on four of the kit's: the plot staked out, the walls at a
/// quarter, a half and three quarters, and then the building at eight, thirty and seventy
/// years. Every building of the kit goes through the same (`raised`, `weathered`).
pub const MODELS: &[Model] = &[
    Model {
        id: "life_chapel_0_0",
        nombre: "Capilla · solar",
        build: |b| life(b, "building_chapel", 0, 0),
    },
    Model {
        id: "life_chapel_2_0",
        nombre: "Capilla · un cuarto",
        build: |b| life(b, "building_chapel", 2, 0),
    },
    Model {
        id: "life_chapel_4_0",
        nombre: "Capilla · la mitad",
        build: |b| life(b, "building_chapel", 4, 0),
    },
    Model {
        id: "life_chapel_6_0",
        nombre: "Capilla · tres cuartos",
        build: |b| life(b, "building_chapel", 6, 0),
    },
    Model {
        id: "life_chapel_8_1",
        nombre: "Capilla · 8 años",
        build: |b| life(b, "building_chapel", 8, 1),
    },
    Model {
        id: "life_chapel_8_2",
        nombre: "Capilla · 30 años",
        build: |b| life(b, "building_chapel", 8, 2),
    },
    Model {
        id: "life_chapel_8_3",
        nombre: "Capilla · 70 años",
        build: |b| life(b, "building_chapel", 8, 3),
    },
    Model {
        id: "life_mill_0_0",
        nombre: "Molino · solar",
        build: |b| life(b, "building_mill", 0, 0),
    },
    Model {
        id: "life_mill_2_0",
        nombre: "Molino · un cuarto",
        build: |b| life(b, "building_mill", 2, 0),
    },
    Model {
        id: "life_mill_4_0",
        nombre: "Molino · la mitad",
        build: |b| life(b, "building_mill", 4, 0),
    },
    Model {
        id: "life_mill_6_0",
        nombre: "Molino · tres cuartos",
        build: |b| life(b, "building_mill", 6, 0),
    },
    Model {
        id: "life_mill_8_1",
        nombre: "Molino · 8 años",
        build: |b| life(b, "building_mill", 8, 1),
    },
    Model {
        id: "life_mill_8_2",
        nombre: "Molino · 30 años",
        build: |b| life(b, "building_mill", 8, 2),
    },
    Model {
        id: "life_mill_8_3",
        nombre: "Molino · 70 años",
        build: |b| life(b, "building_mill", 8, 3),
    },
    Model {
        id: "life_bank_0_0",
        nombre: "Banco · solar",
        build: |b| life(b, "works_bank", 0, 0),
    },
    Model {
        id: "life_bank_2_0",
        nombre: "Banco · un cuarto",
        build: |b| life(b, "works_bank", 2, 0),
    },
    Model {
        id: "life_bank_4_0",
        nombre: "Banco · la mitad",
        build: |b| life(b, "works_bank", 4, 0),
    },
    Model {
        id: "life_bank_6_0",
        nombre: "Banco · tres cuartos",
        build: |b| life(b, "works_bank", 6, 0),
    },
    Model {
        id: "life_bank_8_1",
        nombre: "Banco · 8 años",
        build: |b| life(b, "works_bank", 8, 1),
    },
    Model {
        id: "life_bank_8_2",
        nombre: "Banco · 30 años",
        build: |b| life(b, "works_bank", 8, 2),
    },
    Model {
        id: "life_bank_8_3",
        nombre: "Banco · 70 años",
        build: |b| life(b, "works_bank", 8, 3),
    },
    Model {
        id: "life_hall_0_0",
        nombre: "Casa consistorial · solar",
        build: |b| life(b, "era2_civic", 0, 0),
    },
    Model {
        id: "life_hall_2_0",
        nombre: "Casa consistorial · un cuarto",
        build: |b| life(b, "era2_civic", 2, 0),
    },
    Model {
        id: "life_hall_4_0",
        nombre: "Casa consistorial · la mitad",
        build: |b| life(b, "era2_civic", 4, 0),
    },
    Model {
        id: "life_hall_6_0",
        nombre: "Casa consistorial · tres cuartos",
        build: |b| life(b, "era2_civic", 6, 0),
    },
    Model {
        id: "life_hall_8_1",
        nombre: "Casa consistorial · 8 años",
        build: |b| life(b, "era2_civic", 8, 1),
    },
    Model {
        id: "life_hall_8_2",
        nombre: "Casa consistorial · 30 años",
        build: |b| life(b, "era2_civic", 8, 2),
    },
    Model {
        id: "life_hall_8_3",
        nombre: "Casa consistorial · 70 años",
        build: |b| life(b, "era2_civic", 8, 3),
    },
    Model {
        id: "empty_cabin_4",
        nombre: "Cabaña vacía",
        build: |b| super::forsaken::sample(b, "building_cabin", 4),
    },
    Model {
        id: "empty_house_1",
        nombre: "Casa vacía · recién cerrada",
        build: |b| super::forsaken::sample(b, "building_house", 1),
    },
    Model {
        id: "empty_house_2",
        nombre: "Casa vacía · al año",
        build: |b| super::forsaken::sample(b, "building_house", 2),
    },
    Model {
        id: "empty_house_3",
        nombre: "Casa vacía · a los tres",
        build: |b| super::forsaken::sample(b, "building_house", 3),
    },
    Model {
        id: "empty_house_4",
        nombre: "Casa vacía · a los seis",
        build: |b| super::forsaken::sample(b, "building_house", 4),
    },
    Model {
        id: "empty_house_brick_4",
        nombre: "Casa de ladrillo vacía",
        build: |b| super::forsaken::sample(b, "building_house_brick", 4),
    },
    Model {
        id: "empty_house_modern_4",
        nombre: "Casa moderna vacía",
        build: |b| super::forsaken::sample(b, "building_house_modern", 4),
    },
    Model {
        id: "empty_house_glass_4",
        nombre: "Casa de vidrio vacía",
        build: |b| super::forsaken::sample(b, "building_house_glass", 4),
    },
    Model {
        id: "empty_house_module_4",
        nombre: "Módulo vacío",
        build: |b| super::forsaken::sample(b, "building_house_module", 4),
    },
    Model {
        id: "empty_house_eco_4",
        nombre: "Casa solar vacía",
        build: |b| super::forsaken::sample(b, "building_house_eco", 4),
    },
    Model {
        id: "empty_tenement_3",
        nombre: "Vecindad vacía",
        build: |b| super::forsaken::sample(b, "building_tenement", 3),
    },
    Model {
        id: "empty_block_3",
        nombre: "Bloque vacío",
        build: |b| super::forsaken::sample(b, "building_block", 3),
    },
];

/// How weathered a building of this many years is, 0 (new) to `WORN`.
pub fn wear_of(years: u32) -> u8 {
    AGES.iter().filter(|&&age| years >= age).count() as u8
}

/// How far up a building is that was begun `days` ago, in `PARTS`.
pub fn part_of(days: u32) -> u8 {
    ((days.min(RAISE_DAYS) * u32::from(PARTS)) / RAISE_DAYS) as u8
}

fn hash(p: Point, salt: u32) -> u32 {
    let q = |v: f32| (v * 53.0).round() as i32 as u32;
    let mut h = q(p[0]).wrapping_mul(0x9E37_79B1)
        ^ q(p[1]).wrapping_mul(0x85EB_CA77)
        ^ q(p[2]).wrapping_mul(0xC2B2_AE3D)
        ^ salt.wrapping_mul(0x27D4_EB2F);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 13;
    h % 100
}

/// The model after years in the weather. Nothing is added or moved: faces change color.
/// Rain darkens the foot of the walls and streaks under the eaves, moss takes the damp side
/// and the roof, and at the last lichen pales the stone and tiles slip and leave dark gaps.
/// Every color is still a palette swatch: a stain is the next darker tone of what it stains.
pub fn weathered(mesh: &ReliefMesh, wear: u8, palette: &Palette) -> ReliefMesh {
    weather(mesh, wear, palette).0
}

/// `weathered`, and how much of the model's surface changed color.
fn weather(mesh: &ReliefMesh, wear: u8, palette: &Palette) -> (ReliefMesh, f32) {
    if wear == 0 || mesh.positions.is_empty() {
        return (mesh.clone(), 0.0);
    }
    let wear = u32::from(wear.min(WORN));
    let tones = Builder::new(palette);
    let (moss, lichen, gap) = (
        tones.color("leaf_dark"),
        tones.color("grass_mid"),
        tones.color("soft_black"),
    );
    let (low, high) = bounds(mesh);
    let tall = (high[1] - low[1]).max(1e-4);
    // A stain is the next darker tone of what it stains; what has none goes to weathered grey.
    let grime = tones.color("rock_mid");
    let stain = |own: [f32; 4]| {
        let darker = tones.shade(own);
        if darker == own {
            grime
        } else {
            darker
        }
    };
    let mut out = ReliefMesh::default();
    let mut changed = 0.0;
    // Weather comes in patches, not a wall or a roof slope at a time: big faces are first cut
    // into pieces about a pace across, in place, so each can take its own stain.
    let mut pieces: Vec<[(Point, Point); 3]> = Vec::new();
    for tri in mesh.indices.chunks(3) {
        let corner = |k: usize| {
            let i = tri[k] as usize;
            (mesh.positions[i], mesh.normals[i])
        };
        let own = mesh.colors[tri[0] as usize];
        pieces.clear();
        split([corner(0), corner(1), corner(2)], 1, &mut pieces);
        for piece in &pieces {
            let (a, b, c) = (piece[0].0, piece[1].0, piece[2].0);
            let normal = piece[0].1;
            let middle = [
                (a[0] + b[0] + c[0]) / 3.0,
                (a[1] + b[1] + c[1]) / 3.0,
                (a[2] + b[2] + c[2]) / 3.0,
            ];
            let up = (middle[1] - low[1]) / tall;
            // Two faces of one wall or one tile weather alike: they are told by where they are
            // in coarse steps, not triangle by triangle.
            let roll = hash(middle, 1);
            let roof = normal[1] > 0.45 && up > 0.35;
            let wall = normal[1].abs() < 0.45;
            let damp = normal[0] + normal[2] < 0.0;
            // What is already green is not mossed over: it only darkens, like the rest.
            let moss = if own == moss { stain(own) } else { moss };
            let color = if roof {
                if wear >= 3 && roll < 5 {
                    gap
                } else if wear >= 2 && roll < 4 + 5 * wear && damp {
                    moss
                } else if roll < 9 * wear + 6 {
                    stain(own)
                } else {
                    own
                }
            } else if wall {
                let foot = up < 0.06 + 0.04 * wear as f32;
                let eaves = up > 0.5 && roll < 5 * wear;
                if foot && damp && wear >= 2 && roll < 30 + 10 * wear {
                    moss
                } else if (foot && roll < 30 + 12 * wear) || eaves {
                    stain(own)
                } else if wear >= 3 && roll > 93 {
                    lichen
                } else {
                    own
                }
            } else {
                own
            };
            if color != own {
                changed += area_of(a, b, c);
            }
            let base = out.positions.len() as u32;
            for (position, normal) in piece {
                out.positions.push(*position);
                out.normals.push(*normal);
                out.colors.push(color);
            }
            out.indices.extend([base, base + 1, base + 2]);
        }
    }
    (out, changed)
}

fn area_of(a: Point, b: Point, c: Point) -> f32 {
    let (u, v) = (
        [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
        [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
    );
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt() / 2.0
}

/// The longest side a face may have before it is cut up to weather in patches.
const PATCH: f32 = 0.1;

/// Cuts a triangle into four through the middles of its sides, `depth` times at most, while
/// it is bigger than a patch (once is enough to break up a roof slope, and a town of old
/// houses is not three times the triangles of a new one). The pieces lie in the triangle's own plane: nothing moves.
pub(super) fn split(tri: [(Point, Point); 3], depth: u8, out: &mut Vec<[(Point, Point); 3]>) {
    let side = |a: Point, b: Point| {
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    };
    let longest = side(tri[0].0, tri[1].0)
        .max(side(tri[1].0, tri[2].0))
        .max(side(tri[2].0, tri[0].0));
    if depth == 0 || longest <= PATCH {
        out.push(tri);
        return;
    }
    let mid = |a: (Point, Point), b: (Point, Point)| {
        (
            [
                (a.0[0] + b.0[0]) / 2.0,
                (a.0[1] + b.0[1]) / 2.0,
                (a.0[2] + b.0[2]) / 2.0,
            ],
            a.1,
        )
    };
    let (ab, bc, ca) = (
        mid(tri[0], tri[1]),
        mid(tri[1], tri[2]),
        mid(tri[2], tri[0]),
    );
    for piece in [
        [tri[0], ab, ca],
        [ab, tri[1], bc],
        [ca, bc, tri[2]],
        [ab, bc, ca],
    ] {
        split(piece, depth - 1, out);
    }
}

/// The model `part` of `PARTS` of the way up: what is built so far, cut off level where the
/// masons have got to, inside a scaffold with a deck of planks at that height, a ladder up to
/// it and the stone and timber waiting on the ground. At 0 there is only the plot staked
/// out and the first course of the footing; at `PARTS` it is the model itself.
pub fn raised(mesh: &ReliefMesh, part: u8, palette: &Palette) -> ReliefMesh {
    if part >= PARTS || mesh.positions.is_empty() {
        return mesh.clone();
    }
    let (low, high) = bounds(mesh);
    let tall = (high[1] - low[1]).max(1e-4);
    // The walls rise first and quickest; the top of a tower or a roof is the last eighth.
    let top = low[1] + tall * f32::from(part) / f32::from(PARTS);
    let mut b = Builder::new(palette);
    let (pole, plank, rope, stone, timber) = (
        b.color("wood_dark"),
        b.color("wood_light"),
        b.color("thatch_dark"),
        b.color("rock_light"),
        b.color("wood_mid"),
    );
    // The footprint of the walls: the scaffold stands just outside it.
    let (x0, x1, z0, z1) = (low[0] * 0.86, high[0] * 0.86, low[2] * 0.86, high[2] * 0.86);
    let corners = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]];
    if part == 0 {
        // Stakes and string round the plot, and the first stones of the footing laid.
        for k in 0..4 {
            let (p, q) = (corners[k], corners[(k + 1) % 4]);
            b.beam([p[0], 0.0, p[1]], [p[0], 0.022, p[1]], 0.004, pole);
            b.beam([p[0], 0.018, p[1]], [q[0], 0.018, q[1]], 0.0012, rope);
        }
        b.block(
            [0.0, 0.0, z0 * 0.9],
            0.0,
            [(x1 - x0) * 0.8, 0.008, 0.014],
            stone,
            Some(stone),
        );
        b.block(
            [x0 * 0.9, 0.0, 0.0],
            0.0,
            [0.014, 0.008, (z1 - z0) * 0.8],
            stone,
            Some(stone),
        );
    } else {
        clip(&mut b.mesh, mesh, top);
        // Poles at the corners and half way along, tied by a rail at the working height.
        let reach = top + 0.03;
        let mut feet = corners.to_vec();
        feet.push([(x0 + x1) / 2.0, z1]);
        feet.push([(x0 + x1) / 2.0, z0]);
        for p in &feet {
            b.beam([p[0], 0.0, p[1]], [p[0], reach, p[1]], 0.004, pole);
        }
        for k in 0..4 {
            let (p, q) = (corners[k], corners[(k + 1) % 4]);
            b.beam(
                [p[0], top + 0.018, p[1]],
                [q[0], top + 0.018, q[1]],
                0.003,
                pole,
            );
            if top > 0.09 {
                b.beam(
                    [p[0], top * 0.5, p[1]],
                    [q[0], top * 0.5, q[1]],
                    0.0025,
                    pole,
                );
            }
        }
        // The deck the masons stand on, a little below the tops of the walls they are laying,
        // so the walls stand proud of it: an open shell would show the ground through.
        let deck = (top - 0.014).max(0.002);
        let (wide, deep) = ((x1 - x0) * 0.93, (z1 - z0) * 0.93);
        b.block(
            [(x0 + x1) / 2.0, (deck - 0.004).max(0.0), (z0 + z1) / 2.0],
            0.0,
            [wide, 0.004, deep],
            plank,
            Some(plank),
        );
        // The joists it lies on show at its edge, and a hod of stone waits on it.
        for n in 0..4 {
            let x = x0 + (x1 - x0) * (0.14 + 0.24 * n as f32);
            b.beam([x, deck, z0 * 0.9], [x, deck, z1 * 0.9], 0.0025, timber);
        }
        b.block(
            [x0 * 0.4, deck, z0 * 0.4],
            0.4,
            [0.02, 0.01, 0.014],
            stone,
            Some(stone),
        );
        // A ladder from the ground to the deck.
        let (lx, lz) = (x1 + 0.012, z1 * 0.4);
        for side in [-0.008, 0.008] {
            b.beam(
                [lx + 0.04, 0.003, lz + side],
                [lx, top, lz + side],
                0.002,
                pole,
            );
        }
        let rungs = ((top / 0.018) as usize).clamp(2, 14);
        for n in 1..rungs {
            let t = n as f32 / rungs as f32;
            let (x, y) = (lx + 0.04 * (1.0 - t), top * t);
            b.beam([x, y, lz - 0.008], [x, y, lz + 0.008], 0.0015, pole);
        }
    }
    // What is still to go up waits on the ground: less of it as the work goes on.
    let waiting = usize::from(PARTS - part).div_ceil(2);
    let yard = [x1 + 0.05, z0 * 0.5];
    for n in 0..waiting {
        let y = (n / 2) as f32 * 0.012;
        let x = yard[0] + (n % 2) as f32 * 0.026;
        b.block(
            [x, y, yard[1]],
            0.3,
            [0.022, 0.011, 0.016],
            stone,
            Some(stone),
        );
    }
    for n in 0..waiting.min(3) {
        let z = yard[1] + 0.035 + n as f32 * 0.008;
        b.beam(
            [yard[0] - 0.02, 0.004, z],
            [yard[0] + 0.05, 0.004, z],
            0.004,
            timber,
        );
    }
    b.mesh
}

/// Adds to `into` what of `mesh` lies at or below `top`, cutting the triangles that cross it.
fn clip(into: &mut ReliefMesh, mesh: &ReliefMesh, top: f32) {
    for tri in mesh.indices.chunks(3) {
        let corner = |k: usize| {
            let i = tri[k] as usize;
            (mesh.positions[i], mesh.normals[i], mesh.colors[i])
        };
        let corners = [corner(0), corner(1), corner(2)];
        // The corners of what is left of the triangle, in order round it.
        let mut kept: Vec<(Point, Point, [f32; 4])> = Vec::with_capacity(4);
        for k in 0..3 {
            let (here, next) = (corners[k], corners[(k + 1) % 3]);
            let (inside, next_inside) = (here.0[1] <= top, next.0[1] <= top);
            if inside {
                kept.push(here);
            }
            if inside != next_inside {
                let t = (top - here.0[1]) / (next.0[1] - here.0[1]);
                let mix = |a: f32, b: f32| a + (b - a) * t;
                kept.push((
                    [mix(here.0[0], next.0[0]), top, mix(here.0[2], next.0[2])],
                    here.1,
                    here.2,
                ));
            }
        }
        if kept.len() < 3 {
            continue;
        }
        let base = into.positions.len() as u32;
        for (position, normal, color) in &kept {
            into.positions.push(*position);
            into.normals.push(*normal);
            into.colors.push(*color);
        }
        for k in 1..kept.len() as u32 - 1 {
            into.indices.extend([base, base + k, base + k + 1]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::{build, find, Group};
    use std::collections::BTreeSet;

    fn area(mesh: &ReliefMesh) -> f32 {
        mesh.indices
            .chunks(3)
            .map(|tri| {
                let [a, b, c] = [0, 1, 2].map(|k| mesh.positions[tri[k] as usize]);
                area_of(a, b, c)
            })
            .sum()
    }

    fn buildings() -> Vec<&'static str> {
        [
            Group::Buildings,
            Group::Works,
            Group::Eras,
            Group::Later,
            Group::Origins,
            Group::Network,
            Group::Automation,
        ]
        .iter()
        .flat_map(|group| group.models())
        .map(|model| model.id)
        // What stands on the ground, not the things beside it nor the trodden earth of a yard.
        .filter(|id| !id.starts_with("prop_") && *id != "era0_yard")
        .collect()
    }

    #[test]
    fn ages_and_parts_run_from_new_to_old_and_from_ground_to_roof() {
        assert_eq!(
            (wear_of(0), wear_of(7), wear_of(8), wear_of(29)),
            (0, 0, 1, 1)
        );
        assert_eq!(
            (wear_of(30), wear_of(69), wear_of(70), wear_of(900)),
            (2, 2, 3, WORN)
        );
        assert_eq!(
            (part_of(0), part_of(RAISE_DAYS), part_of(9_999)),
            (0, PARTS, PARTS)
        );
        let parts: Vec<u8> = (0..=RAISE_DAYS).map(part_of).collect();
        assert!(parts.windows(2).all(|pair| pair[0] <= pair[1]));
        let seen: BTreeSet<u8> = parts.into_iter().collect();
        assert_eq!(
            seen.len(),
            usize::from(PARTS) + 1,
            "every part of the way up is shown"
        );
    }

    #[test]
    fn every_building_weathers_without_changing_shape_and_stays_in_the_palette() {
        let palette = Palette::load().unwrap();
        let swatches: BTreeSet<[u32; 4]> = palette
            .names()
            .filter_map(|name| palette.get(name))
            .map(|swatch| swatch.linear().map(f32::to_bits))
            .collect();
        let ids = buildings();
        assert!(
            ids.len() > 90,
            "all the buildings of the kit: {}",
            ids.len()
        );
        for id in ids {
            let new = build(find(id).unwrap(), &palette).0;
            assert_eq!(weathered(&new, 0, &palette), new, "{id}");
            let mut changed = Vec::new();
            for wear in 1..=WORN {
                let old = weathered(&new, wear, &palette);
                assert_eq!(old, weather(&new, wear, &palette).0);
                // The same surface in the same place, cut into smaller pieces at most: only
                // paint has changed.
                assert!(old.indices.len() >= new.indices.len(), "{id}");
                assert_eq!(bounds(&old), bounds(&new), "{id}");
                let (was, is) = (area(&new), area(&old));
                assert!((was - is).abs() < was * 1e-3, "{id}: {was} became {is}");
                assert!(
                    old.colors
                        .iter()
                        .all(|&c| swatches.contains(&crate::surface::inked(c).map(f32::to_bits))),
                    "{id} weathers to a color that is not in the palette"
                );
                // How much of it has changed color, by area.
                let repainted = weather(&new, wear, &palette).1;
                changed.push(repainted);
                assert_eq!(old, weathered(&new, wear, &palette), "{id}");
            }
            // It shows its years, more of them each time, and is never repainted whole.
            assert!(changed[0] > 0.0, "{id} does not weather");
            assert!(
                changed[0] <= changed[1] && changed[1] <= changed[2],
                "{id}: {changed:?}"
            );
            assert!(changed[2] * 2.0 < area(&new), "{id} is all stain");
        }
    }

    #[test]
    fn every_building_goes_up_from_a_staked_plot_to_itself() {
        let palette = Palette::load().unwrap();
        for id in buildings() {
            let whole = build(find(id).unwrap(), &palette).0;
            let (low, high) = bounds(&whole);
            let tall = high[1] - low[1];
            assert_eq!(raised(&whole, PARTS, &palette), whole, "{id}");
            let mut tops = Vec::new();
            for part in 0..PARTS {
                let now = raised(&whole, part, &palette);
                assert!(!now.positions.is_empty(), "{id} at {part}");
                assert!(now.positions.iter().flatten().all(|v| v.is_finite()));
                assert_eq!(now, raised(&whole, part, &palette), "{id}");
                let (floor, top) = bounds(&now);
                assert!(floor[1] >= low[1] - 1e-5, "{id} is dug in at {part}");
                // Nothing of the building stands above where the masons have got to: only
                // the poles of the scaffold reach a little over it.
                let built = low[1] + tall * f32::from(part) / f32::from(PARTS);
                assert!(
                    top[1] <= built + 0.035,
                    "{id} at {part}: {} over {built}",
                    top[1]
                );
                tops.push(top[1]);
                // The scaffold stays by the building: nothing wanders off the plot.
                let reach = (high[0] - low[0]).max(high[2] - low[2]);
                assert!(
                    top[0] - floor[0] < reach + 0.2 && top[2] - floor[2] < reach + 0.2,
                    "{id}"
                );
            }
            assert!(
                tops.windows(2).skip(1).all(|pair| pair[0] < pair[1]),
                "{id}: {tops:?}"
            );
        }
    }
}
