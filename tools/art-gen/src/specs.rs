//! `pipeline.expand_specs`: every asset of the recipes, in the order that fixes its sheet cell, with the ordered
//! metadata the manifest records. New sprites are appended last so the UVs of existing assets never move.

use crate::buildings::render_building;
use crate::canvas::Canvas;
use crate::character::{Cast, Profession};
use crate::chargen::{tok, Professions};
use crate::icons::{render_icon, IconSpec};
use crate::kitgen::KitRecipe;
use crate::portrait::render_portrait;
use crate::props::{render_effect, render_element, render_prop};
use crate::pyjson::J;
use crate::rng::seeded_rng;
use crate::sprite::render_sprite;
use crate::tall::render_tall;
use crate::tilegen::{finish, orient, TileRecipe};
use crate::tiles::{animate_tile, render_bridge, render_terrain, road_tile, transition};
use crate::ui::{self, UiSpec};
use crate::worldkit::{kit_prop, kit_terrain, render_kit_building};
use crate::{effects, foliage};
use serde::Deserialize;
use std::collections::HashSet;
use std::path::Path;

pub struct Spec {
    pub id: String,
    pub sheet: &'static str,
    pub size: (i32, i32),
    /// Sub-directory of `assets/raw_generated`; empty means the sheet name.
    pub raw_dir: &'static str,
    /// `parse_name` fields first, then the recipe's extras, in the order the Python kwargs gave them.
    pub meta: J,
    pub canvas: Canvas,
}

impl Spec {
    pub fn dir(&self) -> &'static str {
        if self.raw_dir.is_empty() {
            self.sheet
        } else {
            self.raw_dir
        }
    }
}

const CATEGORIES: [&str; 14] = [
    "terrain",
    "water",
    "vegetation",
    "prop",
    "building",
    "character",
    "portrait",
    "profession",
    "effect",
    "scene",
    "icon",
    "ui",
    "narrative",
    "fauna",
];
const ERAS: [&str; 8] = [
    "origins",
    "village",
    "town",
    "institutions",
    "industry",
    "networks",
    "contemporary",
    "future",
];
const STATES: [&str; 40] = [
    "base",
    "intact",
    "construction",
    "damaged",
    "idle",
    "working",
    "walking-a",
    "walking-b",
    "walking-c",
    "walking-d",
    "loop",
    "flow-1",
    "flow-2",
    "flow-3",
    "flap-a",
    "flap-b",
    "puff-a",
    "puff-b",
    "puff-c",
    "sleeping",
    "socializing",
    "eating",
    "carrying",
    "celebrating",
    "arguing",
    "grieving",
    "illness",
    "overlay",
    "dawn",
    "noon",
    "sunset",
    "night",
    "neutral",
    "content",
    "curious",
    "confident",
    "worried",
    "tired",
    "angry",
    "grieving",
];

