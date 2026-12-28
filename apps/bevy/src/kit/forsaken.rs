//! What happens to a house nobody lives in: it comes down little by little. It works on any
//! model of the kit, as `stages` does, so the homes of every era have their empty years without
//! a second model: boards over the door and the windows, then weeds and ivy, then holes in the
//! roof, and at the last the roof sags.
use super::{bounds, find, stages, Builder, Point};
use crate::palette::Palette;
use crate::relief::ReliefMesh;

/// The years a house has to be empty for each step of its decay after the first. The simulation
/// clears an empty house away after ten.
pub const YEARS: [u32; 3] = [1, 3, 6];
/// The last step: the roof is going.
pub const FALLING: u8 = 4;

/// How far gone a house is that has been empty this many years: from 1, just shut up, to
/// `FALLING`. 0 is a house that is not empty.
pub fn decay_of(years: u32) -> u8 {
    1 + YEARS.iter().filter(|&&from| years >= from).count() as u8
}

/// A house of the kit, empty this long, where it stands in the kit: for the catalog.
pub(super) fn sample(b: &mut Builder, id: &str, decay: u8) {
    let Some(model) = find(id) else {
        return;
    };
    let palette = b.palette();
    let now = forsaken(&super::build(model, palette).0, decay, 0, palette);
    super::place(&mut b.mesh, &now, [0.0; 3], 0.0);
}

/// A door or a window on the front of a house: from corner to corner, and how far out it is.
#[derive(Clone, Copy, Debug)]
pub(super) struct Opening {
    pub x: [f32; 2],
    pub y: [f32; 2],
    pub z: f32,
}

/// The doors and windows of the front: the flat upright cards of that size, the lowest first,
/// and of those that lie one over another the outermost.
pub(super) fn openings(mesh: &ReliefMesh) -> Vec<Opening> {
    let mut out: Vec<Opening> = Vec::new();
    for pair in mesh.indices.windows(6).step_by(3) {
        // A card is two triangles from one corner.
        if pair[0] != pair[3] || mesh.normals[pair[0] as usize][2] < 0.95 {
            continue;
        }
        let points = pair.iter().map(|&i| mesh.positions[i as usize]);
        let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
        for p in points {
            for k in 0..3 {
                low[k] = low[k].min(p[k]);
                high[k] = high[k].max(p[k]);
            }
        }
        let (wide, tall) = (high[0] - low[0], high[1] - low[1]);
        if !(0.018..=0.1).contains(&wide) || !(0.018..=0.12).contains(&tall) {
            continue;
        }
        let card = Opening {
            x: [low[0], high[0]],
            y: [low[1], high[1]],
            z: high[2],
        };
        let over = |a: &Opening| {
            a.x[0] < card.x[1] && card.x[0] < a.x[1] && a.y[0] < card.y[1] && card.y[0] < a.y[1]
        };
        match out.iter_mut().find(|seen| over(seen)) {
            Some(seen) if seen.z < card.z => *seen = card,
            Some(_) => {}
            None => out.push(card),
        }
    }
    out.sort_by(|a, b| a.y[0].total_cmp(&b.y[0]).then(a.x[0].total_cmp(&b.x[0])));
    out
}

