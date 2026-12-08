//! `island_layout.json` for the 3D viewer (port of `scenes.build_layout`, `scatter_props`, `build_emitters`).

use crate::character::Character;
use crate::chargen::Professions;
use crate::island::uv_corners;
use crate::island::{Island, Pt, H, TS, VILLAGE, VOLCANO, W};
use crate::pyjson::J;
use crate::rng::seeded_rng;
use std::collections::{BTreeMap, HashSet};

pub const VARIANT_ID: [(&str, &str); 8] = [
    ("house-a", "building_coastal_village_house-a"),
    ("house-b", "building_highland_village_house-b"),
    ("house-c", "building_riverine_village_house-c"),
    ("house-d", "building_ashland_village_house-d"),
    ("market-a", "building_harbor_town_market-a"),
    ("workshop-a", "building_highland_town_workshop-a"),
    ("farm-a", "building_terraced_village_farm-a"),
    ("civic-a", "building_riverine_institutions_civic-a"),
];
pub fn variant_id(v: &str) -> &'static str {
    VARIANT_ID
        .iter()
        .find(|(k, _)| *k == v)
        .map(|(_, id)| *id)
        .unwrap_or("")
}

/// (tile x, tile y, variant, state): the buildings along the main street and lane.
pub const VILLAGE_LAYOUT: [(i32, i32, &str, &str); 19] = [
    (12, 20, "house-a", "intact"),
    (13, 20, "house-b", "intact"),
    (14, 20, "workshop-a", "intact"),
    (15, 20, "house-c", "intact"),
    (17, 20, "market-a", "intact"),
    (18, 20, "house-a", "intact"),
    (22, 20, "house-d", "damaged"),
    (23, 20, "house-b", "intact"),
    (24, 20, "house-c", "intact"),
    (12, 22, "house-c", "construction"),
    (13, 22, "house-d", "intact"),
    (14, 22, "house-a", "intact"),
    (16, 22, "house-b", "intact"),
    (17, 22, "house-c", "intact"),
    (22, 22, "civic-a", "intact"),
    (23, 22, "house-a", "intact"),
    (15, 18, "house-b", "intact"),
    (22, 18, "house-c", "intact"),
    (14, 24, "farm-a", "intact"),
];
/// (tile x, tile y, character id, action): villagers on the streets.
pub const VILLAGE_FOLK: [(i32, i32, &str, &str); 12] = [
    (14, 21, "mara", "walking-a"),
    (16, 21, "tomas", "carrying"),
    (18, 21, "sela", "socializing"),
    (19, 21, "odo", "arguing"),
    (21, 21, "hale", "walking-b"),
    (23, 21, "nia", "celebrating"),
    (20, 19, "kerr", "eating"),
    (25, 21, "zuri", "walking-a"),
    (19, 23, "lumi", "grieving"),
    (24, 23, "yara", "illness"),
    (18, 17, "iven", "carrying"),
    (27, 21, "brann", "walking-c"),
];
const PROFESSIONS: [(i32, i32, &str); 6] = [
    (30, 22, "fisher"),
    (16, 25, "farmer"),
    (14, 19, "smith"),
    (21, 19, "healer"),
    (17, 19, "merchant"),
    (22, 21, "priest"),
];
const BOAT_LANES: [((f64, f64), (f64, f64)); 4] = [
    ((1.5, 3.5), (1.5, 26.5)),
    ((4.5, 0.5), (36.5, 0.5)),
    ((2.5, 28.6), (16.5, 28.6)),
    ((37.5, 22.5), (38.6, 28.6)),
];
const GULL_LOOPS: [(f64, f64, f64, f64); 3] = [
    (33.0, 24.0, 2.6, 4.2),
    (20.0, 20.5, 4.5, 5.0),
    (8.0, 27.0, 3.0, 4.6),
];
const LANTERNS: [Pt; 6] = [(12, 21), (17, 21), (20, 22), (24, 21), (28, 21), (20, 19)];
const CHIMNEY: [&str; 3] = ["house-b", "house-d", "workshop-a"];

