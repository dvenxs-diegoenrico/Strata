//! Regenerates `data/art/palettes/strata_core_v1.json` (port of `make_palette.py`): the Art Bible §04 UI tokens, our
//! world / skin / hair / cloth ramps and the explicit dawn / sunset / night lighting partners of every colour.

use crate::canvas::pyround;
use crate::pyjson::{dumps, J};

const UI: [(&str, &str); 14] = [
    ("ink", "#171916"),
    ("soft_black", "#242722"),
    ("warm_charcoal", "#343832"),
    ("parchment", "#E7DDC9"),
    ("aged_paper", "#CFC0A5"),
    ("dust", "#A7A28E"),
    ("forest", "#68765B"),
    ("deep_forest", "#405443"),
    ("terracotta", "#B65A3C"),
    ("muted_blue", "#54758A"),
    ("brass", "#D0AE71"),
    ("pale_gold", "#E4C98D"),
    ("berry", "#8A5362"),
    ("bone", "#F2EBDD"),
];
const WORLD: [(&str, &str); 37] = [
    ("water_deep", "#2F4A5C"),
    ("water_mid", "#3E6277"),
    ("water_shallow", "#6C93A3"),
    ("water_foam", "#C9DAD6"),
    ("grass_dark", "#4F6347"),
    ("grass_mid", "#68765B"),
    ("grass_light", "#8B9A6B"),
    ("grass_hi", "#A9B57F"),
    ("leaf_dark", "#2E4034"),
    ("leaf_mid", "#405443"),
    ("leaf_light", "#5A7350"),
    ("sand_dark", "#B79F78"),
    ("sand_mid", "#D2BC8D"),
    ("sand_light", "#E4D3A8"),
    ("soil_dark", "#4A3426"),
    ("soil_mid", "#6B4A34"),
    ("soil_light", "#8A6446"),
    ("rock_dark", "#4A4D49"),
    ("rock_mid", "#6F716A"),
    ("rock_light", "#9A9A8E"),
    ("ash_dark", "#2B2A28"),
    ("ash_mid", "#4A4743"),
    ("lava_dark", "#8A3A26"),
    ("lava_hot", "#E08A4A"),
    ("wood_dark", "#4B3626"),
    ("wood_mid", "#7A5A3C"),
    ("wood_light", "#A47E52"),
    ("thatch_dark", "#8A7040"),
    ("thatch_mid", "#B59A5C"),
    ("plaster_shadow", "#B8AC92"),
    ("roof_dark", "#8A3F2A"),
    ("roof_light", "#C97A57"),
    ("road_dark", "#6B5F4C"),
    ("road_mid", "#8E8068"),
    ("road_light", "#B0A283"),
    ("window_glass", "#7FA3B0"),
    ("window_glass_lo", "#5F8797"),
];
/// (key, base, shade, light)
const SKIN: [(&str, &str, &str, &str); 6] = [
    ("a", "#F1CFA9", "#D2A47F", "#F8E2C6"),
    ("b", "#E0B088", "#BC8660", "#EDC9A6"),
    ("c", "#C58E63", "#9E6B45", "#D6A983"),
    ("d", "#A06E48", "#7D5035", "#B58662"),
    ("e", "#7A4F34", "#5A3624", "#92664A"),
    ("f", "#5A3A28", "#402719", "#70503C"),
];
const HAIR: [(&str, &str); 6] = [
    ("hair_black", "#1B1612"),
    ("hair_brown", "#3D2A1E"),
    ("hair_auburn", "#6B3A24"),
    ("hair_blond", "#B8934F"),
    ("hair_gray", "#A7A28E"),
    ("hair_white", "#E7DDC9"),
];
/// (key, light, mid, dark)
const CLOTH: [(&str, &str, &str, &str); 8] = [
    ("indigo", "#4A6A88", "#34506A", "#243A4E"),
    ("madder", "#C06A54", "#A04A38", "#783428"),
    ("ochre", "#D4B060", "#C09A48", "#946F2E"),
    ("moss", "#7E8C6E", "#68765B", "#4C5A44"),
    ("undyed", "#E4D9C0", "#D8CCB0", "#B8AC92"),
    ("berry", "#A66F7C", "#8A5362", "#64394A"),
    ("slate", "#6C8FA4", "#54758A", "#3E586A"),
    ("charcoal", "#4A4E48", "#343832", "#242722"),
];
const RAMPS: [(&str, &[&str]); 11] = [
    (
        "water",
        &["water_deep", "water_mid", "water_shallow", "water_foam"],
    ),
    (
        "grass",
        &["grass_dark", "grass_mid", "grass_light", "grass_hi"],
    ),
    ("forest", &["leaf_dark", "leaf_mid", "leaf_light"]),
    ("sand", &["sand_dark", "sand_mid", "sand_light"]),
    ("soil", &["soil_dark", "soil_mid", "soil_light"]),
    ("rock", &["rock_dark", "rock_mid", "rock_light", "bone"]),
    (
        "volcanic",
        &["ash_dark", "ash_mid", "lava_dark", "terracotta", "lava_hot"],
    ),
    ("wood", &["wood_dark", "wood_mid", "wood_light"]),
    ("thatch", &["thatch_dark", "thatch_mid", "brass"]),
    ("roof_tile", &["roof_dark", "terracotta", "roof_light"]),
    ("plaster", &["plaster_shadow", "aged_paper", "parchment"]),
];
const ROAD_RAMP: [&str; 3] = ["road_dark", "road_mid", "road_light"];

