//! The 40x30 volcanic island (port of `scenes.generate_island` / `build_island`): materials, river, roads and the exact
//! tile + flip/rotation pasted into every cell, so the 2D scenes and the 3D viewer share one source of truth.

use crate::rng::{seeded_rng, PyRandom};
use image::RgbaImage;
use std::collections::{BTreeMap, BTreeSet, HashSet};

pub const W: usize = 40;
pub const H: usize = 30;
pub const TS: u32 = 24;
pub const VOLCANO: (i32, i32) = (15, 10);
pub const VILLAGE: (i32, i32, i32, i32) = (11, 16, 30, 26);

pub type Pt = (i32, i32);

pub fn base(m: &str) -> Option<&'static str> {
    Some(match m {
        "deep" => "water_coastal_origins_deep-a_base",
        "shallow" => "water_coastal_origins_shallow-a_base",
        "sand" => "terrain_coastal_origins_beach-a_base",
        "grass" => "terrain_woodland_origins_meadow-a_base",
        "forest" => "vegetation_woodland_origins_forest-a_base",
        "rock" => "terrain_highland_origins_mountain-a_base",
        "fertile" => "terrain_farmland_village_fertile-a_base",
        "ash" => "terrain_volcanic_origins_ash-a_base",
        "lava" => "terrain_volcanic_origins_lava-a_base",
        _ => return None,
    })
}

fn trans(m: &str, nb: &str) -> Option<&'static str> {
    Some(match (m, nb) {
        ("grass", "sand") => "terrain_coastal_origins_grass-sand_base",
        ("sand", "shallow") => "terrain_coastal_origins_sand-shallow_base",
        ("shallow", "deep") => "water_coastal_origins_shallow-deep_base",
        ("grass", "forest") => "vegetation_woodland_origins_grass-forest_base",
        ("grass", "rock") => "terrain_highland_origins_grass-rock_base",
        ("grass", "fertile") => "terrain_farmland_village_grass-fertile_base",
        ("ash", "grass") => "terrain_volcanic_origins_ash-grass_base",
        ("ash", "lava") => "terrain_volcanic_origins_lava-edge_base",
        _ => return None,
    })
}

/// A flip or rotation, named like Pillow's transposes (`Rot90` turns counter-clockwise).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Op {
    FlipX,
    FlipY,
    Rot90,
    Rot180,
    Rot270,
}

pub fn apply_ops(im: &RgbaImage, ops: &[Op]) -> RgbaImage {
    use image::imageops as io;
    let mut out = im.clone();
    for o in ops {
        out = match o {
            Op::FlipX => io::flip_horizontal(&out),
            Op::FlipY => io::flip_vertical(&out),
            Op::Rot90 => io::rotate270(&out), // the image crate's names are clockwise
            Op::Rot180 => io::rotate180(&out),
            Op::Rot270 => io::rotate90(&out),
        };
    }
    out
}

/// Source-tile corner (TL=0, TR=1, BR=2, BL=3) that lands on each output corner [TL, TR, BR, BL].
pub fn uv_corners(ops: &[Op]) -> [i64; 4] {
    let mut probe = RgbaImage::new(2, 2);
    for ((x, y), v) in [((0, 0), 0u8), ((1, 0), 1), ((1, 1), 2), ((0, 1), 3)] {
        probe.put_pixel(x, y, image::Rgba([v, 0, 0, 255]));
    }
    let p = apply_ops(&probe, ops);
    [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(x, y)| p.get_pixel(x, y)[0] as i64)
}

struct Noise {
    cell: f64,
    lat: Vec<Vec<f64>>,
}

impl Noise {
    fn new(rng: &mut PyRandom, cell: usize) -> Self {
        let (gw, gh) = ((W + 40) / cell + 3, (H + 40) / cell + 3);
        let lat = (0..gh)
            .map(|_| (0..gw).map(|_| rng.random()).collect())
            .collect();
        Noise {
            cell: cell as f64,
            lat,
        }
    }
    fn at(&self, x: i32, y: i32) -> f64 {
        let (fx, fy) = (x as f64 / self.cell, y as f64 / self.cell);
        let (x0, y0) = (fx as usize, fy as usize);
        let (tx, ty) = (fx - x0 as f64, fy - y0 as f64);
        let (tx, ty) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
        let l = &self.lat;
        let a = l[y0][x0] * (1.0 - tx) + l[y0][x0 + 1] * tx;
        let b = l[y0 + 1][x0] * (1.0 - tx) + l[y0 + 1][x0 + 1] * tx;
        a * (1.0 - ty) + b * ty
    }
}

pub type Materials = Vec<Vec<&'static str>>;