fn prop_id(kind: &str) -> &'static str {
    match kind {
        "tree-a" => "vegetation_woodland_origins_tree-a_base",
        "tree-b" => "vegetation_woodland_origins_tree-b_base",
        "palm" => "vegetation_coastal_origins_palm-a_base",
        "shrub-a" => "vegetation_woodland_origins_shrub-a_base",
        "shrub-b" => "vegetation_woodland_origins_shrub-b_base",
        "reeds" => "vegetation_riverine_origins_reeds-a_base",
        "rock-a" => "prop_volcanic_origins_rock-a_intact",
        "rock-b" => "prop_volcanic_origins_rock-b_intact",
        "crate" => "prop_harbor_town_crate-a_intact",
        "barrel" => "prop_harbor_town_barrel-a_intact",
        _ => "prop_terraced_village_haystack-a_intact",
    }
}
const PROP_ANCHORS: [(&str, i32, i32, f64, f64); 9] = [
    ("crate", 16, 20, 0.30, 0.66),
    ("barrel", 16, 20, 0.74, 0.42),
    ("crate", 13, 19, 0.38, 0.62),
    ("barrel", 21, 22, 0.52, 0.55),
    ("barrel", 15, 19, 0.30, 0.70),
    ("crate", 19, 22, 0.62, 0.48),
    ("haystack", 19, 24, 0.55, 0.60),
    ("haystack", 11, 24, 0.40, 0.55),
    ("crate", 21, 19, 0.70, 0.40),
];

/// Python `round(x, n)`.
pub fn round_to(x: f64, n: usize) -> f64 {
    format!("{x:.n$}").parse().unwrap_or(x)
}

fn prop(kind: &str, x: f64, y: f64, s: f64) -> J {
    J::Obj(vec![
        ("sprite".into(), J::s(prop_id(kind))),
        ("x".into(), J::Float(x)),
        ("y".into(), J::Float(y)),
        ("s".into(), J::Float(s)),
        ("kind".into(), J::s(kind)),
    ])
}