/// (state, channel multiply, tint colour, tint strength, contrast)
type Grade = (&'static str, [f64; 3], [f64; 3], f64, Contrast);
/// (pivot luma, gain, floor luma)
type Contrast = (f64, f64, f64);
const GRADE: [Grade; 3] = [
    (
        "dawn",
        [1.0, 0.97, 1.0],
        [240.0, 170.0, 165.0],
        0.13,
        (120.0, 1.05, 18.0),
    ),
    (
        "sunset",
        [1.0, 0.90, 0.80],
        [232.0, 128.0, 58.0],
        0.20,
        (118.0, 1.14, 24.0),
    ),
    (
        "night",
        [0.70, 0.76, 0.95],
        [46.0, 72.0, 134.0],
        0.14,
        (110.0, 1.5, 12.0),
    ),
];
const EMIS: [&str; 3] = ["lava_hot", "pale_gold", "lava_dark"];

fn rgb(h: &str) -> [f64; 3] {
    let p = |i: usize| i64::from_str_radix(&h[i..i + 2], 16).unwrap_or(0) as f64;
    [p(1), p(3), p(5)]
}
fn hexc(c: [f64; 3]) -> String {
    let ch = |v: f64| pyround(v).clamp(0, 255);
    format!("#{:02X}{:02X}{:02X}", ch(c[0]), ch(c[1]), ch(c[2]))
}

/// The palette file text exactly as `json.dump(out, indent=1)` wrote it (no trailing newline).
pub fn palette_json() -> String {
    let mut colors: Vec<(String, String)> = vec![];
    colors.extend(UI.iter().map(|(n, h)| (n.to_string(), h.to_string())));
    colors.extend(WORLD.iter().map(|(n, h)| (n.to_string(), h.to_string())));
    let mut skin = vec![];
    for (k, b, s, l) in SKIN {
        skin.push((format!("skin_{k}_light"), l.to_string()));
        skin.push((format!("skin_{k}"), b.to_string()));
        skin.push((format!("skin_{k}_shade"), s.to_string()));
    }
    let mut cloth = vec![];
    for (k, l, m, d) in CLOTH {
        cloth.push((format!("cloth_{k}_light"), l.to_string()));
        cloth.push((format!("cloth_{k}"), m.to_string()));
        cloth.push((format!("cloth_{k}_dark"), d.to_string()));
    }
    colors.extend(skin.iter().cloned());
    colors.extend(HAIR.iter().map(|(n, h)| (n.to_string(), h.to_string())));
    colors.extend(cloth.iter().cloned());
    let hex_of = |n: &str| {
        colors
            .iter()
            .find(|(k, _)| k == n)
            .map(|(_, h)| h.clone())
            .unwrap_or_default()
    };
    let mut ramps: Vec<(String, J)> = RAMPS
        .iter()
        .map(|(k, v)| (k.to_string(), J::strs(v)))
        .collect();
    ramps.push(("road".into(), J::strs(&ROAD_RAMP)));
    let mut lighting = vec![];
    for (st, m, tint, k, (piv, gain, floor)) in GRADE {
        let mut lit = vec![];
        for (n, h) in &colors {
            let c = rgb(h);
            let night = st == "night";
            let out = if night && EMIS.contains(&n.as_str()) {
                h.clone()
            } else if night && n == "window_glass" {
                hex_of("pale_gold")
            } else if night && n == "window_glass_lo" {
                hex_of("brass")
            } else {
                let base = [c[0] * m[0], c[1] * m[1], c[2] * m[2]];
                let lum = (0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]) / 255.0;
                let kk = if night {
                    k * (1.1 - 0.3 * lum)
                } else {
                    k * (1.15 - 0.5 * lum)
                };
                let col: Vec<f64> = (0..3)
                    .map(|i| base[i] * (1.0 - kk) + tint[i] * kk)
                    .collect();
                let l = 0.299 * col[0] + 0.587 * col[1] + 0.114 * col[2];
                let l2 = floor.max(piv + (l - piv) * gain);
                let f = l2 / l.max(1e-6);
                hexc([col[0] * f, col[1] * f, col[2] * f])
            };
            lit.push((n.clone(), J::Str(out)));
        }
        lighting.push((st.to_string(), J::Obj(lit)));
    }
    let group = |v: &[(String, String)]| J::Arr(v.iter().map(|(n, _)| J::s(n)).collect());
    let s = |v: &[(&str, &str)]| -> Vec<(String, String)> {
        v.iter()
            .map(|(n, h)| (n.to_string(), h.to_string()))
            .collect()
    };
    let out = J::Obj(vec![
        ("id".into(), J::s("strata_core_v1")),
        ("version".into(), J::Int(1)),
        ("notes".into(), J::s("UI tokens follow Visual Art Bible \u{a7}04. World/character ramps are production starting points; light comes from the top-left. Every pixel in every generated or hand-refined asset must be one of these hex values (or fully transparent).")),
        ("transparent".into(), J::s("#00000000")),
        ("groups".into(), J::Obj(vec![
            ("ui".into(), group(&s(&UI))), ("world".into(), group(&s(&WORLD))), ("skin".into(), group(&skin)),
            ("hair".into(), group(&s(&HAIR))), ("cloth".into(), group(&cloth)),
        ])),
        ("ramps".into(), J::Obj(ramps)),
        ("colors".into(), J::Obj(colors.iter().map(|(n, h)| (n.clone(), J::s(h))).collect())),
        ("lighting".into(), J::Obj(lighting)),
        ("default_time_of_day".into(), J::s("noon")),
    ]);
    dumps(&out, Some(1))
}