fn segment(s: &str) -> bool {
    !s.is_empty()
        && s.split('-').all(|p| {
            !p.is_empty()
                && p.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// `[category]_[culture-or-biome]_[era]_[variant]_[state]`, validated like `pipeline.parse_name`.
pub fn parse_name(id: &str) -> Result<[String; 5], String> {
    let p: Vec<&str> = id.split('_').collect();
    if p.len() != 5 || !p.iter().all(|s| segment(s)) {
        return Err(format!(
            "bad asset id (need category_culture-or-biome_era_variant_state): {id:?}"
        ));
    }
    if !CATEGORIES.contains(&p[0]) {
        return Err(format!("{id}: unknown category {:?}", p[0]));
    }
    if !ERAS.contains(&p[2]) {
        return Err(format!("{id}: unknown era {:?}", p[2]));
    }
    if !STATES.contains(&p[4]) {
        return Err(format!("{id}: unknown state {:?}", p[4]));
    }
    Ok([p[0], p[1], p[2], p[3], p[4]].map(String::from))
}

#[derive(Deserialize)]
pub struct FxFile {
    pub frame_px: i32,
    pub effects: Vec<FxRec>,
}
#[derive(Deserialize)]
pub struct FxRec {
    pub id: String,
    pub kind: String,
    pub frames: i32,
    pub fps: i64,
    #[serde(rename = "use")]
    pub usage: String,
}
#[derive(Deserialize)]
pub struct FolFile {
    pub clumps: Vec<Clump>,
    pub ramp: Vec<String>,
    pub glint: String,
}
#[derive(Deserialize)]
pub struct Clump {
    pub id: String,
    pub variant: String,
}
#[derive(Deserialize)]
struct TallFile {
    states: Vec<String>,
}

fn read<T: serde::de::DeserializeOwned>(repo: &Path, rel: &str) -> Result<T, String> {
    let bytes = std::fs::read(repo.join(rel)).map_err(|e| format!("{rel}: {e}"))?;
    serde_json::from_slice(&bytes).map_err(|e| format!("{rel}: {e}"))
}
fn read_opt<T: serde::de::DeserializeOwned>(repo: &Path, rel: &str) -> Result<Option<T>, String> {
    if repo.join(rel).exists() {
        read(repo, rel).map(Some)
    } else {
        Ok(None)
    }
}

pub struct Recipes {
    pub cast: Cast,
    pub profs: Professions,
    pub tiles: TileRecipe,
    pub icons: IconSpec,
    pub ui: UiSpec,
    pub fx: Option<FxFile>,
    pub fol: Option<FolFile>,
    tall: Option<TallFile>,
    pub kit: Option<KitRecipe>,
}

impl Recipes {
    /// `kit = false` leaves the world kit out (what the committed sheets contain).
    pub fn load(repo: &Path, kit: bool) -> Result<Self, String> {
        let r = "data/art/recipes";
        Ok(Recipes {
            cast: read(repo, &format!("{r}/starter_cast.json"))?,
            profs: read(repo, &format!("{r}/professions.json"))?,
            tiles: read(repo, &format!("{r}/starter_tiles.json"))?,
            icons: read(repo, &format!("{r}/icons.json"))?,
            ui: read(repo, &format!("{r}/ui_frames.json"))?,
            fx: read_opt(repo, &format!("{r}/effects.json"))?,
            fol: read_opt(repo, &format!("{r}/foliage.json"))?,
            tall: read_opt(repo, &format!("{r}/tall.json"))?,
            kit: if kit {
                read_opt(repo, &format!("{r}/world_kit.json"))?
            } else {
                None
            },
        })
    }
}

struct Builder {
    specs: Vec<Spec>,
    seen: HashSet<String>,
}

fn ex(v: Vec<(&str, J)>) -> Vec<(String, J)> {
    v.into_iter().map(|(k, x)| (k.to_string(), x)).collect()
}
fn fp11() -> J {
    J::ints(&[1, 1])
}

impl Builder {
    /// `add()`: the first asset with an id wins; `render` runs only for new ids, like Python's lazy lambdas.
    #[allow(clippy::too_many_arguments)]
    fn add(
        &mut self,
        id: &str,
        sheet: &'static str,
        size: (i32, i32),
        raw_dir: &'static str,
        extra: Vec<(&str, J)>,
        render: impl FnOnce() -> Result<Canvas, String>,
    ) -> Result<(), String> {
        if !self.seen.insert(id.to_string()) {
            return Ok(());
        }
        let [cat, cul, era, var, st] = parse_name(id)?;
        let mut meta = J::obj();
        for (k, v) in [
            ("category", cat),
            ("culture", cul),
            ("era", era),
            ("variant", var),
            ("state", st),
        ] {
            meta.set(k, J::Str(v));
        }
        for (k, v) in ex(extra) {
            meta.set(&k, v);
        }
        let merge = matches!(
            meta.get("tile_role"),
            Some(J::Str(r)) if ["terrain", "transition", "road", "building", "prop"].contains(&r.as_str())
        );
        let canvas = finish(render()?, merge);
        self.specs.push(Spec {
            id: id.to_string(),
            sheet,
            size,
            raw_dir,
            meta,
            canvas,
        });
        Ok(())
    }
}

fn sprite_meta(
    c: &crate::character::Character,
    age: &str,
    mut rest: Vec<(&'static str, J)>,
) -> Vec<(&'static str, J)> {
    let mut v = vec![("character", J::s(&c.id)), ("age", J::s(age))];
    v.append(&mut rest);
    v
}

pub fn expand_specs(rc: &Recipes) -> Result<Vec<Spec>, String> {
    let mut b = Builder {
        specs: vec![],
        seen: HashSet::new(),
    };
    let (cast, tiles) = (&rc.cast, &rc.tiles);
    let find = |id: &str| {
        cast.characters
            .iter()
            .find(|c| c.id == id)
            .ok_or_else(|| format!("unknown character {id}"))
    };
    let tile_sz = (24, 24);
    for t in &tiles.terrain {
        b.add(
            &t.id,
            "sprites",
            tile_sz,
            "",
            vec![
                ("kind", J::s(&t.kind)),
                ("footprint", fp11()),
                ("anchor", J::ints(&[12, 12])),
                ("tile_role", J::s("terrain")),
            ],
            || render_terrain(&t.kind, orient(&t.params), &mut seeded_rng(&[&t.id])),
        )?;
    }
    for t in &tiles.transitions {
        let tr = J::Obj(vec![
            ("from".into(), J::s(&t.a)),
            ("to".into(), J::s(&t.b)),
            ("edge".into(), J::s("north")),
        ]);
        b.add(
            &t.id,
            "sprites",
            tile_sz,
            "",
            vec![
                ("kind", J::s("transition")),
                ("footprint", fp11()),
                ("anchor", J::ints(&[12, 12])),
                ("tile_role", J::s("transition")),
                ("transition", tr),
            ],
            || transition(&t.a, &t.b, &t.rim, &mut seeded_rng(&[&t.id])),
        )?;
    }
    for t in &tiles.roads {
        b.add(
            &t.id,
            "sprites",
            tile_sz,
            "",
            vec![
                ("kind", J::s("road")),
                ("footprint", fp11()),
                ("anchor", J::ints(&[12, 12])),
                ("tile_role", J::s("road")),
            ],
            || road_tile(&t.kind, &mut seeded_rng(&[&t.id])),
        )?;
    }
    for t in &tiles.bridge {
        b.add(
            &t.id,
            "sprites",
            tile_sz,
            "",
            vec![
                ("kind", J::s("bridge")),
                ("footprint", fp11()),
                ("anchor", J::ints(&[12, 12])),
                ("tile_role", J::s("road")),
            ],
            || render_bridge(&mut seeded_rng(&[&t.id])),
        )?;
    }
    for an in &tiles.animated {
        let t = tiles
            .terrain
            .iter()
            .find(|t| t.id == an.base)
            .ok_or("animated base missing")?;
        let prefix = an.base.rsplit_once('_').ok_or("bad base id")?.0;
        for k in 1..=3 {
            b.add(
                &format!("{prefix}_flow-{k}"),
                "sprites",
                tile_sz,
                "",
                vec![
                    ("kind", J::s(&t.kind)),
                    ("footprint", fp11()),
                    ("anchor", J::ints(&[12, 12])),
                    ("tile_role", J::s("terrain")),
                    ("frame_of", J::s(&an.base)),
                    ("frame_index", J::Int(k as i64)),
                ],
                || {
                    let mut base =
                        render_terrain(&t.kind, orient(&t.params), &mut seeded_rng(&[&t.id]))?;
                    base.merge_isolated();
                    base.despeckle();
                    animate_tile(
                        &an.kind,
                        orient(&an.params),
                        &base,
                        k,
                        &mut seeded_rng(&[&t.id]),
                    )
                },
            )?;
        }
    }
    for e in &tiles.elements {
        b.add(
            &e.id,
            "sprites",
            tile_sz,
            "",
            vec![
                ("kind", J::s(&e.kind)),
                ("footprint", fp11()),
                ("anchor", J::ints(&[12, 23])),
                ("tile_role", J::s("element")),
                ("element_role", J::s(&e.role)),
            ],
            || render_element(&e.kind),
        )?;
    }
    for e in &tiles.props {
        b.add(
            &e.id,
            "sprites",
            tile_sz,
            "",
            vec![
                ("kind", J::s(&e.kind)),
                ("footprint", fp11()),
                ("anchor", J::ints(&[12, 23])),
                ("tile_role", J::s("prop")),
            ],
            || render_prop(&e.kind, &mut seeded_rng(&[&e.id])),
        )?;
    }
    for bl in &tiles.buildings {
        for st in &bl.states {
            let id = format!(
                "{}_{}_{}_{}_{}",
                bl.category, bl.biome, bl.era, bl.variant, st
            );
            b.add(
                &id,
                "sprites",
                tile_sz,
                "",
                vec![
                    ("kind", J::s(&bl.style)),
                    ("footprint", fp11()),
                    ("anchor", J::ints(&[12, 23])),
                    ("tile_role", J::s("building")),
                    ("sibling_states", J::strs(&bl.states)),
                ],
                || render_building(&bl.style, st),
            )?;
        }
    }
    let a23 = || J::ints(&[12, 23]);
    for c in &cast.characters {
        let id = format!("character_{}_{}_{}-adult_idle", c.culture, c.era, c.id);
        b.add(
            &id,
            "sprites",
            tile_sz,
            "",
            sprite_meta(c, "adult", vec![("footprint", fp11()), ("anchor", a23())]),
            || render_sprite(c, "adult", None, "idle"),
        )?;
    }
    for cid in &cast.age_showcase {
        let c = find(cid)?;
        for age in &cast.age_stages {
            let id = format!(
                "character_{}_{}_{}-{}_idle",
                c.culture,
                c.era,
                cid,
                tok(age)
            );
            b.add(
                &id,
                "sprites",
                tile_sz,
                "",
                vec![
                    ("character", J::s(cid)),
                    ("age", J::s(age)),
                    ("footprint", fp11()),
                    ("anchor", a23()),
                ],
                || render_sprite(c, age, None, "idle"),
            )?;
        }
    }
    let mut sib: Vec<String> = vec!["idle".into()];
    sib.extend(cast.actions.iter().cloned());
    for c in &cast.characters {
        for st in &cast.actions {
            let id = format!("character_{}_{}_{}-adult_{}", c.culture, c.era, c.id, st);
            b.add(
                &id,
                "sprites",
                tile_sz,
                "",
                sprite_meta(
                    c,
                    "adult",
                    vec![
                        ("footprint", fp11()),
                        ("anchor", a23()),
                        ("sibling_states", J::strs(&sib)),
                    ],
                ),
                || render_sprite(c, "adult", None, st),
            )?;
        }
    }
    for e in &tiles.effects {
        b.add(
            &e.id,
            "sprites",
            tile_sz,
            "",
            vec![
                ("kind", J::s(&e.kind)),
                ("footprint", fp11()),
                ("anchor", J::ints(&[12, 12])),
                ("tile_role", J::s("effect")),
            ],
            || render_effect(&e.kind, &mut seeded_rng(&[&e.id])),
        )?;
    }
    for (p, v) in &rc.profs.professions.0 {
        let c = find(&v.showcase)?;
        let prof = Profession {
            headwear: v.headwear.clone(),
            tool: v.tool.clone(),
            apron: v.apron,
        };
        for st in ["idle", "working"] {
            let id = format!("profession_{}_{}_{}-{}_{}", c.culture, c.era, p, c.id, st);
            b.add(
                &id,
                "sprites",
                tile_sz,
                "",
                vec![
                    ("character", J::s(&c.id)),
                    ("profession", J::s(p)),
                    ("age", J::s("adult")),
                    ("footprint", fp11()),
                    ("anchor", a23()),
                    ("sibling_states", J::strs(&["idle", "working"])),
                ],
                || render_sprite(c, "adult", Some(&prof), st),
            )?;
        }
    }
    let psz = (48, 48);
    for c in &cast.characters {
        for ex_ in &cast.expressions {
            let id = format!("portrait_{}_{}_{}-adult_{}", c.culture, c.era, c.id, ex_);
            b.add(
                &id,
                "portraits",
                psz,
                "",
                vec![
                    ("character", J::s(&c.id)),
                    ("age", J::s("adult")),
                    ("expression", J::s(ex_)),
                    ("anchor", J::ints(&[24, 47])),
                    ("sibling_states", J::strs(&cast.expressions)),
                ],
                || render_portrait(c, "adult", ex_),
            )?;
        }
    }
    for cid in &cast.age_showcase {
        let c = find(cid)?;
        for age in &cast.age_stages {
            let id = format!(
                "portrait_{}_{}_{}-{}_neutral",
                c.culture,
                c.era,
                cid,
                tok(age)
            );
            b.add(
                &id,
                "portraits",
                psz,
                "",
                vec![
                    ("character", J::s(cid)),
                    ("age", J::s(age)),
                    ("expression", J::s("neutral")),
                    ("anchor", J::ints(&[24, 47])),
                ],
                || render_portrait(c, age, "neutral"),
            )?;
        }
    }
    let ic = &rc.icons;
    for rec in &ic.icons {
        let shape = ic
            .groups
            .get(&rec.group)
            .ok_or("unknown icon group")?
            .shape
            .clone();
        b.add(
            &ic.id(rec),
            "icons",
            (16, 16),
            "",
            vec![
                ("group", J::s(&rec.group)),
                ("shape", J::Str(shape)),
                ("footprint", J::Null),
                ("anchor", J::ints(&[8, 8])),
                ("tile_role", J::s("icon")),
            ],
            || render_icon(rec, ic),
        )?;
    }
    let u = &rc.ui;
    let (fs, (hw, hh), cs) = (
        u.frame.size,
        (u.header.size[0], u.header.size[1]),
        u.corner_ornament.size,
    );
    for p in &u.panels {
        let pre = format!("ui_{}_{}_{}", u.culture, u.era, p.name);
        b.add(
            &format!("{pre}-frame_{}", u.state),
            "ui",
            (fs, fs),
            "",
            vec![
                ("panel", J::s(&p.name)),
                ("role", J::s("frame")),
                ("mode", J::s(&p.mode)),
                ("nine_slice", J::ints(&u.frame.nine_slice)),
                ("edge_mode", J::s("tile")),
                ("edge_period", J::Int(p.edge_period)),
                ("footprint", J::Null),
                ("anchor", J::ints(&[(fs / 2) as i64, (fs / 2) as i64])),
                ("tile_role", J::s("ui")),
            ],
            || Ok(ui::render_frame(p)),
        )?;
        b.add(
            &format!("{pre}-header_{}", u.state),
            "ui",
            (hw, hh),
            "",
            vec![
                ("panel", J::s(&p.name)),
                ("role", J::s("header")),
                ("mode", J::s(&p.mode)),
                ("three_slice", J::ints(&u.header.three_slice)),
                ("footprint", J::Null),
                ("anchor", J::ints(&[(hw / 2) as i64, (hh / 2) as i64])),
                ("tile_role", J::s("ui")),
            ],
            || ui::render_header(p, &u.emblems),
        )?;
        b.add(
            &format!("{pre}-corner_{}", u.state),
            "ui",
            (cs, cs),
            "",
            vec![
                ("panel", J::s(&p.name)),
                ("role", J::s("corner")),
                ("mode", J::s(&p.mode)),
                ("footprint", J::Null),
                ("anchor", J::ints(&[0, 0])),
                ("tile_role", J::s("ui")),
            ],
            || ui::render_corner(p),
        )?;
    }
    for st in &u.stamps {
        let (w, h) = (st.size[0], st.size[1]);
        b.add(
            &format!("narrative_{}_{}_{}_{}", u.culture, u.era, st.name, u.state),
            "ui",
            (w, h),
            "",
            vec![
                ("kind", J::s(&st.kind)),
                ("footprint", J::Null),
                ("anchor", J::ints(&[(w / 2) as i64, (h / 2) as i64])),
                ("tile_role", J::s("narrative")),
            ],
            || ui::render_stamp(st),
        )?;
    }
    // ---- appended last
    if let Some(fol) = &rc.fol {
        for cl in &fol.clumps {
            b.add(
                &cl.id,
                "sprites",
                tile_sz,
                "vegetation",
                vec![
                    ("kind", J::s("leaf-clump")),
                    ("variant_key", J::s(&cl.variant)),
                    ("footprint", fp11()),
                    ("anchor", J::ints(&[12, 12])),
                    ("tile_role", J::s("foliage")),
                    ("ramp", J::strs(&fol.ramp)),
                    ("sibling_states", J::strs(&["base"])),
                ],
                || foliage::render_leaf_clump(&cl.variant),
            )?;
        }
    }
    if let Some(tl) = &rc.tall {
        for st in &tl.states {
            for c in &cast.characters {
                let id = format!("character_{}_{}_{}-tall_{}", c.culture, c.era, c.id, st);
                b.add(
                    &id,
                    "sprites_tall",
                    (32, 48),
                    "",
                    vec![
                        ("character", J::s(&c.id)),
                        ("age", J::s("adult")),
                        ("pose", J::s(st)),
                        ("footprint", fp11()),
                        ("anchor", J::ints(&[16, 45])),
                        ("tile_role", J::s("character-tall")),
                        ("sibling_states", J::strs(&tl.states)),
                    ],
                    || render_tall(c, st),
                )?;
            }
        }
    }
    if let Some(fx) = &rc.fx {
        let fpx = fx.frame_px;
        for e in &fx.effects {
            let n = e.frames;
            let anim = J::Obj(vec![
                ("frames".into(), J::Int(n as i64)),
                ("fps".into(), J::Int(e.fps)),
                ("frame_size".into(), J::ints(&[fpx as i64, fpx as i64])),
                ("layout".into(), J::s("horizontal-strip")),
                ("loop".into(), J::Bool(true)),
            ]);
            b.add(
                &e.id,
                "effects",
                (n * fpx, fpx),
                "effects",
                vec![
                    ("kind", J::s(&e.kind)),
                    ("frames", J::Int(n as i64)),
                    ("fps", J::Int(e.fps)),
                    ("use", J::s(&e.usage)),
                    ("footprint", fp11()),
                    ("anchor", J::ints(&[(fpx / 2) as i64, (fpx - 1) as i64])),
                    ("tile_role", J::s("flipbook")),
                    ("sibling_states", J::strs(&["loop"])),
                    ("animation", anim),
                ],
                || effects::render_strip(&e.kind, e.frames),
            )?;
        }
    }
    if let Some(wk) = &rc.kit {
        let kit = |v: Vec<(&'static str, J)>| {
            let mut v = v;
            v.push(("kit", J::s("world-kit")));
            v
        };
        for bl in &wk.buildings {
            for st in &bl.states {
                let id = format!(
                    "{}_{}_{}_{}_{}",
                    bl.category, bl.biome, bl.era, bl.variant, st
                );
                b.add(
                    &id,
                    "sprites",
                    tile_sz,
                    "",
                    kit(vec![
                        ("kind", J::s(&bl.style)),
                        ("footprint", fp11()),
                        ("anchor", a23()),
                        ("tile_role", J::s("building")),
                        ("sibling_states", J::strs(&bl.states)),
                    ]),
                    || render_kit_building(&bl.style, st),
                )?;
            }
        }
        for e in &wk.props {
            b.add(
                &e.id,
                "sprites",
                tile_sz,
                "",
                kit(vec![
                    ("kind", J::s(&e.kind)),
                    ("footprint", fp11()),
                    ("anchor", a23()),
                    ("tile_role", J::s("prop")),
                ]),
                || kit_prop(&e.kind),
            )?;
        }
        for t in &wk.terrain {
            b.add(
                &t.id,
                "sprites",
                tile_sz,
                "",
                kit(vec![
                    ("kind", J::s(&t.kind)),
                    ("footprint", fp11()),
                    ("anchor", J::ints(&[12, 12])),
                    ("tile_role", J::s("terrain")),
                ]),
                || kit_terrain(&t.kind, &mut seeded_rng(&[&t.id])),
            )?;
        }
        for c in &wk.crowd {
            let pre = format!("character_{}_{}_{}", c.culture, c.era, c.id);
            b.add(
                &format!("{pre}-adult_idle"),
                "sprites",
                tile_sz,
                "",
                kit(sprite_meta(
                    c,
                    "adult",
                    vec![("footprint", fp11()), ("anchor", a23())],
                )),
                || render_sprite(c, "adult", None, "idle"),
            )?;
            for st in ["walking-a", "walking-b"] {
                b.add(
                    &format!("{pre}-adult_{st}"),
                    "sprites",
                    tile_sz,
                    "",
                    kit(sprite_meta(
                        c,
                        "adult",
                        vec![("footprint", fp11()), ("anchor", a23())],
                    )),
                    || render_sprite(c, "adult", None, st),
                )?;
            }
            b.add(
                &format!("{pre}-tall_idle"),
                "sprites_tall",
                (32, 48),
                "",
                kit(vec![
                    ("character", J::s(&c.id)),
                    ("age", J::s("adult")),
                    ("pose", J::s("idle")),
                    ("footprint", fp11()),
                    ("anchor", J::ints(&[16, 45])),
                    ("tile_role", J::s("character-tall")),
                ]),
                || render_tall(c, "idle"),
            )?;
            b.add(
                &format!("portrait_{}_{}_{}-adult_neutral", c.culture, c.era, c.id),
                "portraits",
                psz,
                "",
                kit(vec![
                    ("character", J::s(&c.id)),
                    ("age", J::s("adult")),
                    ("expression", J::s("neutral")),
                    ("anchor", J::ints(&[24, 47])),
                ]),
                || render_portrait(c, "adult", "neutral"),
            )?;
        }
    }
    Ok(b.specs)
}