pub fn scatter_props(isl: &Island, blocked: &HashSet<Pt>) -> J {
    let mut rng = seeded_rng(&["strata-props"]);
    let mat = &isl.materials;
    let river: HashSet<Pt> = isl.river.iter().copied().collect();
    let road: HashSet<Pt> = isl.road.iter().chain(isl.bridge.iter()).copied().collect();
    let (vx0, vy0, vx1, vy1) = VILLAGE;
    let in_map = |x: i32, y: i32| (0..W as i32).contains(&x) && (0..H as i32).contains(&y);
    let m_at = |x: i32, y: i32| mat[y as usize][x as usize];
    let is_water = |x: i32, y: i32| {
        in_map(x, y) && (["deep", "shallow"].contains(&m_at(x, y)) || river.contains(&(x, y)))
    };
    let near = |x: i32, y: i32, pred: &dyn Fn(i32, i32) -> bool, r: i32| {
        (-r..=r).any(|dx| (-r..=r).any(|dy| (dx != 0 || dy != 0) && pred(x + dx, y + dy)))
    };
    let mut out: Vec<J> = vec![];
    for (kind, x, y, ox, oy) in PROP_ANCHORS {
        out.push(prop(
            kind,
            x as f64 + ox,
            y as f64 + oy,
            if kind != "haystack" { 0.8 } else { 1.05 },
        ));
    }
    macro_rules! add {
        ($kind:expr, $x:expr, $y:expr, $scale:expr) => {{
            let kind: &str = $kind;
            let ox = 0.18 + rng.random() * 0.64;
            let oy = 0.18 + rng.random() * 0.64;
            let s = round_to($scale * (0.9 + rng.random() * 0.25), 3);
            out.push(prop(
                kind,
                round_to($x as f64 + ox, 3),
                round_to($y as f64 + oy, 3),
                s,
            ));
        }};
    }
    for y in 0..H as i32 {
        for x in 0..W as i32 {
            if blocked.contains(&(x, y)) || road.contains(&(x, y)) || river.contains(&(x, y)) {
                continue;
            }
            let m = m_at(x, y);
            let r = rng.random();
            let in_village = (vx0..=vx1).contains(&x) && (vy0..=vy1).contains(&y);
            let ring =
                !in_village && (vx0 - 4..=vx1 + 4).contains(&x) && (vy0 - 4..=vy1 + 3).contains(&y);
            let edge_band =
                in_village && (x <= vx0 + 1 || x >= vx1 - 1 || y <= vy0 + 1 || y >= vy1 - 1);
            let shore = near(x, y, &is_water, 1);
            let river_near = near(x, y, &|a, b| river.contains(&(a, b)), 1);
            if m == "forest" {
                if r < 0.72 {
                    let k = if rng.random() < 0.3 {
                        "tree-b"
                    } else {
                        "tree-a"
                    };
                    add!(k, x, y, 1.15);
                }
                if rng.random() < 0.18 {
                    add!("shrub-a", x, y, 0.8);
                }
            } else if ((m == "grass" || m == "fertile") && shore || (m == "sand" && river_near))
                && r < 0.34
            {
                add!("reeds", x, y, 0.9);
            } else if m == "sand" {
                if r < 0.14
                    && near(
                        x,
                        y,
                        &|a, b| in_map(a, b) && ["deep", "shallow"].contains(&m_at(a, b)),
                        2,
                    )
                {
                    add!("palm", x, y, 1.2);
                } else if r < 0.18 {
                    add!("rock-a", x, y, 0.7);
                }
            } else if m == "grass" {
                if edge_band {
                    if r < 0.30 {
                        let k = rng.choice(&["tree-a", "tree-b", "shrub-a", "shrub-b"]);
                        add!(k, x, y, 1.0);
                    }
                } else if in_village {
                    if r < 0.025 {
                        let k = rng.choice(&["shrub-a", "shrub-b"]);
                        add!(k, x, y, 0.8);
                    }
                } else if ring {
                    if r < 0.14 {
                        let k = rng.choice(&["tree-a", "tree-b", "tree-a"]);
                        add!(k, x, y, 1.1);
                    } else if r < 0.27 {
                        let k = rng.choice(&["shrub-a", "shrub-b"]);
                        add!(k, x, y, 0.85);
                    } else if r < 0.31 {
                        add!("rock-a", x, y, 0.75);
                    }
                } else if r < 0.07 {
                    let k = rng.choice(&["tree-a", "shrub-a", "shrub-b", "tree-b"]);
                    add!(k, x, y, 1.0);
                }
            } else if m == "rock" {
                if r < 0.22 {
                    let k = if rng.random() < 0.6 {
                        "rock-a"
                    } else {
                        "rock-b"
                    };
                    add!(k, x, y, 0.95);
                }
            } else if m == "ash" && r < 0.30 {
                add!("rock-b", x, y, 0.95);
            }
        }
    }
    J::Arr(out)
}

fn pts(v: &[Pt]) -> J {
    J::Arr(
        v.iter()
            .map(|&(x, y)| J::ints(&[x as i64, y as i64]))
            .collect(),
    )
}
fn fpair(a: f64, b: f64) -> J {
    J::floats(&[a, b])
}

