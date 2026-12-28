//! What fire and ash do to anything built. Like `stages` and `forsaken`, these work on any model
//! of the kit, so the homes of every era burn, stand black and lie under ash without a second
//! model each.
use super::forsaken::openings;
use super::stages::split;
use super::{bounds, find, Builder, Model, Point};
use crate::palette::Palette;
use crate::relief::ReliefMesh;

/// A house of the kit after something has happened to it, where it stands in the kit.
fn sample(b: &mut Builder, id: &str, of: fn(&ReliefMesh, &Palette) -> ReliefMesh) {
    let Some(model) = find(id) else {
        return;
    };
    let palette = b.palette();
    let now = of(&super::build(model, palette).0, palette);
    super::place(&mut b.mesh, &now, [0.0; 3], 0.0);
}

/// The three states on the first house, the brick one and the glass one, for the catalog.
pub const MODELS: &[Model] = &[
    Model {
        id: "scorched_house_burning",
        nombre: "Casa ardiendo",
        build: |b| sample(b, "building_house", burning),
    },
    Model {
        id: "scorched_house_sooty",
        nombre: "Casa con hollín",
        build: |b| sample(b, "building_house", sooty),
    },
    Model {
        id: "scorched_house_charred",
        nombre: "Casa quemada",
        build: |b| sample(b, "building_house", charred),
    },
    Model {
        id: "scorched_house_ashen",
        nombre: "Casa con ceniza",
        build: |b| sample(b, "building_house", ashen),
    },
    Model {
        id: "scorched_brick_charred",
        nombre: "Casa de ladrillo quemada",
        build: |b| sample(b, "building_house_brick", charred),
    },
    Model {
        id: "scorched_brick_ashen",
        nombre: "Casa de ladrillo con ceniza",
        build: |b| sample(b, "building_house_brick", ashen),
    },
    Model {
        id: "scorched_glass_charred",
        nombre: "Casa de cristal quemada",
        build: |b| sample(b, "building_house_glass", charred),
    },
];

/// A number from 0 to 99 that a place of a model always has.
fn luck(p: Point, salt: u32) -> u32 {
    let of = |v: f32| (v * 4096.0).round() as i32 as u32;
    let mut h = of(p[0]).wrapping_mul(0x9e37_79b1)
        ^ of(p[1]).wrapping_mul(0x85eb_ca77)
        ^ of(p[2]).wrapping_mul(0xc2b2_ae3d)
        ^ salt.wrapping_mul(0x27d4_eb2f);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    (h ^ (h >> 13)) % 100
}

/// One small piece of a model's faces.
struct Shard {
    corners: [(Point, Point); 3],
    middle: Point,
    color: [f32; 4],
}

/// A model's faces cut small enough to be painted in patches.
fn shards(mesh: &ReliefMesh, depth: u8) -> Vec<Shard> {
    let mut out = Vec::new();
    for tri in mesh.indices.chunks(3) {
        let corner = |k: usize| {
            let i = tri[k] as usize;
            (mesh.positions[i], mesh.normals[i])
        };
        let mut pieces = Vec::new();
        split([corner(0), corner(1), corner(2)], depth, &mut pieces);
        for corners in pieces {
            let middle =
                [0, 1, 2].map(|k| (corners[0].0[k] + corners[1].0[k] + corners[2].0[k]) / 3.0);
            let color = mesh.colors[tri[0] as usize];
            out.push(Shard {
                corners,
                middle,
                color,
            });
        }
    }
    out
}

fn push(into: &mut ReliefMesh, corners: [(Point, Point); 3], color: [f32; 4]) {
    let base = into.positions.len() as u32;
    for (position, normal) in corners {
        into.positions.push(position);
        into.normals.push(normal);
        into.colors.push(color);
    }
    into.indices.extend([base, base + 1, base + 2]);
}

/// The house after a fire that did not bring it down: black patches on the roof where it was
/// mended and soot up the walls.
pub fn sooty(mesh: &ReliefMesh, palette: &Palette) -> ReliefMesh {
    let mut b = Builder::new(palette);
    blacken(&mut b, mesh, [14, 40, 30]);
    b.mesh
}

/// Paints a house with what a fire does to its faces: how many in a hundred of the roof's are
/// black, how many of them black or sooty, and how many of the walls' over the doors are sooty.
fn blacken(b: &mut Builder, mesh: &ReliefMesh, [holes, roof, walls]: [u32; 3]) {
    let (low, high) = bounds(mesh);
    let tall = (high[1] - low[1]).max(1e-4);
    let (black, soot) = (b.color("soft_black"), b.color("warm_charcoal"));
    for shard in shards(mesh, 1) {
        let up = (shard.middle[1] - low[1]) / tall;
        let roll = luck(shard.middle, 1);
        let slope = shard.corners[0].1[1] > 0.35 && up > 0.3;
        let color = match roll {
            _ if slope && roll < holes => black,
            _ if slope && roll < roof => soot,
            _ if !slope && up > 0.3 && roll < walls => soot,
            _ => shard.color,
        };
        push(&mut b.mesh, shard.corners, color);
    }
}

