//! Packing and manifest (port of the `build` pack stage of `pipeline.py`): grid sheets, shelf sheets, data maps,
//! palette LUTs and the manifest entries. Island layout and scenes are appended by later stages.

use crate::lut::{palette_lut, palette_lut_3d};
use crate::normal::normal_sheet;
use crate::palette::Palette;
use crate::pyjson::J;
use crate::specs::{Recipes, Spec};
use crate::surface::surface_sheet;
use image::RgbaImage;
use std::collections::BTreeMap;
use std::path::Path;

const GRID_SHEETS: [(&str, u32); 4] = [
    ("sprites", 16),
    ("portraits", 8),
    ("icons", 16),
    ("sprites_tall", 12),
];
const SHELF_SHEETS: [(&str, u32); 2] = [("ui", 192), ("effects", 144)];
fn cell_px(sheet: &str) -> (u32, u32) {
    match sheet {
        "sprites" => (24, 24),
        "portraits" => (48, 48),
        "icons" => (16, 16),
        _ => (32, 48),
    }
}

const WALK_CYCLE: [&str; 4] = ["walking-a", "walking-c", "walking-b", "walking-d"];
const WALK_STRIDE_TILES: f64 = 0.6;
const WALK_SPEED_TILES: f64 = 1.9;
const NORMAL_ENCODING: &str = "rgb = n*0.5+0.5 (+x right, +y up, +z toward viewer); alpha = sprite alpha; solid tiles are flat (128,128,255)";
const SURFACE_ENCODING: &str = "R brush/strata detail (128 neutral); G edge wear (255 on convex highlights + rims); B contact shadow/AO (255 open); A sprite alpha";

fn access(cat: &str) -> Result<&'static str, String> {
    Ok(match cat {
        "effect" => "Weather is shown by streak/clump shape and motion direction, not colour alone; overlays stay sparse so tiles remain readable.",
        "terrain" => "Terrain type is carried by texture shape (waves, rows, ridges), not hue alone.",
        "water" => "Water is distinguished by wave/flow dashes and bank outlines, not colour alone.",
        "vegetation" => "Canopy clusters have a lit/shaded form so forest reads in grayscale.",
        "prop" => "Structure read by deck planks and railings; passable span is outlined.",
        "building" => "Roof profile and silhouette identify the building type; construction shows scaffold, damage shows breach/rubble - state is never colour alone.",
        "character" => "Identity via hair/headwear shape, body width, posture and props; age shown by proportions and cane.",
        "profession" => "Profession read by held tool and headwear silhouette; working state raises the tool.",
        "portrait" => "Emotion carried by brow angle, lids and mouth shape plus tear/sweat marks - not colour alone.",
        "icon" => "Category is carried by badge SHAPE (circle/square/octagon) and glyph silhouette; light fill + dark outline give strong grayscale contrast on both PARCHMENT and INK panels.",
        "ui" => "Panel type is distinguishable by edge decoration and header emblem, not colour alone; dark and light variants keep text-safe contrast.",
        "fauna" => "Wildlife reads by silhouette and wing pose (up/down frames), never colour alone.",
        "narrative" => "Seals and dividers are shape-coded (scalloped wax, ringed ink stamp, diamond rule, node-and-arrow chain); never colour alone.",
        _ => return Err(format!("no accessibility note for category {cat}")),
    })
}
fn layer(cat: &str) -> Result<&'static str, String> {
    Ok(match cat {
        "effect" => "weather_overlay",
        "terrain" | "water" => "ground",
        "vegetation" => "ground_overlay",
        "prop" | "building" => "structure",
        "character" | "profession" | "fauna" => "actor",
        "portrait" => "ui_portrait",
        "icon" => "ui_icon",
        "ui" => "ui_frame",
        "narrative" => "ui_document",
        _ => return Err(format!("no visual layer for category {cat}")),
    })
}

/// Python `round(x, 6)`: the correctly rounded decimal of the exact binary value.
fn r6(x: f64) -> f64 {
    format!("{x:.6}").parse().unwrap_or(x)
}

