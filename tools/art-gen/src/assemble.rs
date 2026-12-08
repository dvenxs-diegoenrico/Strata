//! Final stage of the build: island layout, scenes, the complete manifest and `asset_index.md`
//! (port of the tail of `pipeline.build` and `summary_table`).

use crate::island::build_island;
use crate::layout::build_layout;
use crate::pack::Packed;
use crate::palette::Palette;
use crate::pyjson::{dumps, J};
use crate::recipes::{parse_name, Recipes};
use crate::scenes::{build_scenes, check_scene};
use image::RgbaImage;
use std::collections::BTreeMap;

pub struct Built {
    /// Paths relative to `assets/packed` (sheets, data maps, LUTs, `scenes/*.png`).
    pub images: Vec<(String, RgbaImage)>,
    /// `island_layout.json`, `manifest.json`, `asset_index.md`.
    pub texts: Vec<(String, String)>,
}

pub fn assemble(rc: &Recipes, pal: &Palette, packed: Packed) -> Result<Built, String> {
    let Packed {
        mut images,
        mut manifest,
        sources,
    } = packed;
    let isl = build_island(&sources, "strata-island-a")?;
    let flip = manifest.get("flipbooks").cloned().unwrap_or(J::obj());
    let layout = build_layout(&isl, &rc.cast.characters, &rc.profs, &flip)?;
    let count = |k: &str| layout.get(k).map(|v| v.items().len() as i64).unwrap_or(0);
    manifest.set(
        "island_layout",
        J::Obj(vec![
            ("file".into(), J::s("island_layout.json")),
            (
                "size".into(),
                layout.get("size").cloned().unwrap_or(J::Null),
            ),
            (
                "tile_px".into(),
                layout.get("tile_px").cloned().unwrap_or(J::Null),
            ),
            ("buildings".into(), J::Int(count("buildings"))),
            ("villagers".into(), J::Int(count("villagers"))),
            ("professions".into(), J::Int(count("professions"))),
            ("props".into(), J::Int(count("props"))),
        ]),
    );
    let mut entries = vec![];
    for s in build_scenes(&sources, pal, &rc.cast.characters, &isl)? {
        let [_, culture, era, variant, state] = parse_name(&s.id)?;
        let palette = check_scene(&s, pal)?;
        entries.push(J::Obj(vec![
            ("id".into(), J::s(&s.id)),
            ("file".into(), J::Str(format!("scenes/{}.png", s.id))),
            (
                "pixels".into(),
                J::ints(&[s.image.width() as i64, s.image.height() as i64]),
            ),
            ("category".into(), J::s("scene")),
            ("culture_biome".into(), J::Str(culture)),
            ("era".into(), J::Str(era)),
            ("variant".into(), J::Str(variant)),
            ("state".into(), J::Str(state)),
            ("tile_size".into(), J::Int(24)),
            ("palette".into(), J::strs(&palette)),
            ("details".into(), s.meta),
        ]));
        images.push((format!("scenes/{}.png", s.id), s.image));
    }
    manifest.set("scenes", J::Arr(entries));
    let index = summary_table(&manifest)? + "\n";
    let texts = vec![
        (
            "island_layout.json".to_string(),
            dumps(&layout, None) + "\n",
        ),
        (
            "manifest.json".to_string(),
            dumps(&manifest, Some(1)) + "\n",
        ),
        ("asset_index.md".to_string(), index),
    ];
    Ok(Built { images, texts })
}