/// The house while it burns: the roof opens in black holes, soot climbs the walls over every
/// opening, and the fire shows through the door and the windows. The flames themselves move, so
/// they are a model of their own (`disaster_flames`).
pub fn burning(mesh: &ReliefMesh, palette: &Palette) -> ReliefMesh {
    let (low, _) = bounds(mesh);
    let mut b = Builder::new(palette);
    let (fire, heart) = (b.color("lava_hot"), b.color("pale_gold"));
    blacken(&mut b, mesh, [38, 70, 55]);
    for (n, hole) in openings(mesh).into_iter().take(6).enumerate() {
        let (x, y, z) = (hole.x, hole.y, hole.z + 0.003);
        let pane = |x0: f32, x1: f32, y1: f32, z: f32| {
            [[x0, y[0], z], [x1, y[0], z], [x1, y1, z], [x0, y1, z]]
        };
        let within = [0.0, y[0], low[2]];
        b.face(&pane(x[0], x[1], y[1], z), fire, within);
        let (inset, tip) = ((x[1] - x[0]) * 0.25, y[0] + (y[1] - y[0]) * 0.6);
        let shift = if n % 2 == 0 { inset * 0.5 } else { 0.0 };
        let core = pane(x[0] + inset - shift, x[1] - inset, tip, z + 0.002);
        b.face(&core, heart, within);
    }
    b.mesh
}

/// What a fire leaves: the walls broken off at different heights and black, the roof fallen in,
/// beams across the floor and a bed of ash with embers in it.
pub fn charred(mesh: &ReliefMesh, palette: &Palette) -> ReliefMesh {
    if mesh.positions.is_empty() {
        return mesh.clone();
    }
    let (low, high) = bounds(mesh);
    let tall = (high[1] - low[1]).max(1e-4);
    let (wide, deep) = (high[0] - low[0], high[2] - low[2]);
    let mut b = Builder::new(palette);
    let (black, soot, ash, pale, ember) = (
        b.color("soft_black"),
        b.color("warm_charcoal"),
        b.color("ash_dark"),
        b.color("ash_mid"),
        b.color("lava_hot"),
    );
    // A tall house keeps more of its walls, never more than a storey and a half.
    let stands = (tall * 0.52).min(0.2);
    let (cx, cz) = ((low[0] + high[0]) / 2.0, (low[2] + high[2]) / 2.0);
    // The walls stand highest at one back corner and are lowest across from it.
    let left_at = |p: Point| {
        let slope =
            0.62 - 0.42 * (p[0] - cx) / wide.max(1e-4) - 0.34 * (p[2] - cz) / deep.max(1e-4);
        low[1] + stands * slope.clamp(0.22, 1.0)
    };
    for shard in shards(mesh, 2) {
        let ragged = 0.014 * (luck(shard.middle, 2) as f32 / 50.0 - 1.0);
        let top = left_at(shard.middle) + ragged;
        let flat = shard.corners[0].1[1].abs() > 0.35;
        // The roof and the floors above went with the fire; the walls end where they broke.
        if shard.middle[1] > top || (flat && shard.middle[1] > low[1] + 0.03) {
            continue;
        }
        let corners = shard.corners.map(|(p, n)| ([p[0], p[1].min(top), p[2]], n));
        let near_the_break = shard.middle[1] > top - 0.03;
        let color = match luck(shard.middle, 3) {
            _ if near_the_break => black,
            0..=44 => soot,
            45..=69 => black,
            70..=84 => ash,
            // Here and there the wall still has its own color.
            _ => shard.color,
        };
        push(&mut b.mesh, corners, color);
        // With no roof on, the walls are seen from inside too.
        let [p, q, r] = corners.map(|(p, n)| {
            let within = [p[0] - n[0] * 0.004, p[1], p[2] - n[2] * 0.004];
            (within, n.map(|v| -v))
        });
        push(&mut b.mesh, [p, r, q], black);
    }
    let size = [wide * 0.84, 0.007, deep * 0.84];
    b.block([cx, low[1].max(0.0) + 0.001, cz], 0.0, size, ash, Some(ash));
    for n in 0..5 {
        let a = n as f32 * 2.4;
        let at = [
            cx + wide * 0.24 * a.cos(),
            low[1].max(0.0) + 0.006,
            cz + deep * 0.22 * a.sin(),
        ];
        let heap = 0.02 + 0.006 * (n % 3) as f32;
        b.cone(
            at,
            heap,
            heap * 0.5,
            6,
            if n % 2 == 0 { pale } else { soot },
            a,
        );
    }
    // Roof beams that fell: one still leans on the highest corner.
    let floor = low[1].max(0.0) + 0.01;
    let (x0, x1, z0, z1) = (
        cx - wide * 0.36,
        cx + wide * 0.36,
        cz - deep * 0.36,
        cz + deep * 0.36,
    );
    let peak = low[1] + stands * 0.86;
    b.beam([x0, peak, z0], [cx + wide * 0.14, floor, cz], 0.011, black);
    b.beam(
        [x0, floor, z1 * 0.6],
        [x1, floor + 0.016, z0 * 0.3],
        0.01,
        soot,
    );
    b.beam(
        [cx, floor + 0.012, z0],
        [cx + wide * 0.1, floor, z1],
        0.009,
        black,
    );
    for (n, (x, z)) in [(0.1, 0.05), (-0.14, 0.12), (0.2, -0.16)]
        .into_iter()
        .enumerate()
    {
        let at = [cx + wide * x, floor, cz + deep * z];
        b.block(at, n as f32, [0.014, 0.005, 0.01], ember, Some(ember));
    }
    b.mesh
}