pub struct Packed {
    /// `assets/packed/<name>` -> image.
    pub images: Vec<(String, RgbaImage)>,
    /// Manifest up to `data_maps`; `island_layout` and `scenes` are appended after it.
    pub manifest: J,
    /// Packed sprite cells by asset id (the layout and scene stages compose from them).
    pub sources: BTreeMap<String, RgbaImage>,
}

struct Placed {
    sheet: &'static str,
    x: i32,
    y: i32,
    col: Option<i64>,
    row: Option<i64>,
}

fn used_hex(im: &RgbaImage) -> Vec<String> {
    let mut v: Vec<String> = im
        .pixels()
        .filter(|p| p[3] > 0)
        .map(|p| crate::palette::hex_str([p[0], p[1], p[2]]))
        .collect();
    v.sort();
    v.dedup();
    v
}

fn uv(x: i32, y: i32, w: i32, h: i32, sw: i32, sh: i32) -> J {
    J::floats(&[
        r6(x as f64 / sw as f64),
        r6(y as f64 / sh as f64),
        r6((x + w) as f64 / sw as f64),
        r6((y + h) as f64 / sh as f64),
    ])
}

pub fn pack(repo: &Path, rc: &Recipes, specs: &[Spec], pal: &Palette) -> Result<Packed, String> {
    // Source images: hand-refined PNGs always win over generated art.
    let mut imgs: Vec<(RgbaImage, &str)> = vec![];
    for s in specs {
        let gen = pal
            .to_image(&s.canvas)
            .map_err(|e| format!("{}: {e}", s.id))?;
        let refined = repo
            .join("assets/hand_refined")
            .join(format!("{}.png", s.id));
        if refined.exists() {
            let r = image::open(&refined)
                .map_err(|e| format!("{}: {e}", refined.display()))?
                .to_rgba8();
            imgs.push((r, "hand_refined"));
        } else {
            imgs.push((gen, "generated"));
        }
    }
    // Positions
    let mut place: Vec<Option<Placed>> = (0..specs.len()).map(|_| None).collect();
    let mut sheet_info = J::obj();
    let mut sheet_px: BTreeMap<&str, (i32, i32)> = BTreeMap::new();
    let mut sheets: BTreeMap<&str, RgbaImage> = BTreeMap::new();
    for (name, cols) in GRID_SHEETS {
        let group: Vec<usize> = (0..specs.len())
            .filter(|&i| specs[i].sheet == name)
            .collect();
        let (pw, ph) = cell_px(name);
        let rows = (group.len() as u32).div_ceil(cols);
        let mut im = RgbaImage::new(cols * pw, rows * ph);
        for (i, &si) in group.iter().enumerate() {
            let (col, row) = (i as u32 % cols, i as u32 / cols);
            image::imageops::replace(&mut im, &imgs[si].0, (col * pw) as i64, (row * ph) as i64);
            place[si] = Some(Placed {
                sheet: name,
                x: (col * pw) as i32,
                y: (row * ph) as i32,
                col: Some(col as i64),
                row: Some(row as i64),
            });
        }
        sheet_px.insert(name, (im.width() as i32, im.height() as i32));
        sheet_info.set(
            name,
            J::Obj(vec![
                ("file".into(), J::Str(format!("{name}.png"))),
                ("layout".into(), J::s("grid")),
                ("cell".into(), J::ints(&[pw as i64, ph as i64])),
                ("columns".into(), J::Int(cols as i64)),
                (
                    "size".into(),
                    J::ints(&[im.width() as i64, im.height() as i64]),
                ),
            ]),
        );
        sheets.insert(name, im);
    }
    for (name, width) in SHELF_SHEETS {
        let mut group: Vec<usize> = (0..specs.len())
            .filter(|&i| specs[i].sheet == name)
            .collect();
        if group.is_empty() {
            continue;
        }
        group.sort_by_key(|&i| -specs[i].size.1); // tallest first; stable
        let (mut x, mut y, mut shelf_h) = (0i32, 0i32, 0i32);
        let mut at = vec![];
        for &si in &group {
            let (w, h) = specs[si].size;
            if x + w > width as i32 {
                (x, y, shelf_h) = (0, y + shelf_h, 0);
            }
            at.push((si, x, y));
            x += w;
            shelf_h = shelf_h.max(h);
        }
        let mut im = RgbaImage::new(width, (y + shelf_h) as u32);
        for (si, px, py) in at {
            image::imageops::replace(&mut im, &imgs[si].0, px as i64, py as i64);
            place[si] = Some(Placed {
                sheet: name,
                x: px,
                y: py,
                col: None,
                row: None,
            });
        }
        sheet_px.insert(name, (im.width() as i32, im.height() as i32));
        sheet_info.set(
            name,
            J::Obj(vec![
                ("file".into(), J::Str(format!("{name}.png"))),
                ("layout".into(), J::s("shelf")),
                (
                    "size".into(),
                    J::ints(&[im.width() as i64, im.height() as i64]),
                ),
            ]),
        );
        sheets.insert(name, im);
    }
    // Entries: grid sheets first, then shelf sheets, each in placement order (Python appends in that order).
    let mut order: Vec<usize> = vec![];
    for (name, _) in GRID_SHEETS {
        order.extend((0..specs.len()).filter(|&i| specs[i].sheet == name));
    }
    for (name, _) in SHELF_SHEETS {
        let mut g: Vec<usize> = (0..specs.len())
            .filter(|&i| specs[i].sheet == name)
            .collect();
        g.sort_by_key(|&i| -specs[i].size.1);
        order.extend(g);
    }
    let mut entries: Vec<J> = vec![];
    for &si in &order {
        let (sp, pl) = (&specs[si], place[si].as_ref().ok_or("unplaced asset")?);
        let (w, h) = sp.size;
        let (sw, sh) = sheet_px[pl.sheet];
        let mut m = sp.meta.clone();
        let mut take = |k: &str| m.pop(k);
        let pivot = take("anchor").ok_or("asset without anchor")?;
        let footprint = take("footprint").unwrap_or(J::Null);
        let mut animation = match take("animation") {
            Some(a) => a,
            None => J::Obj(vec![
                ("frames".into(), J::Int(1)),
                ("fps".into(), J::Int(0)),
            ]),
        };
        let cat = match take("category") {
            Some(J::Str(s)) => s,
            _ => return Err("category".into()),
        };
        let culture = take("culture").ok_or("culture")?;
        let era = take("era").ok_or("era")?;
        let variant = take("variant").ok_or("variant")?;
        let state = take("state").ok_or("state")?;
        let states = match take("sibling_states") {
            Some(s @ J::Arr(_)) => s,
            _ => J::Arr(vec![state.clone()]),
        };
        let (era_s, cul_s) = (era.clone(), culture.clone());
        // flipbook: per-frame pixel rects + UVs so the viewer never has to divide strips
        if let Some(J::Int(n)) = animation
            .get("frames")
            .cloned()
            .filter(|f| matches!(f, J::Int(n) if *n > 1))
        {
            if let Some(J::Arr(fs)) = animation.get("frame_size") {
                if let (Some(J::Int(fw)), Some(J::Int(fh))) = (fs.first(), fs.get(1)) {
                    let (fw, fh) = (*fw as i32, *fh as i32);
                    let px: Vec<J> = (0..n as i32)
                        .map(|i| {
                            J::ints(&[(pl.x + i * fw) as i64, pl.y as i64, fw as i64, fh as i64])
                        })
                        .collect();
                    let uvs: Vec<J> = (0..n as i32)
                        .map(|i| uv(pl.x + i * fw, pl.y, fw, fh, sw, sh))
                        .collect();
                    animation.set("frames_px", J::Arr(px));
                    animation.set("frames_uv", J::Arr(uvs));
                }
            }
        }
        let source = imgs[si].1;
        let details = m;
        let opt = |v: Option<i64>| v.map(J::Int).unwrap_or(J::Null);
        entries.push(J::Obj(vec![
            ("id".into(), J::s(&sp.id)),
            ("sheet".into(), J::Str(format!("{}.png", pl.sheet))),
            ("x".into(), J::Int(pl.x as i64)),
            ("y".into(), J::Int(pl.y as i64)),
            ("w".into(), J::Int(w as i64)),
            ("h".into(), J::Int(h as i64)),
            ("col".into(), opt(pl.col)),
            ("row".into(), opt(pl.row)),
            (
                "raw".into(),
                J::Str(format!("assets/raw_generated/{}/{}.png", sp.dir(), sp.id)),
            ),
            (
                "grid".into(),
                J::ints(&[((w + 23) / 24) as i64, ((h + 23) / 24) as i64]),
            ),
            ("pixels".into(), J::ints(&[w as i64, h as i64])),
            ("pivot".into(), pivot),
            ("footprint".into(), footprint),
            ("animation".into(), animation),
            ("palette".into(), J::strs(&used_hex(&imgs[si].0))),
            ("category".into(), J::s(&cat)),
            ("culture_biome".into(), culture),
            ("era".into(), era),
            ("variant".into(), variant),
            ("state".into(), state),
            ("era_tags".into(), J::Arr(vec![era_s])),
            ("culture_tags".into(), J::Arr(vec![cul_s])),
            ("states".into(), states),
            ("visual_layer".into(), J::s(layer(&cat)?)),
            ("accessibility".into(), J::s(access(&cat)?)),
            ("source".into(), J::s(source)),
            (
                "author".into(),
                J::s(if source == "generated" {
                    "strata-art-pipeline"
                } else {
                    "hand-refined"
                }),
            ),
            ("details".into(), details),
            ("uv".into(), uv(pl.x, pl.y, w, h, sw, sh)),
        ]));
    }
    let mut manifest = J::Obj(vec![
        ("version".into(), J::Int(1)),
        ("palette".into(), J::s(&pal.id)),
        ("sheets".into(), sheet_info),
        ("assets".into(), J::Arr(vec![])),
    ]);
    if let Some(fx) = &rc.fx {
        manifest.set(
            "flipbooks",
            J::Obj(
                fx.effects
                    .iter()
                    .map(|e| (e.kind.clone(), J::s(&e.id)))
                    .collect(),
            ),
        );
    }
    if let Some(f) = &rc.fol {
        let ramp_hex: Result<Vec<String>, String> = f.ramp.iter().map(|n| pal.hex_of(n)).collect();
        manifest.set("foliage", J::Obj(vec![
            ("leaf_clumps".into(), J::strs(&f.clumps.iter().map(|c| c.id.clone()).collect::<Vec<_>>())),
            ("ramp".into(), J::strs(&f.ramp)), ("ramp_hex".into(), J::strs(&ramp_hex?)),
            ("glint".into(), J::Str(pal.hex_of(&f.glint)?)), ("card_px".into(), J::ints(&[24, 24])),
            ("note".into(), J::s("cutout cards (alpha < 0.5 discarded); light them with the canopy sphere normal")),
        ]));
    }
    if let Some(wk) = &rc.kit {
        let b: Vec<String> = wk
            .buildings
            .iter()
            .map(|b| format!("{}_{}_{}_{}", b.category, b.biome, b.era, b.variant))
            .collect();
        manifest.set("world_kit", J::Obj(vec![
            ("buildings".into(), J::strs(&b)),
            ("props".into(), J::strs(&wk.props.iter().map(|e| e.id.clone()).collect::<Vec<_>>())),
            ("terrain".into(), J::strs(&wk.terrain.iter().map(|e| e.id.clone()).collect::<Vec<_>>())),
            ("crowd".into(), J::Arr(wk.crowd.iter().map(|c| J::Obj(vec![
                ("id".into(), J::s(&c.id)), ("name".into(), J::s(&c.name)),
                ("culture".into(), J::s(&c.culture)), ("era".into(), J::s(&c.era)),
            ])).collect())),
            ("note".into(), J::s("appended after all existing sprites; place them from the layout or era data as needed")),
        ]));
    }
    manifest.set("animations", annotate_animations(&mut entries, rc)?);
    manifest.set("assets", J::Arr(entries));

    let mut images: Vec<(String, RgbaImage)> = vec![];
    for (name, _) in GRID_SHEETS
        .iter()
        .map(|(n, c)| (*n, *c))
        .chain(SHELF_SHEETS.iter().map(|(n, c)| (*n, *c)))
    {
        if let Some(im) = sheets.get(name) {
            images.push((format!("{name}.png"), im.clone()));
        }
    }
    let (lut, lut_info) = palette_lut(pal)?;
    images.push(("palette_lut.png".into(), lut));
    manifest.set("palette_lut", lut_info);
    let (lut3, lut3_info) = palette_lut_3d(pal);
    images.push(("palette_lut_3d.png".into(), lut3));
    manifest.set("palette_lut_3d", lut3_info);

    let map = |file: &str,
               pairs: &str,
               (cw, ch): (u32, u32),
               cols: u32,
               im: &RgbaImage,
               enc: &str,
               note: &str| {
        J::Obj(vec![
            ("file".into(), J::s(file)),
            ("pairs_with".into(), J::s(pairs)),
            ("cell".into(), J::ints(&[cw as i64, ch as i64])),
            ("columns".into(), J::Int(cols as i64)),
            (
                "size".into(),
                J::ints(&[im.width() as i64, im.height() as i64]),
            ),
            ("encoding".into(), J::s(enc)),
            ("note".into(), J::s(note)),
        ])
    };
    let mut maps = J::obj();
    let sp = &sheets["sprites"];
    let nrm = normal_sheet(sp, 24, 24);
    maps.set(
        "sprites_normal",
        map(
            "sprites_normal.png",
            "sprites.png",
            (24, 24),
            16,
            &nrm,
            NORMAL_ENCODING,
            "Same UV layout as sprites.png. A data map, not art: intentionally not on the palette.",
        ),
    );
    images.push(("sprites_normal.png".into(), nrm));
    let srf = surface_sheet(sp, 24, 24);
    maps.set(
        "sprites_surface",
        map(
            "sprites_surface.png",
            "sprites.png",
            (24, 24),
            16,
            &srf,
            SURFACE_ENCODING,
            "Same UV layout as sprites.png. A data map, not art: intentionally not on the palette.",
        ),
    );
    images.push(("sprites_surface.png".into(), srf));
    if let Some(t) = sheets.get("sprites_tall") {
        let nrm = normal_sheet(t, 32, 48);
        maps.set(
            "sprites_tall_normal",
            map(
                "sprites_tall_normal.png",
                "sprites_tall.png",
                (32, 48),
                12,
                &nrm,
                NORMAL_ENCODING,
                "Same UV layout as sprites_tall.png. A data map, not art.",
            ),
        );
        images.push(("sprites_tall_normal.png".into(), nrm));
        let srf = surface_sheet(t, 32, 48);
        maps.set(
            "sprites_tall_surface",
            map(
                "sprites_tall_surface.png",
                "sprites_tall.png",
                (32, 48),
                12,
                &srf,
                SURFACE_ENCODING,
                "Same UV layout as sprites_tall.png. A data map, not art.",
            ),
        );
        images.push(("sprites_tall_surface.png".into(), srf));
    }
    manifest.set("data_maps", maps);
    let sources = specs
        .iter()
        .zip(imgs)
        .map(|(s, (im, _))| (s.id.clone(), im))
        .collect();
    Ok(Packed {
        images,
        manifest,
        sources,
    })
}