fn emitters(isl: &Island, flipbooks: &J) -> J {
    let mut river = isl.river.clone();
    river.sort();
    let mut splash = vec![fpair(31.5, 21.1), fpair(30.7, 21.8), fpair(32.2, 20.6)];
    let tail = &river[river.len().saturating_sub(3)..];
    splash.extend(
        tail.iter()
            .map(|&(x, y)| fpair(x as f64 + 0.5, y as f64 + 0.9)),
    );
    let mut shore = vec![];
    for y in 0..H - 1 {
        for x in 0..W {
            if isl.materials[y][x] == "sand"
                && ["shallow", "deep"].contains(&isl.materials[y + 1][x])
            {
                shore.push((x, y));
            }
        }
    }
    let step = 1.max(shore.len() / 5);
    splash.extend(
        shore
            .iter()
            .step_by(step)
            .take(5)
            .map(|&(x, y)| fpair(x as f64 + 0.5, y as f64 + 1.0)),
    );
    let (vx, vy) = (VOLCANO.0 as f64, VOLCANO.1 as f64);
    let ash = [
        (0.3, 0.5),
        (1.1, -0.2),
        (-0.4, 0.1),
        (0.6, -0.9),
        (-0.9, 0.9),
    ]
    .map(|(a, b)| fpair(vx + a, vy + b));
    J::Obj(vec![
        ("splash".into(), J::Arr(splash)),
        ("ash".into(), J::Arr(ash.to_vec())),
        ("flipbooks".into(), flipbooks.clone()),
    ])
}