/// The model after standing empty: `decay` from `decay_of`, over the years it already had on it
/// (`wear`). At 0 it is only weathered.
pub fn forsaken(mesh: &ReliefMesh, decay: u8, wear: u8, palette: &Palette) -> ReliefMesh {
    let decay = decay.min(FALLING);
    // With nobody to mend it, a house ages faster than its years.
    let old = stages::weathered(mesh, wear.max(decay.saturating_sub(1)), palette);
    if decay == 0 || mesh.positions.is_empty() {
        return old;
    }
    let (low, high) = bounds(mesh);
    let tall = (high[1] - low[1]).max(1e-4);
    let mut b = Builder::new(palette);
    let (board, plank, dark, weed, bramble, leaf) = (
        b.color("wood_light"),
        b.color("wood_mid"),
        b.color("soft_black"),
        b.color("grass_mid"),
        b.color("leaf_dark"),
        b.color("leaf_mid"),
    );
    // The roof sinks towards one end and lets the sky in: pieces of it are dark holes.
    let sunk = |p: Point| -> Point {
        let up = ((p[1] - low[1]) / tall - 0.6).max(0.0);
        let along = ((p[0] - low[0]) / (high[0] - low[0]).max(1e-4)).clamp(0.0, 1.0);
        let drop = if decay >= FALLING { 0.75 * along } else { 0.0 };
        [p[0], p[1] - up * tall * drop, p[2]]
    };
    for (n, tri) in old.indices.chunks(3).enumerate() {
        let corner = |k: usize| old.positions[tri[k] as usize];
        let middle = (corner(0)[1] + corner(1)[1] + corner(2)[1]) / 3.0;
        let normal = old.normals[tri[0] as usize];
        let roof = normal[1] > 0.45 && middle > low[1] + tall * 0.35;
        let hole = roof && decay >= 3 && (n * 7) % 24 < 2 * usize::from(decay - 2);
        let base = b.mesh.positions.len() as u32;
        for &i in tri {
            let i = i as usize;
            b.mesh.positions.push(sunk(old.positions[i]));
            b.mesh.normals.push(old.normals[i]);
            b.mesh.colors.push(if hole { dark } else { old.colors[i] });
        }
        b.mesh.indices.extend([base, base + 1, base + 2]);
    }
    // Two boards across the door and the lowest windows.
    let shut: Vec<Opening> = openings(mesh).into_iter().take(4).collect();
    for (n, hole) in shut.iter().enumerate() {
        let (x0, x1) = (hole.x[0] - 0.006, hole.x[1] + 0.006);
        let (y0, height) = (hole.y[0], hole.y[1] - hole.y[0]);
        let z = hole.z + 0.004;
        // A board comes off as the years pass.
        let left = if decay >= 3 && n % 2 == 1 { 1 } else { 2 };
        for (a, c, color) in [(0.3, 0.45, board), (0.78, 0.6, plank)]
            .into_iter()
            .take(left)
        {
            b.beam(
                [x0, y0 + height * a, z],
                [x1, y0 + height * c, z],
                0.0065,
                color,
            );
        }
    }
    if decay >= 2 {
        // The green takes it back, from the ground: weeds along the front and ivy by the door.
        let front = shut.first().map_or(high[2] * 0.9, |hole| hole.z);
        let grown = 2 + usize::from(decay);
        for n in 0..grown {
            let t = (n as f32 + 0.5) / grown as f32;
            let x = low[0] * 0.85 + (high[0] - low[0]) * 0.85 * t;
            b.cone(
                [x, 0.0, front + 0.014 + 0.007 * (n % 2) as f32],
                0.008,
                0.02 + 0.006 * f32::from(decay),
                4,
                if n % 3 == 0 { bramble } else { weed },
                n as f32,
            );
        }
        let climb = (0.03 * f32::from(decay)).min(tall * 0.55);
        // The ivy is a few clumps, one over another: light, as a town may have a dozen of these.
        let sides = shut.first().map(|door| {
            let right = (door.x[1] + 0.016).min(high[0] * 0.8);
            let left = (door.x[0] - 0.02).max(low[0] * 0.8);
            [(right, climb), (left, climb * 0.7)]
        });
        for (x, up) in sides.into_iter().flatten().take(usize::from(decay) - 1) {
            for (k, wander) in [0.0, 0.007, -0.004].into_iter().enumerate() {
                let y = up * k as f32 / 3.0;
                let size = 0.015 - 0.002 * k as f32;
                let green = if k % 2 == 0 { bramble } else { leaf };
                b.cone([x + wander, y, front], size, up / 2.0, 4, green, k as f32);
            }
        }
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
    fn a_house_is_shut_up_first_and_falls_in_last() {
        assert_eq!([0, 1, 2, 3, 5, 6, 10].map(decay_of), [1, 2, 2, 3, 3, 4, 4]);
        assert_eq!(decay_of(YEARS[2]), FALLING);
    }

    #[test]
    fn the_homes_of_every_era_come_down_little_by_little() {
        let palette = Palette::load().unwrap();
        let swatches: BTreeSet<[u32; 4]> = palette
            .names()
            .filter_map(|name| palette.get(name))
            .map(|swatch| swatch.linear().map(f32::to_bits))
            .collect();
        let homes: BTreeSet<&str> = (0..LOOKS)
            .flat_map(|look| {
                [Home::Hut, Home::House, Home::Townhouse].map(|home| home.in_look(look).model())
            })
            .collect();
        assert_eq!(homes.len(), 15);
        let hole = palette.get("soft_black").unwrap().linear();
        for id in homes {
            let whole = crate::kit::build(find(id).unwrap(), &palette).0;
            assert!(!openings(&whole).is_empty(), "{id} has no door to board up");
            assert_eq!(forsaken(&whole, 0, 0, &palette), whole, "{id}");
            let steps: Vec<ReliefMesh> = (1..=FALLING)
                .map(|decay| forsaken(&whole, decay, 0, &palette))
                .collect();
            assert!(steps.windows(2).all(|pair| pair[0] != pair[1]), "{id}");
            let (low, high) = bounds(&whole);
            for now in &steps {
                assert!(now.positions.iter().flatten().all(|v| v.is_finite()));
                assert!(now
                    .colors
                    .iter()
                    .all(|c| swatches.contains(&c.map(f32::to_bits))));
                // It stays on its lot, on the ground and under its own roof.
                let (floor, top) = bounds(now);
                assert!(
                    floor[1] >= low[1] - 1e-3 && top[1] <= high[1] + 1e-3,
                    "{id}"
                );
                for k in [0, 2] {
                    assert!(
                        floor[k] >= low[k] - 0.03 && top[k] <= high[k] + 0.03,
                        "{id}"
                    );
                }
            }
            // The holes come with the third step, and more of them with the last.
            let holes = |mesh: &ReliefMesh| {
                mesh.indices
                    .chunks(3)
                    .filter(|tri| {
                        let i = tri[0] as usize;
                        mesh.colors[i] == hole && mesh.normals[i][1] > 0.45
                    })
                    .count()
            };
            let counted: Vec<usize> = steps.iter().map(holes).collect();
            assert!(
                counted[1] < counted[2] && counted[2] < counted[3],
                "{id}: {counted:?}"
            );
        }
    }
}