pub fn generate_island(seed: &str) -> (Materials, Vec<Pt>) {
    let mut rng = seeded_rng(&[seed]);
    let n1 = Noise::new(&mut rng, 7);
    let n2 = Noise::new(&mut rng, 3);
    let n3 = Noise::new(&mut rng, 5);
    let (vx0, vy0, vx1, vy1) = VILLAGE;
    let mut mat: Materials = vec![vec![""; W]; H];
    for y in 0..H as i32 {
        for x in 0..W as i32 {
            let (dx, dy) = ((x as f64 - 20.5) / 19.0, (y as f64 - 15.0) / 13.5);
            let r = dx.hypot(dy);
            let mut h = 1.0 - r.powf(1.7) + (n1.at(x, y) - 0.5) * 0.55 + (n2.at(x, y) - 0.5) * 0.18;
            let dv = ((x - VOLCANO.0) as f64).hypot((y - VOLCANO.1) as f64);
            h += (1.0 - dv / 8.5).max(0.0) * 0.55;
            if (vx0 - 1..=vx1 + 3).contains(&x) && (vy0 - 2..=vy1).contains(&y) {
                h = h.max(0.45);
            }
            mat[y as usize][x as usize] = if h < 0.10 {
                "deep"
            } else if h < 0.22 {
                "shallow"
            } else if h < 0.30 {
                "sand"
            } else if dv < 1.7 {
                "lava"
            } else if dv < 3.1 {
                "ash"
            } else if dv < 6.4 || h > 0.92 {
                "rock"
            } else if n3.at(x, y) > 0.60 && h > 0.42 {
                "forest"
            } else {
                "grass"
            };
        }
    }
    let set =
        |mat: &mut Materials, x: i32, y: i32, m: &'static str| mat[y as usize][x as usize] = m;
    for y in vy0 - 1..vy1 + 2 {
        for x in vx0 - 1..vx1 + 3 {
            if [
                "deep", "shallow", "rock", "forest", "ash", "lava", "fertile",
            ]
            .contains(&mat[y as usize][x as usize])
            {
                set(&mut mat, x, y, "grass");
            }
        }
    }
    for x in vx0 - 2..vx1 + 4 {
        if mat[(vy1 + 1) as usize][x as usize] == "grass" {
            set(&mut mat, x, vy1 + 1, "sand");
        }
    }
    for y in [24, 25] {
        for x in 12..20 {
            set(&mut mat, x, y, "fertile");
        }
    }
    let mut path: Vec<Pt> = (13..16).map(|y| (24, y)).collect();
    path.extend((25..32).map(|x| (x, 15)));
    path.extend((16..H as i32).map(|y| (31, y)));
    let mut river = vec![];
    for (x, y) in path {
        if ["deep", "shallow"].contains(&mat[y as usize][x as usize]) {
            break;
        }
        river.push((x, y));
    }
    for &(x, y) in &river {
        set(&mut mat, x, y, "river");
    }
    for y in 0..H as i32 {
        for x in 0..W as i32 {
            let inside = (vx0 - 2..=vx1 + 4).contains(&x) && (vy0 - 3..=vy1 + 2).contains(&y);
            if mat[y as usize][x as usize] == "grass" && !inside && n3.at(x + 17, y + 5) > 0.70 {
                set(&mut mat, x, y, "forest");
            }
        }
    }
    (mat, river)
}