pub fn build_layout(
    isl: &Island,
    chars: &[Character],
    profs: &Professions,
    flipbooks: &J,
) -> Result<J, String> {
    let by_id: BTreeMap<&str, &Character> = chars.iter().map(|c| (c.id.as_str(), c)).collect();
    let (mut tiles, mut tindex, mut cells): (Vec<String>, BTreeMap<String, i64>, Vec<J>) =
        (vec![], BTreeMap::new(), vec![]);
    for (tid, ops, kind) in &isl.cells {
        if !tindex.contains_key(tid) {
            tindex.insert(tid.clone(), tiles.len() as i64);
            tiles.push(tid.clone());
        }
        let mut cell = vec![J::Int(tindex[tid])];
        cell.extend(uv_corners(ops).iter().map(|&c| J::Int(c)));
        cell.push(J::s(kind));
        cells.push(J::Arr(cell));
    }
    let states = ["intact", "construction", "damaged"];
    let buildings: Vec<J> = VILLAGE_LAYOUT
        .iter()
        .map(|&(x, y, v, st)| {
            J::Obj(vec![
                ("x".into(), J::Int(x as i64)),
                ("y".into(), J::Int(y as i64)),
                ("variant".into(), J::s(v)),
                ("state".into(), J::s(st)),
                (
                    "chimney".into(),
                    J::Bool(CHIMNEY.contains(&v) && st != "construction"),
                ),
                (
                    "sprites".into(),
                    J::Obj(
                        states
                            .iter()
                            .map(|s| (s.to_string(), J::Str(format!("{}_{s}", variant_id(v)))))
                            .collect(),
                    ),
                ),
            ])
        })
        .collect();
    let mut villagers = vec![];
    for &(x, y, cid, act) in &VILLAGE_FOLK {
        let c = by_id
            .get(cid)
            .ok_or_else(|| format!("unknown villager {cid}"))?;
        let pre = format!("character_{}_{}_{cid}", c.culture, c.era);
        villagers.push(J::Obj(vec![
            ("x".into(), J::Int(x as i64)),
            ("y".into(), J::Int(y as i64)),
            ("id".into(), J::s(cid)),
            ("action".into(), J::s(act)),
            ("sprite".into(), J::Str(format!("{pre}-adult_{act}"))),
            (
                "tall".into(),
                J::Obj(
                    ["idle", "walking-a", "walking-b"]
                        .iter()
                        .map(|st| (st.to_string(), J::Str(format!("{pre}-tall_{st}"))))
                        .collect(),
                ),
            ),
        ]));
    }
    let mut pros = vec![];
    for &(x, y, p) in &PROFESSIONS {
        let cid = &profs
            .professions
            .0
            .iter()
            .find(|(k, _)| k == p)
            .ok_or("unknown profession")?
            .1
            .showcase;
        let c = by_id.get(cid.as_str()).ok_or("unknown showcase")?;
        pros.push(J::Obj(vec![
            ("x".into(), J::Int(x as i64)),
            ("y".into(), J::Int(y as i64)),
            ("profession".into(), J::s(p)),
            (
                "sprite".into(),
                J::Str(format!("profession_{}_{}_{p}-{cid}_idle", c.culture, c.era)),
            ),
        ]));
    }
    let blocked: HashSet<Pt> = VILLAGE_LAYOUT
        .iter()
        .map(|b| (b.0, b.1))
        .chain(VILLAGE_FOLK.iter().map(|f| (f.0, f.1)))
        .chain(PROFESSIONS.iter().map(|p| (p.0, p.1)))
        .chain(LANTERNS.iter().copied())
        .collect();
    let props = scatter_props(isl, &blocked);
    let materials = J::Arr(isl.materials.iter().map(|r| J::strs(r)).collect());
    let mut road: Vec<Pt> = isl.road.iter().copied().collect();
    road.sort();
    let mut bridge: Vec<Pt> = isl.bridge.iter().copied().collect();
    bridge.sort();
    let boats: Vec<J> = BOAT_LANES
        .iter()
        .enumerate()
        .map(|(i, (a, b))| {
            J::Obj(vec![
                ("a".into(), fpair(a.0, a.1)),
                ("b".into(), fpair(b.0, b.1)),
                (
                    "speed".into(),
                    J::Float(round_to(0.55 + 0.12 * i as f64, 2)),
                ),
                ("phase".into(), J::Float(round_to(0.31 * i as f64, 2))),
            ])
        })
        .collect();
    let gulls: Vec<J> = GULL_LOOPS
        .iter()
        .enumerate()
        .map(|(i, &(cx, cy, r, alt))| {
            J::Obj(vec![
                ("cx".into(), J::Float(cx)),
                ("cy".into(), J::Float(cy)),
                ("r".into(), J::Float(r)),
                ("alt".into(), J::Float(alt)),
                ("speed".into(), J::Float(round_to(0.55 + 0.1 * i as f64, 2))),
                ("dir".into(), J::Int(if i % 2 == 0 { 1 } else { -1 })),
            ])
        })
        .collect();
    Ok(J::Obj(vec![
        ("version".into(), J::Int(1)), ("size".into(), J::ints(&[W as i64, H as i64])), ("tile_px".into(), J::Int(TS as i64)),
        ("volcano".into(), J::ints(&[VOLCANO.0 as i64, VOLCANO.1 as i64])),
        ("village".into(), J::ints(&[VILLAGE.0 as i64, VILLAGE.1 as i64, VILLAGE.2 as i64, VILLAGE.3 as i64])),
        ("props".into(), props), ("emitters".into(), emitters(isl, flipbooks)),
        ("materials".into(), materials), ("tiles".into(), J::strs(&tiles)),
        ("cell_format".into(), J::s("row-major [tile_index, uvTL, uvTR, uvBR, uvBL, kind]; uv* = source corner (TL=0,TR=1,BR=2,BL=3) on that output corner")),
        ("cells".into(), J::Arr(cells)), ("river".into(), pts(&isl.river)), ("road".into(), pts(&road)), ("bridge".into(), pts(&bridge)),
        ("buildings".into(), J::Arr(buildings)), ("villagers".into(), J::Arr(villagers)), ("professions".into(), J::Arr(pros)),
        ("lanterns".into(), pts(&LANTERNS)),
        ("boats".into(), J::Arr(boats)), ("gulls".into(), J::Arr(gulls)),
        ("element_sprites".into(), J::Obj(vec![
            ("boat".into(), J::s("prop_coastal_village_boat-a_base")), ("gull".into(), J::s("fauna_coastal_origins_gull-a")),
            ("smoke".into(), J::s("effect_volcanic_origins_smoke-a")),
        ])),
    ]))
}