/// Anything built with ash lying on it: grey over all that looks up, and grey dust along the
/// foot of the walls.
pub fn ashen(mesh: &ReliefMesh, palette: &Palette) -> ReliefMesh {
    let (low, high) = bounds(mesh);
    let tall = (high[1] - low[1]).max(1e-4);
    let mut b = Builder::new(palette);
    let (ash, dark, light) = (
        b.color("rock_mid"),
        b.color("rock_dark"),
        b.color("rock_light"),
    );
    for shard in shards(mesh, 1) {
        let roll = luck(shard.middle, 5);
        let up = shard.corners[0].1[1];
        let color = if up > 0.35 {
            match roll {
                0..=11 => shard.color,
                12..=29 => dark,
                30..=41 => light,
                _ => ash,
            }
        } else if (shard.middle[1] - low[1]) / tall < 0.12 && roll < 60 {
            ash
        } else {
            shard.color
        };
        push(&mut b.mesh, shard.corners, color);
    }
    b.mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::forms::LOOKS;
    use crate::scenery::Home;
    use std::collections::BTreeSet;

    #[test]
    fn the_homes_of_every_era_burn_and_lie_under_ash() {
        let palette = Palette::load().unwrap();
        let swatches: BTreeSet<[u32; 4]> = palette
            .names()
            .filter_map(|name| palette.get(name))
            .map(|swatch| swatch.linear().map(f32::to_bits))
            .collect();
        for look in 0..LOOKS {
            for home in [Home::Hut, Home::House, Home::Townhouse] {
                let id = home.in_look(look).model();
                let whole = crate::kit::build(find(id).unwrap(), &palette).0;
                let (low, high) = bounds(&whole);
                let states = [burning, charred, ashen, sooty].map(|of| of(&whole, &palette));
                for now in &states {
                    assert!(!now.positions.is_empty() && *now != whole, "{id}");
                    assert!(now.positions.iter().flatten().all(|v| v.is_finite()));
                    assert_eq!(now.positions.len(), now.normals.len());
                    assert!(now
                        .colors
                        .iter()
                        .all(|c| swatches.contains(&c.map(f32::to_bits))));
                    let (floor, top) = bounds(now);
                    assert!(
                        floor[1] >= low[1] - 0.004 && top[1] <= high[1] + 1e-3,
                        "{id}"
                    );
                    for k in [0, 2] {
                        assert!(
                            floor[k] >= low[k] - 0.01 && top[k] <= high[k] + 0.01,
                            "{id}"
                        );
                    }
                }
                // Burnt out, there is much less of it; and every state differs from the others.
                let left = bounds(&states[1]).1[1] - low[1];
                assert!(left < 0.75 * (high[1] - low[1]), "{id} stands {left} tall");
                assert!(left > 0.03, "{id} is only a floor");
                for (n, now) in states.iter().enumerate() {
                    assert!(!states[..n].contains(now), "{id}: two states look the same");
                }
                assert_eq!(states[1], charred(&whole, &palette));
                // A town may have a dozen of these.
                assert!(
                    states[1].indices.len() / 3 < 9_000,
                    "{id}: {}",
                    states[1].indices.len() / 3
                );
            }
        }
    }
}