pub struct Island {
    pub ground: RgbaImage,
    pub materials: Materials,
    pub river: Vec<Pt>,
    pub road: BTreeSet<Pt>,
    pub bridge: BTreeSet<Pt>,
    /// (tile id, ops, kind) for every cell, row-major.
    pub cells: Vec<(String, Vec<Op>, &'static str)>,
}

pub fn build_island(images: &BTreeMap<String, RgbaImage>, seed: &str) -> Result<Island, String> {
    let mut rng = seeded_rng(&[seed, "tiles"]);
    let (mut mat, river) = generate_island(seed);
    let rset: HashSet<Pt> = river.iter().copied().collect();
    let mut ground = RgbaImage::new(W as u32 * TS, H as u32 * TS);
    let mut cells = vec![];
    let (vx0, _vy0, _vx1, _vy1) = VILLAGE;
    let mut road: BTreeSet<Pt> = (vx0 + 1..33)
        .map(|x| (x, 21))
        .chain((17..24).map(|y| (20, y)))
        .collect();
    let bridge: BTreeSet<Pt> = rset.iter().filter(|p| road.contains(p)).copied().collect();
    road.retain(|p| !rset.contains(p) || bridge.contains(p));
    for x in [31usize, 32] {
        if ["deep", "shallow"].contains(&mat[21][x]) {
            mat[21][x] = "grass";
        }
    }
    let at = |mat: &Materials, x: i32, y: i32| -> &'static str {
        if (0..W as i32).contains(&x) && (0..H as i32).contains(&y) {
            mat[y as usize][x as usize]
        } else {
            "deep"
        }
    };
    for y in 0..H as i32 {
        for x in 0..W as i32 {
            let m = mat[y as usize][x as usize];
            let (tid, ops, kind): (String, Vec<Op>, &'static str);
            if rset.contains(&(x, y)) {
                let nb = |dx: i32, dy: i32| rset.contains(&(x + dx, y + dy));
                let (n, s, e, w) = (nb(0, -1), nb(0, 1), nb(1, 0), nb(-1, 0));
                let mut o = vec![];
                let t = if ((n || s) && !(e || w)) || (n && s) {
                    "water_riverine_origins_river-ns_base"
                } else if (e || w) && !(n || s) {
                    "water_riverine_origins_river-ew_base"
                } else {
                    if s && e {
                        o = vec![Op::FlipY];
                    } else if n && w {
                        o = vec![Op::FlipX];
                    } else if s && w {
                        o = vec![Op::Rot180];
                    }
                    "water_riverine_origins_river-bend-ne_base"
                };
                (tid, ops, kind) = if bridge.contains(&(x, y)) {
                    (
                        "prop_riverine_village_bridge-ew_intact".to_string(),
                        vec![],
                        "bridge",
                    )
                } else {
                    (t.to_string(), o, "river")
                };
            } else if road.contains(&(x, y)) {
                let (n, s, e, w) = (
                    road.contains(&(x, y - 1)),
                    road.contains(&(x, y + 1)),
                    road.contains(&(x + 1, y)),
                    road.contains(&(x - 1, y)),
                );
                let cnt = n as i32 + s as i32 + e as i32 + w as i32;
                let mut o = vec![];
                let t = if cnt >= 3 {
                    "terrain_riverine_village_road-cross_intact"
                } else if (n && s) || (cnt == 1 && (n || s)) {
                    "terrain_riverine_village_road-ns_intact"
                } else if (e && w) || cnt == 1 {
                    "terrain_riverine_village_road-ew_intact"
                } else {
                    if s && w {
                        o = vec![Op::FlipX];
                    } else if n && e {
                        o = vec![Op::FlipY];
                    } else if n && w {
                        o = vec![Op::Rot180];
                    }
                    "terrain_riverine_village_road-bend-se_intact"
                };
                (tid, ops, kind) = (t.to_string(), o, "road");
            } else {
                let mut found: Option<(&str, Vec<Op>)> = None;
                for (dx, dy, rot) in [
                    (0, -1, None),
                    (1, 0, Some(Op::Rot270)),
                    (0, 1, Some(Op::Rot180)),
                    (-1, 0, Some(Op::Rot90)),
                ] {
                    let nm = if rset.contains(&(x + dx, y + dy)) {
                        "river"
                    } else {
                        at(&mat, x + dx, y + dy)
                    };
                    if let Some(t) = trans(m, nm).filter(|_| nm != m) {
                        found = Some((t, rot.into_iter().collect()));
                        break;
                    }
                }
                let (t, o) = match found {
                    Some(f) => f,
                    None => {
                        // Python builds the whole dict, so the forest entry draws a number for every cell here.
                        let forest_b = rng.random() < 0.25;
                        let near_volcano =
                            ((x - VOLCANO.0) as f64).hypot((y - VOLCANO.1) as f64) < 4.6;
                        let alt = match m {
                            "rock" if near_volcano && (x * 5 + y * 3) % 3 == 0 => {
                                Some("terrain_highland_origins_mountain-b_base")
                            }
                            "rock" if (x * 7 + y * 13) % 5 == 0 => {
                                Some("terrain_highland_origins_mountain-a_base")
                            }
                            "rock" => Some("terrain_highland_origins_scree-a_base"),
                            "forest" if forest_b => {
                                Some("vegetation_woodland_origins_forest-b_base")
                            }
                            "fertile" if (x + y) % 3 == 0 => {
                                Some("terrain_farmland_village_fertile-b_base")
                            }
                            _ => None,
                        };
                        let t = alt
                            .or(base(m))
                            .ok_or_else(|| format!("no base tile for {m}"))?;
                        let flip = ["deep", "shallow", "grass", "sand", "ash", "rock"].contains(&m)
                            && rng.random() < 0.5;
                        (t, if flip { vec![Op::FlipX] } else { vec![] })
                    }
                };
                (tid, ops, kind) = (t.to_string(), o, "terrain");
            }
            let src = images
                .get(&tid)
                .ok_or_else(|| format!("island needs missing tile {tid}"))?;
            image::imageops::replace(
                &mut ground,
                &apply_ops(src, &ops),
                (x as u32 * TS) as i64,
                (y as u32 * TS) as i64,
            );
            cells.push((tid, ops, kind));
        }
    }
    Ok(Island {
        ground,
        materials: mat,
        river,
        road,
        bridge,
        cells,
    })
}