/// `annotate_animations`: fills each entry's `animation` block and returns the named sequences.
fn annotate_animations(entries: &mut [J], rc: &Recipes) -> Result<J, String> {
    let mut seqs: Vec<J> = vec![];
    let mut seq = |entries: &mut [J],
                   name: &str,
                   ids: Vec<String>,
                   fps: J,
                   drive: &str,
                   extra: Vec<(&str, J)>| {
        let ids: Vec<String> = ids
            .into_iter()
            .filter(|i| {
                entries
                    .iter()
                    .any(|e| matches!(e.get("id"), Some(J::Str(s)) if s == i))
            })
            .collect();
        if ids.len() < 2 {
            return;
        }
        let mut s = J::Obj(vec![
            ("name".into(), J::s(name)),
            ("frames".into(), J::strs(&ids)),
            ("fps".into(), fps.clone()),
            ("drive".into(), J::s(drive)),
        ]);
        for (k, v) in &extra {
            s.set(k, v.clone());
        }
        seqs.push(s);
        for (k, id) in ids.iter().enumerate() {
            if let Some(e) = entries
                .iter_mut()
                .find(|e| matches!(e.get("id"), Some(J::Str(s)) if s == id))
            {
                let mut a = J::Obj(vec![
                    ("frames".into(), J::Int(ids.len() as i64)),
                    ("fps".into(), fps.clone()),
                    ("sequence".into(), J::s(name)),
                    ("index".into(), J::Int(k as i64)),
                    ("drive".into(), J::s(drive)),
                ]);
                for (k2, v) in &extra {
                    a.set(k2, v.clone());
                }
                e.set("animation", a);
            }
        }
    };
    for an in &rc.tiles.animated {
        let pre = an.base.rsplit_once('_').ok_or("bad base")?.0.to_string();
        let mut ids = vec![an.base.clone()];
        ids.extend((1..=3).map(|k| format!("{pre}_flow-{k}")));
        seq(entries, &an.base, ids, J::Int(an.fps), "time", vec![]);
    }
    let walk_fps = format!("{:.2}", 4.0 * WALK_SPEED_TILES / WALK_STRIDE_TILES)
        .parse::<f64>()
        .unwrap_or(0.0);
    for c in &rc.cast.characters {
        let pre = format!("character_{}_{}_{}-adult", c.culture, c.era, c.id);
        seq(
            entries,
            &format!("{pre}_walk"),
            WALK_CYCLE.iter().map(|s| format!("{pre}_{s}")).collect(),
            J::Float(walk_fps),
            "distance",
            vec![
                ("stride_tiles", J::Float(WALK_STRIDE_TILES)),
                ("speed_tiles", J::Float(WALK_SPEED_TILES)),
                ("rest", J::Str(format!("{pre}_idle"))),
            ],
        );
    }
    for (p, v) in &rc.profs.professions.0 {
        let c = rc
            .cast
            .characters
            .iter()
            .find(|c| c.id == v.showcase)
            .ok_or("showcase")?;
        let pre = format!("profession_{}_{}_{}-{}", c.culture, c.era, p, c.id);
        seq(
            entries,
            &format!("{pre}_work"),
            vec![format!("{pre}_idle"), format!("{pre}_working")],
            J::Int(2),
            "time",
            vec![],
        );
    }
    for ea in &rc.tiles.element_animations {
        let ids: Vec<String> = ea
            .get("sequence")
            .and_then(|s| s.as_array())
            .ok_or("element animation without sequence")?
            .iter()
            .filter_map(|s| s.as_str().map(String::from))
            .collect();
        let name = ids
            .first()
            .and_then(|s| s.rsplit_once('_'))
            .ok_or("empty sequence")?
            .0
            .to_string();
        let fps = J::from(ea.get("fps").ok_or("element animation without fps")?);
        let drive = if ea.get("mode").and_then(|m| m.as_str()) == Some("lifetime") {
            "lifetime"
        } else {
            "time"
        };
        seq(entries, &name, ids, fps, drive, vec![]);
    }
    Ok(J::Arr(seqs))
}

/// Compare a packing run with the committed `assets/packed`: every image pixel for pixel, and the manifest text as a
/// byte-exact prefix (the island layout and scenes follow it and are not generated here yet). Returns the file count.
pub fn check_committed(repo: &Path, packed: &Packed) -> Result<usize, String> {
    for (name, im) in &packed.images {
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
    let mine = crate::pyjson::dumps(&packed.manifest, Some(1));
    let want = std::fs::read_to_string(repo.join("assets/packed/manifest.json"))
        .map_err(|e| e.to_string())?;
    let head = mine.strip_suffix("\n}").ok_or("manifest sin cierre")?;
    let cut = want
        .find(",\n \"island_layout\"")
        .ok_or("el manifest guardado no tiene island_layout")?;
    if head != &want[..cut] {
        let at = head
            .bytes()
            .zip(want.bytes())
            .position(|(a, b)| a != b)
            .unwrap_or(0);
        let ctx = |t: &str| t[at.saturating_sub(100)..(at + 140).min(t.len())].to_string();
        return Err(format!(
            "manifest.json difiere en el byte {at}:\n  generado: {}\n  guardado: {}",
            ctx(head),
            ctx(&want)
        ));
    }
    Ok(packed.images.len() + 1)
}