pub fn summary_table(m: &J) -> Result<String, String> {
    let need = |j: &J, k: &str| {
        j.get(k)
            .cloned()
            .ok_or_else(|| format!("manifest without {k}"))
    };
    let assets = need(m, "assets")?;
    let rows = assets.items();
    let w = rows
        .iter()
        .map(|r| r.get("id").map(|i| i.str().chars().count()).unwrap_or(0))
        .max()
        .unwrap_or(0);
    let mut lines = vec![
        format!(
            "{:<w$}  {:<9}  {:>4}  {:>4}  {:<6}  {:<13}",
            "ASSET ID", "SHEET", "X", "Y", "SIZE", "SOURCE"
        ),
        format!(
            "{}  {}  {}  {}  {}  {}",
            "-".repeat(w),
            "-".repeat(9),
            "-".repeat(4),
            "-".repeat(4),
            "-".repeat(6),
            "-".repeat(13)
        ),
    ];
    let mut by: BTreeMap<String, i64> = BTreeMap::new();
    for r in rows {
        let g = |k: &str| r.get(k).cloned().unwrap_or(J::Null);
        let sheet = g("sheet");
        let sheet = sheet.str().strip_suffix(".png").unwrap_or("");
        let size = format!("{}x{}", g("w").int(), g("h").int());
        lines.push(format!(
            "{:<w$}  {:<9}  {:>4}  {:>4}  {:<6}  {:<13}",
            g("id").str(),
            sheet,
            g("x").int(),
            g("y").int(),
            size,
            g("source").str()
        ));
        *by.entry(g("category").str().to_string()).or_default() += 1;
    }
    lines.push(String::new());
    let scenes = m
        .get("scenes")
        .map(|s| s.items().to_vec())
        .unwrap_or_default();
    if !scenes.is_empty() {
        lines.push("SCENES (assets/packed/scenes/)".into());
        for s in &scenes {
            let px = s
                .get("pixels")
                .map(|p| p.items().to_vec())
                .unwrap_or_default();
            let b = s
                .get("details")
                .and_then(|d| d.get("buildings"))
                .map(|b| b.int().to_string())
                .unwrap_or_default();
            lines.push(format!(
                "  {:<52} {}x{} px  {} buildings",
                s.get("id").map(|i| i.str()).unwrap_or(""),
                px[0].int(),
                px[1].int(),
                b
            ));
        }
        lines.push(String::new());
    }
    if let Some(l) = m.get("palette_lut") {
        let segs: Vec<String> = l
            .get("segments")
            .map(|s| {
                s.entries()
                    .iter()
                    .map(|(k, v)| format!("{k}={}", v.get("count").map(|c| c.int()).unwrap_or(0)))
                    .collect()
            })
            .unwrap_or_default();
        let sz = |k: &str, sub: Option<&str>| -> (i64, i64) {
            let j = m
                .get(k)
                .and_then(|v| if let Some(s) = sub { v.get(s) } else { Some(v) });
            let a = j
                .and_then(|v| v.get("size"))
                .map(|s| s.items().to_vec())
                .unwrap_or_default();
            (
                a.first().map(|x| x.int()).unwrap_or(0),
                a.get(1).map(|x| x.int()).unwrap_or(0),
            )
        };
        let (l3, nm) = (
            sz("palette_lut_3d", None),
            sz("data_maps", Some("sprites_normal")),
        );
        lines.push(format!(
            "SHADER DATA  palette_lut_3d.png {}x{}; palette_lut.png {}x1 ({}); sprites_normal.png {}x{}; island_layout.json",
            l3.0, l3.1, l.get("width").map(|x| x.int()).unwrap_or(0), segs.join(", "), nm.0, nm.1
        ));
        lines.push(String::new());
    }
    let cats: Vec<String> = by.iter().map(|(k, v)| format!("{k}={v}")).collect();
    lines.push(format!("TOTAL {} assets ({})", rows.len(), cats.join(", ")));
    for (_, v) in need(m, "sheets")?.entries() {
        let size = v
            .get("size")
            .map(|s| s.items().to_vec())
            .unwrap_or_default();
        let layout = if v.get("layout").map(|l| l.str()) == Some("grid") {
            let cell = v
                .get("cell")
                .map(|c| c.items().to_vec())
                .unwrap_or_default();
            format!(
                "{}x{} cells, {} columns",
                cell[0].int(),
                cell[1].int(),
                v.get("columns").map(|c| c.int()).unwrap_or(0)
            )
        } else {
            "shelf-packed (mixed sizes)".to_string()
        };
        lines.push(format!(
            "  {}: {}x{} px, {}",
            v.get("file").map(|f| f.str()).unwrap_or(""),
            size[0].int(),
            size[1].int(),
            layout
        ));
    }
    Ok(lines.join("\n"))
}

/// Compare a build with the committed `assets/packed`: images pixel for pixel, texts byte for byte.
/// Returns the number of files compared.
pub fn check_committed(repo: &std::path::Path, built: &Built) -> Result<usize, String> {
    for (name, im) in &built.images {
        let path = repo.join("assets/packed").join(name);
        let want = image::open(&path)
            .map_err(|e| format!("{}: {e}", path.display()))?
            .to_rgba8();
        if im.dimensions() != want.dimensions() {
            return Err(format!("{name}: tamaño distinto"));
        }
        let diff = im
            .pixels()
            .zip(want.pixels())
            .filter(|(a, b)| a != b)
            .count();
        if diff > 0 {
            return Err(format!("{name}: {diff} píxeles distintos"));
        }
    }
    for (name, text) in &built.texts {
        let want = std::fs::read_to_string(repo.join("assets/packed").join(name))
            .map_err(|e| format!("{name}: {e}"))?;
        if *text != want {
            let at = text
                .bytes()
                .zip(want.bytes())
                .position(|(a, b)| a != b)
                .unwrap_or(text.len().min(want.len()));
            let ctx = |t: &str| {
                t.get(at.saturating_sub(100)..(at + 140).min(t.len()))
                    .unwrap_or("")
                    .to_string()
            };
            return Err(format!(
                "{name} difiere en el byte {at}:\n  generado: {}\n  guardado: {}",
                ctx(text),
                ctx(&want)
            ));
        }
    }
    Ok(built.images.len() + built.texts.len())
}
