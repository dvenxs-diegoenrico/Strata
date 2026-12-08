#!/usr/bin/env python3
"""STRATA procedural + free-tool art pipeline.

    python3 tools/art-pipeline/pipeline.py build    --root .
    python3 tools/art-pipeline/pipeline.py validate --root .
    python3 tools/art-pipeline/pipeline.py list     --root .

Rules enforced here (Visual Art Bible §04, §05, §16):
  * every pixel is either fully transparent or an exact hex from data/art/palettes/strata_core_v1.json
  * no noisy dithering: zero opaque 2x2 checkerboards, bounded isolated-pixel counts
  * asset IDs follow [category]_[culture-or-biome]_[era]_[variant]_[state]
  * assets/hand_refined/<id>.png always wins over the generated version and is NEVER written to
  * generated PNGs go to assets/raw_generated/, packed sheets + manifest.json to assets/packed/
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from PIL import Image  # noqa: E402

import render_characters as rch  # noqa: E402
import render_characters_tall as rct  # noqa: E402
import render_tiles as rt  # noqa: E402
import render_effects as rfx  # noqa: E402
import render_foliage as rfo  # noqa: E402
import render_surface as rsf  # noqa: E402
import render_world_kit as rwk  # noqa: E402
import render_icons as ric  # noqa: E402
import render_ui as rui  # noqa: E402
import scenes as sc  # noqa: E402
from canvas import Canvas, checkerboard_count, isolated_count, seeded_rng  # noqa: E402

# ------------------------------------------------------------------ rules
SEG = r"[a-z0-9]+(?:-[a-z0-9]+)*"
NAME_RE = re.compile(rf"^({SEG})_({SEG})_({SEG})_({SEG})_({SEG})$")
CATEGORIES = {"terrain", "water", "vegetation", "prop", "building", "character", "portrait", "profession",
              "effect", "scene", "icon", "ui", "narrative", "fauna"}
ERAS = {"origins", "village", "town", "institutions", "industry", "networks", "contemporary", "future"}
STATES = {"base", "intact", "construction", "damaged", "idle", "working", "walking-a", "walking-b", "walking-c", "walking-d",
          "loop", "flow-1", "flow-2", "flow-3", "flap-a", "flap-b", "puff-a", "puff-b", "puff-c",
          "sleeping", "socializing", "eating", "carrying", "celebrating", "arguing", "grieving", "illness", "overlay", "dawn", "noon", "sunset", "night",
          "neutral", "content", "curious", "confident", "worried", "tired", "angry", "grieving"}
SPRITE_PX, PORTRAIT_PX = 24, 48
SPRITE_COLS, PORTRAIT_COLS = 16, 8
# Isolated single pixels are allowed only as deliberate features (eyes, catch-lights, windows).
MAX_ISOLATED = {"sprites": 14, "portraits": 40, "icons": 14, "ui": 40, "effects": 14, "sprites_tall": 26}
SHEET_PX = {"sprites": (24, 24), "portraits": (48, 48), "icons": (16, 16), "sprites_tall": (32, 48)}   # ui assets carry their own size
GRID_SHEETS = (("sprites", 16), ("portraits", 8), ("icons", 16), ("sprites_tall", 12))   # name, columns
UI_SHEET_WIDTH = 192
SHELF_SHEETS = ((("ui"), 192), (("effects"), 144))   # shelf-packed sheets: name, width
OUTLINE = "ink"


class PipelineError(Exception):
    pass


# ------------------------------------------------------------------ data loading
@dataclass
class Palette:
    id: str
    colors: dict  # name -> "#RRGGBB"
    hexes: set = field(default_factory=set)       # every legal pixel colour, incl. lighting ramps
    lighting: dict = field(default_factory=dict)  # state -> {name: "#RRGGBB"}

    @classmethod
    def load(cls, root: Path):
        d = json.loads((root / "data/art/palettes/strata_core_v1.json").read_text())
        for n, h in d["colors"].items():
            if not re.fullmatch(r"#[0-9A-F]{6}", h):
                raise PipelineError(f"palette colour {n}={h} is not #RRGGBB uppercase")
        light = d.get("lighting", {})
        for st, m in light.items():
            for n, h in m.items():
                if n not in d["colors"] or not re.fullmatch(r"#[0-9A-F]{6}", h):
                    raise PipelineError(f"lighting ramp {st}.{n}={h} invalid")
        hexes = set(d["colors"].values()) | {h for m in light.values() for h in m.values()}
        return cls(d["id"], d["colors"], hexes, light)

    def rgb(self, name):
        h = self.colors[name]  # KeyError == off-palette name -> build fails
        return tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))


def load_recipes(root: Path):
    r = root / "data/art/recipes"
    cast = json.loads((r / "starter_cast.json").read_text())
    profs = json.loads((r / "professions.json").read_text())["professions"]
    tiles = json.loads((r / "starter_tiles.json").read_text())
    layers = json.loads((root / "data/art/layers/character_layers.json").read_text())
    return cast, profs, tiles, layers


def load_asset_recipes(root: Path):
    """Recipes added for the HD-2D look upgrade (foliage, effects, tall characters). Missing files are fine."""
    r = root / "data/art/recipes"
    out = {}
    for k in ("foliage", "effects", "tall", "world_kit"):
        f = r / f"{k}.json"
        out[k] = json.loads(f.read_text()) if f.exists() else None
    return out


def load_extra_recipes(root: Path):
    """Sprint-2 recipes: §13 icons and §19 editorial UI / narrative frames."""
    r = root / "data/art/recipes"
    return (json.loads((r / "icons.json").read_text()), json.loads((r / "ui_frames.json").read_text()))


# ------------------------------------------------------------------ naming
def parse_name(asset_id: str):
    m = NAME_RE.match(asset_id)
    if not m:
        raise PipelineError(f"bad asset id (need category_culture-or-biome_era_variant_state): {asset_id!r}")
    cat, culture, era, variant, state = m.groups()
    if cat not in CATEGORIES:
        raise PipelineError(f"{asset_id}: unknown category {cat!r}")
    if era not in ERAS:
        raise PipelineError(f"{asset_id}: unknown era {era!r}")
    if state not in STATES:
        raise PipelineError(f"{asset_id}: unknown state {state!r}")
    return dict(category=cat, culture=culture, era=era, variant=variant, state=state)


# ------------------------------------------------------------------ recipe validation
def validate_recipes(cast, profs, tiles, layers):
    opts = {l["id"]: set(l["options"]) for l in layers["layers"]}
    if len(layers["layers"]) != 12:
        raise PipelineError("character_layers.json must define the 12 Art Bible §06 layers")
    ids = [c["id"] for c in cast["characters"]]
    if len(ids) != len(set(ids)):
        raise PipelineError("duplicate character ids")
    for c in cast["characters"]:
        checks = [("head_shape", c["head_shape"]), ("eyes_brows", c["eyes"]), ("nose_mouth", c["nose"]), ("hair", c["hair"]), ("facial_hair", c["facial_hair"]),
                  ("clothing_base", c["cut"]), ("headwear", c["headwear"]), ("accessory", c["accessory"])]
        for chk in checks:
            if chk and chk[1] not in opts[chk[0]]:
                raise PipelineError(f"character {c['id']}: {chk[0]} option {chk[1]!r} not in layers file")
        if c["brows"] not in {b for l in layers["layers"] if l["id"] == "eyes_brows" for b in l["brow_options"]}:
            raise PipelineError(f"character {c['id']}: brows option {c['brows']!r} not in layers file")
        if f"skin_{c['skin']}" not in opts["body_skin"]:
            raise PipelineError(f"character {c['id']}: unknown skin {c['skin']!r}")
        if c["era"] not in ERAS:
            raise PipelineError(f"character {c['id']}: era {c['era']!r}")
    if set(cast["age_stages"]) != opts["age_and_wear"]:
        raise PipelineError("age_stages must match the age_and_wear layer")
    if set(cast["expressions"]) != opts["expression"]:
        raise PipelineError("expressions must match the expression layer")
    for cid in cast["age_showcase"]:
        if cid not in ids:
            raise PipelineError(f"age_showcase references unknown character {cid}")
    for p, v in profs.items():
        if v["showcase"] not in ids:
            raise PipelineError(f"profession {p}: unknown showcase character")


# ------------------------------------------------------------------ asset specs
@dataclass
class Spec:
    id: str
    sheet: str  # sprites | portraits | icons | ui
    render: object
    meta: dict
    size: tuple = (24, 24)
    raw_dir: str = ""                  # subdir of assets/raw_generated ("" = the sheet name)


def _meta(asset_id, **extra):
    m = parse_name(asset_id)
    m.update(extra)
    return m


def tok(age: str) -> str:
    """Age stage as an ID token ('middle_aged' -> 'middle-aged'; underscores are segment separators)."""
    return age.replace("_", "-")


def expand_specs(cast, profs, tiles, icons=None, ui=None, extra=None):
    extra = extra or {}
    specs = []
    chars = {c["id"]: c for c in cast["characters"]}

    def add(asset_id, sheet, fn, size=None, raw_dir="", **meta):
        if any(s.id == asset_id for s in specs):
            return
        specs.append(Spec(asset_id, sheet, fn, _meta(asset_id, **meta), size or SHEET_PX[sheet], raw_dir))

    # --- terrain / water / vegetation
    for t in tiles["terrain"]:
        add(t["id"], "sprites", (lambda t=t: rt.render_terrain(t["kind"], t.get("params"), seeded_rng(t["id"]))),
            kind=t["kind"], footprint=[1, 1], anchor=[12, 12], tile_role="terrain")
    for t in tiles["transitions"]:
        add(t["id"], "sprites", (lambda t=t: rt.transition(t["a"], t["b"], t["rim"], seeded_rng(t["id"]))),
            kind="transition", footprint=[1, 1], anchor=[12, 12], tile_role="transition",
            transition={"from": t["a"], "to": t["b"], "edge": "north"})
    for t in tiles["roads"]:
        add(t["id"], "sprites", (lambda t=t: rt.render_road(t["kind"], seeded_rng(t["id"]))),
            kind="road", footprint=[1, 1], anchor=[12, 12], tile_role="road")
    for t in tiles["bridge"]:
        add(t["id"], "sprites", (lambda t=t: rt.render_bridge(seeded_rng(t["id"]))),
            kind="bridge", footprint=[1, 1], anchor=[12, 12], tile_role="road")
    # --- animated tile frames: frame 0 is the base tile itself, frames 1..3 are derived from it (seamless rolls)
    by_id = {t["id"]: t for t in tiles["terrain"]}
    for an in tiles.get("animated", []):
        t = by_id[an["base"]]
        variant_prefix = an["base"].rsplit("_", 1)[0]
        for k in (1, 2, 3):
            def _frame(t=t, an=an, k=k):
                base = rt.render_terrain(t["kind"], t.get("params"), seeded_rng(t["id"]))
                base.merge_isolated()
                base.despeckle()
                return rt.animate_tile(an["kind"], an.get("params"), base, k, seeded_rng(t["id"]))
            add(f"{variant_prefix}_flow-{k}", "sprites", _frame, kind=t["kind"], footprint=[1, 1], anchor=[12, 12],
                tile_role="terrain", frame_of=an["base"], frame_index=k)
    # --- free-standing world elements (trees, boat, gulls, smoke puffs) for the 3D diorama
    for e in tiles.get("elements", []):
        add(e["id"], "sprites", (lambda e=e: rt.render_element(e["kind"], seeded_rng(e["id"]))),
            kind=e["kind"], footprint=[1, 1], anchor=[12, 23], tile_role="element", element_role=e["role"])
    # --- scatter props: trees, shrubs, rocks, reeds, crates... (transparent 24px sprites, billboarded by the 3D viewer)
    for e in tiles.get("props", []):
        add(e["id"], "sprites", (lambda e=e: rt.render_prop(e["kind"], seeded_rng(e["id"]))),
            kind=e["kind"], footprint=[1, 1], anchor=[12, 23], tile_role="prop")
    # --- buildings
    for b in tiles["buildings"]:
        for st in b["states"]:
            aid = f"{b['category']}_{b['biome']}_{b['era']}_{b['variant']}_{st}"
            add(aid, "sprites", (lambda b=b, st=st, aid=aid: rt.render_building(b["style"], st, seeded_rng(aid))),
                kind=b["style"], footprint=[1, 1], anchor=[12, 23], tile_role="building",
                sibling_states=b["states"])
    # --- characters: 12 base characters (adult, idle) + 4 age stages for the showcase trio
    for c in cast["characters"]:
        aid = f"character_{c['culture']}_{c['era']}_{c['id']}-adult_idle"
        add(aid, "sprites", (lambda c=c: rch.render_sprite(c, "adult")), character=c["id"], age="adult",
            footprint=[1, 1], anchor=[12, 23])
    for cid in cast["age_showcase"]:
        c = chars[cid]
        for age in cast["age_stages"]:
            aid = f"character_{c['culture']}_{c['era']}_{cid}-{tok(age)}_idle"
            add(aid, "sprites", (lambda c=c, age=age: rch.render_sprite(c, age)), character=cid, age=age,
                footprint=[1, 1], anchor=[12, 23], sibling_states=None)
    # --- character action states for every base character (Art Bible §07 minimum loops, sprite-level)
    for c in cast["characters"]:
        for st in cast["actions"]:
            aid = f"character_{c['culture']}_{c['era']}_{c['id']}-adult_{st}"
            add(aid, "sprites", (lambda c=c, st=st: rch.render_sprite(c, "adult", state=st)), character=c["id"],
                age="adult", footprint=[1, 1], anchor=[12, 23], sibling_states=["idle"] + cast["actions"])
    # --- weather overlays (transparent 24px tiles, repeat over any scene)
    for e in tiles["effects"]:
        add(e["id"], "sprites", (lambda e=e: rt.render_effect(e["kind"], seeded_rng(e["id"]))),
            kind=e["kind"], footprint=[1, 1], anchor=[12, 12], tile_role="effect")
    # --- 6 professions x (idle, working)
    for p, v in profs.items():
        c = chars[v["showcase"]]
        for st in ("idle", "working"):
            aid = f"profession_{c['culture']}_{c['era']}_{p}-{c['id']}_{st}"
            add(aid, "sprites", (lambda c=c, p=p, v=v, st=st: rch.render_sprite(c, "adult", p, v, st)),
                character=c["id"], profession=p, age="adult", footprint=[1, 1], anchor=[12, 23],
                sibling_states=["idle", "working"])
    # --- portraits: 12 characters x 8 expressions, plus age stages for the showcase trio
    for c in cast["characters"]:
        for ex in cast["expressions"]:
            aid = f"portrait_{c['culture']}_{c['era']}_{c['id']}-adult_{ex}"
            add(aid, "portraits", (lambda c=c, ex=ex: rch.render_portrait(c, "adult", ex)),
                character=c["id"], age="adult", expression=ex, anchor=[24, 47], sibling_states=cast["expressions"])
    for cid in cast["age_showcase"]:
        c = chars[cid]
        for age in cast["age_stages"]:
            aid = f"portrait_{c['culture']}_{c['era']}_{cid}-{tok(age)}_neutral"
            add(aid, "portraits", (lambda c=c, age=age: rch.render_portrait(c, age, "neutral")),
                character=cid, age=age, expression="neutral", anchor=[24, 47])
    # --- §13 simulation icons: 16x16 badges (circle = profession, rounded square = need, octagon = overlay)
    if icons:
        for rec in icons["icons"]:
            aid = f"icon_{icons['culture']}_{icons['era']}_{rec['name']}_{icons['state']}"
            add(aid, "icons", (lambda rec=rec: ric.render_icon(rec, icons)), group=rec["group"],
                shape=icons["groups"][rec["group"]]["shape"], footprint=None, anchor=[8, 8], tile_role="icon")
    # --- §19 editorial UI frames (9-slice) + narrative stamps / dividers
    if ui:
        base = dict(culture=ui["culture"], era=ui["era"], state=ui["state"])
        for p in ui["panels"]:
            fs = ui["frame"]["size"]
            add(f"ui_{base['culture']}_{base['era']}_{p['name']}-frame_{base['state']}", "ui",
                (lambda p=p: rui.render_frame(p)), size=(fs, fs), panel=p["name"], role="frame", mode=p["mode"],
                nine_slice=ui["frame"]["nine_slice"], edge_mode="tile", edge_period=p["edge_period"], footprint=None, anchor=[fs // 2, fs // 2], tile_role="ui")
            hw, hh = ui["header"]["size"]
            add(f"ui_{base['culture']}_{base['era']}_{p['name']}-header_{base['state']}", "ui",
                (lambda p=p: rui.render_header(p, ui["emblems"])), size=(hw, hh), panel=p["name"], role="header",
                mode=p["mode"], three_slice=ui["header"]["three_slice"], footprint=None, anchor=[hw // 2, hh // 2],
                tile_role="ui")
            cs = ui["corner_ornament"]["size"]
            add(f"ui_{base['culture']}_{base['era']}_{p['name']}-corner_{base['state']}", "ui",
                (lambda p=p: rui.render_corner(p)), size=(cs, cs), panel=p["name"], role="corner", mode=p["mode"],
                footprint=None, anchor=[0, 0], tile_role="ui")
        for st in ui["stamps"]:
            w, h = st["size"]
            add(f"narrative_{base['culture']}_{base['era']}_{st['name']}_{base['state']}", "ui",
                (lambda st=st: rui.render_stamp(st)), size=(w, h), kind=st["kind"], footprint=None,
                anchor=[w // 2, h // 2], tile_role="narrative")
    # (new sprites are appended LAST so the sheet UVs of every existing asset stay put)
    # --- T5 foliage: leaf-clump cutouts for painterly leaf-card canopies (own raw dir, packed in sprites.png)
    fol = extra.get("foliage")
    if fol:
        for cl in fol["clumps"]:
            add(cl["id"], "sprites", (lambda v=cl["variant"]: rfo.render_leaf_clump(v)), raw_dir="vegetation",
                kind="leaf-clump", variant_key=cl["variant"], footprint=[1, 1], anchor=[12, 12], tile_role="foliage",
                ramp=fol["ramp"], sibling_states=["base"])
    # --- T8 tall characters: 32x48, idle + walking-a/b for every cast member (column = character, row = state)
    tl = extra.get("tall")
    if tl:
        for st in tl["states"]:
            for c in cast["characters"]:
                add(f"character_{c['culture']}_{c['era']}_{c['id']}-tall_{st}", "sprites_tall",
                    (lambda c=c, st=st: rct.render_tall(c, st)), character=c["id"], age="adult", pose=st,
                    footprint=[1, 1], anchor=[16, 45], tile_role="character-tall", sibling_states=tl["states"])
    # --- T7 flipbooks: ONE asset per effect (a strip of N 24x24 frames) on the shelf-packed 'effects' sheet
    fx = extra.get("effects")
    if fx:
        fp = fx["frame_px"]
        for e in fx["effects"]:
            n = e["frames"]
            add(e["id"], "effects", (lambda e=e: rfx.render_strip(e["kind"], e["frames"])), size=(n * fp, fp), raw_dir="effects",
                kind=e["kind"], frames=n, fps=e["fps"], use=e["use"], footprint=[1, 1], anchor=[fp // 2, fp - 1],
                tile_role="flipbook", sibling_states=["loop"],
                animation={"frames": n, "fps": e["fps"], "frame_size": [fp, fp], "layout": "horizontal-strip", "loop": True})
    # --- world kit (appended after everything else): extra buildings, props, terrain and a crowd of extra villagers
    wk = extra.get("world_kit")
    if wk:
        for b in wk["buildings"]:
            for st in b["states"]:
                aid = f"{b['category']}_{b['biome']}_{b['era']}_{b['variant']}_{st}"
                add(aid, "sprites", (lambda b=b, st=st, aid=aid: rwk.render_kit_building(b["style"], st, seeded_rng(aid))),
                    kind=b["style"], footprint=[1, 1], anchor=[12, 23], tile_role="building", sibling_states=b["states"],
                    kit="world-kit")
        for e in wk["props"]:
            add(e["id"], "sprites", (lambda e=e: rwk.kit_prop(e["kind"], seeded_rng(e["id"]))),
                kind=e["kind"], footprint=[1, 1], anchor=[12, 23], tile_role="prop", kit="world-kit")
        for t in wk["terrain"]:
            add(t["id"], "sprites", (lambda t=t: rwk.kit_terrain(t["kind"], seeded_rng(t["id"]))),
                kind=t["kind"], footprint=[1, 1], anchor=[12, 12], tile_role="terrain", kit="world-kit")
        for c in wk["crowd"]:
            pre = f"character_{c['culture']}_{c['era']}_{c['id']}"
            add(f"{pre}-adult_idle", "sprites", (lambda c=c: rch.render_sprite(c, "adult")), character=c["id"], age="adult",
                footprint=[1, 1], anchor=[12, 23], kit="world-kit")
            for st in ("walking-a", "walking-b"):
                add(f"{pre}-adult_{st}", "sprites", (lambda c=c, st=st: rch.render_sprite(c, "adult", state=st)),
                    character=c["id"], age="adult", footprint=[1, 1], anchor=[12, 23], kit="world-kit")
            add(f"{pre}-tall_idle", "sprites_tall", (lambda c=c: rct.render_tall(c, "idle")), character=c["id"], age="adult",
                pose="idle", footprint=[1, 1], anchor=[16, 45], tile_role="character-tall", kit="world-kit")
            add(f"portrait_{c['culture']}_{c['era']}_{c['id']}-adult_neutral", "portraits",
                (lambda c=c: rch.render_portrait(c, "adult", "neutral")), character=c["id"], age="adult",
                expression="neutral", anchor=[24, 47], kit="world-kit")
    return specs


# ------------------------------------------------------------------ image <-> canvas
def canvas_to_image(c: Canvas, pal: Palette) -> Image.Image:
    im = Image.new("RGBA", (c.w, c.h), (0, 0, 0, 0))
    px = im.load()
    for y in range(c.h):
        for x in range(c.w):
            n = c.g[y][x]
            if n is not None:
                px[x, y] = pal.rgb(n) + (255,)
    return im


def image_rows(im: Image.Image):
    """2D list of '#RRGGBB' (opaque) or None (transparent)."""
    im = im.convert("RGBA")
    px = im.load()
    rows = []
    for y in range(im.height):
        row = []
        for x in range(im.width):
            r, g, b, a = px[x, y]
            row.append(None if a == 0 else "#%02X%02X%02X" % (r, g, b) if a == 255 else f"BADALPHA{a}")
        rows.append(row)
    return rows


def check_image(im: Image.Image, pal: Palette, sheet: str, label: str, size):
    """Return list of rule violations for one asset image."""
    errs = []
    size = (size, size) if isinstance(size, int) else tuple(size)
    if im.size != size:
        errs.append(f"{label}: size {im.size}, expected {size}")
        return errs
    rows = image_rows(im)
    bad = {v for row in rows for v in row if v is not None and v not in pal.hexes}
    if bad:
        errs.append(f"{label}: off-palette/semi-transparent pixels {sorted(bad)[:4]}")
        return errs
    if not any(v for row in rows for v in row):
        errs.append(f"{label}: fully transparent")
    cb = checkerboard_count(rows)
    if cb:
        errs.append(f"{label}: {cb} dithering checkerboard(s)")
    iso = isolated_count(rows)
    if iso > MAX_ISOLATED[sheet]:
        errs.append(f"{label}: {iso} isolated pixels (max {MAX_ISOLATED[sheet]}) - noisy detail")
    return errs


# ------------------------------------------------------------------ build
def _guard_write(root: Path, path: Path):
    p = path.resolve()
    if (root / "assets/hand_refined").resolve() in p.parents or p == (root / "assets/hand_refined").resolve():
        raise PipelineError(f"refusing to write inside assets/hand_refined: {path}")
    ok = [(root / "assets/raw_generated").resolve(), (root / "assets/packed").resolve()]
    if not any(o in p.parents for o in ok):
        raise PipelineError(f"refusing to write outside raw_generated/packed: {path}")


def _save(root, im, path):
    _guard_write(root, path)
    path.parent.mkdir(parents=True, exist_ok=True)
    im.save(path, format="PNG", optimize=False)


ACCESS = {
    "effect": "Weather is shown by streak/clump shape and motion direction, not colour alone; overlays stay sparse so tiles remain readable.",
    "terrain": "Terrain type is carried by texture shape (waves, rows, ridges), not hue alone.",
    "water": "Water is distinguished by wave/flow dashes and bank outlines, not colour alone.",
    "vegetation": "Canopy clusters have a lit/shaded form so forest reads in grayscale.",
    "prop": "Structure read by deck planks and railings; passable span is outlined.",
    "building": "Roof profile and silhouette identify the building type; construction shows scaffold, damage shows breach/rubble - state is never colour alone.",
    "character": "Identity via hair/headwear shape, body width, posture and props; age shown by proportions and cane.",
    "profession": "Profession read by held tool and headwear silhouette; working state raises the tool.",
    "portrait": "Emotion carried by brow angle, lids and mouth shape plus tear/sweat marks - not colour alone.",
    "icon": "Category is carried by badge SHAPE (circle/square/octagon) and glyph silhouette; light fill + dark outline give strong grayscale contrast on both PARCHMENT and INK panels.",
    "ui": "Panel type is distinguishable by edge decoration and header emblem, not colour alone; dark and light variants keep text-safe contrast.",
    "fauna": "Wildlife reads by silhouette and wing pose (up/down frames), never colour alone.",
    "narrative": "Seals and dividers are shape-coded (scalloped wax, ringed ink stamp, diamond rule, node-and-arrow chain); never colour alone.",
}
LAYER = {"effect": "weather_overlay", "terrain": "ground", "water": "ground", "vegetation": "ground_overlay", "prop": "structure",
         "building": "structure", "character": "actor", "profession": "actor", "portrait": "ui_portrait",
         "icon": "ui_icon", "ui": "ui_frame", "narrative": "ui_document", "fauna": "actor"}


def build(root: Path, quiet=False):
    root = Path(root).resolve()
    pal = Palette.load(root)
    cast, profs, tiles, layers = load_recipes(root)
    validate_recipes(cast, profs, tiles, layers)
    icons, ui = load_extra_recipes(root)
    extra = load_asset_recipes(root)
    specs = expand_specs(cast, profs, tiles, icons, ui, extra)
    ids = [s.id for s in specs]
    if len(ids) != len(set(ids)):
        raise PipelineError("duplicate asset ids")

    refined_dir = root / "assets/hand_refined"
    refined = {p.stem: p for p in refined_dir.glob("*.png")} if refined_dir.exists() else {}
    orphans = sorted(set(refined) - set(ids))

    images, sources, errors = {}, {}, []
    for s in specs:
        size = s.size
        cv = s.render()
        if s.meta.get("tile_role") in ("terrain", "transition", "road", "building", "prop"):
            cv.merge_isolated()                              # tiles/buildings: no stray single pixels
        cv.despeckle()                                       # and no dithering checkerboards, ever
        gen = canvas_to_image(cv, pal)                       # raises KeyError if off-palette name
        errors += check_image(gen, pal, s.sheet, f"{s.id} [generated]", size)
        _save(root, gen, root / "assets/raw_generated" / (s.raw_dir or s.sheet) / f"{s.id}.png")
        if s.id in refined:
            ref = Image.open(refined[s.id]).convert("RGBA")
            e = check_image(ref, pal, s.sheet, f"{s.id} [hand_refined]", size)
            errors += e
            images[s.id], sources[s.id] = ref, "hand_refined"
        else:
            images[s.id], sources[s.id] = gen, "generated"
    # remove stale generated files (only ever inside raw_generated)
    keep = {(s.raw_dir or s.sheet, f"{s.id}.png") for s in specs}
    for sub in sorted({"sprites", "portraits", "icons", "ui"} | {k[0] for k in keep}):
        d = root / "assets/raw_generated" / sub
        if d.exists():
            for f in d.glob("*.png"):
                if (sub, f.name) not in keep:
                    _guard_write(root, f)
                    f.unlink()
    if errors:
        raise PipelineError("art validation failed:\n  " + "\n  ".join(errors))

    # --- pack: fixed-cell grid sheets (sprites/portraits/icons) + one shelf-packed sheet for mixed-size UI art
    sheets, entries, sheet_info = {}, [], {}

    def make_entry(sp, sheet, x, y, col, row):
        m = dict(sp.meta)
        w, h = sp.size
        used = sorted({v for r in image_rows(images[sp.id]) for v in r if v})
        return {
            "id": sp.id, "sheet": f"{sheet}.png", "x": x, "y": y, "w": w, "h": h, "col": col, "row": row,
            "raw": f"assets/raw_generated/{sp.raw_dir or sheet}/{sp.id}.png",
            "grid": [-(-w // 24), -(-h // 24)], "pixels": [w, h],
            "pivot": m.pop("anchor"), "footprint": m.pop("footprint", None),
            "animation": m.pop("animation", None) or {"frames": 1, "fps": 0},
            "palette": used,
            "category": m.pop("category"), "culture_biome": m.pop("culture"), "era": m.pop("era"),
            "variant": m.pop("variant"), "state": m.pop("state"),
            "era_tags": [sp.meta["era"]], "culture_tags": [sp.meta["culture"]],
            "states": m.pop("sibling_states", None) or [sp.meta["state"]],
            "visual_layer": LAYER[sp.meta["category"]],
            "accessibility": ACCESS[sp.meta["category"]],
            "source": sources[sp.id], "author": "strata-art-pipeline" if sources[sp.id] == "generated" else "hand-refined",
            "details": {k: v for k, v in m.items()},
        }

    for sheet, cols in GRID_SHEETS:
        group = [s for s in specs if s.sheet == sheet]
        pw, ph = SHEET_PX[sheet]
        rows = -(-len(group) // cols)
        im = Image.new("RGBA", (cols * pw, rows * ph), (0, 0, 0, 0))
        for i, s in enumerate(group):
            col, row = i % cols, i // cols
            im.paste(images[s.id], (col * pw, row * ph))
            entries.append(make_entry(s, sheet, col * pw, row * ph, col, row))
        sheets[sheet] = im
        sheet_info[sheet] = {"file": f"{sheet}.png", "layout": "grid", "cell": [pw, ph], "columns": cols,
                             "size": list(im.size)}
        _save(root, im, root / "assets/packed" / f"{sheet}.png")
    for sheet, width in SHELF_SHEETS:                                                 # mixed-size art: shelf packing
        group = sorted((s for s in specs if s.sheet == sheet), key=lambda s: -s.size[1])   # tallest first; stable
        if not group:
            continue
        x = y = shelf_h = 0
        placed = []
        for s in group:
            w, h = s.size
            if x + w > width:
                x, y, shelf_h = 0, y + shelf_h, 0
            placed.append((s, x, y))
            x += w
            shelf_h = max(shelf_h, h)
        im = Image.new("RGBA", (width, y + shelf_h), (0, 0, 0, 0))
        for s, px_, py_ in placed:
            im.paste(images[s.id], (px_, py_))
            entries.append(make_entry(s, sheet, px_, py_, None, None))
        sheets[sheet] = im
        sheet_info[sheet] = {"file": f"{sheet}.png", "layout": "shelf", "size": list(im.size)}
        _save(root, im, root / "assets/packed" / f"{sheet}.png")
    for e in entries:                       # normalised texel-edge UVs [u0, v0, u1, v1], origin top-left (flipY = false)
        sw, sh = sheet_info[e["sheet"][:-4]]["size"]
        e["uv"] = [round(e["x"] / sw, 6), round(e["y"] / sh, 6), round((e["x"] + e["w"]) / sw, 6), round((e["y"] + e["h"]) / sh, 6)]
        an = e["animation"]
        if an["frames"] > 1:                # flipbook: per-frame pixel rects + UVs so the viewer never has to divide strips
            fw, fh = an["frame_size"]
            an["frames_px"] = [[e["x"] + i * fw, e["y"], fw, fh] for i in range(an["frames"])]
            an["frames_uv"] = [[round((e["x"] + i * fw) / sw, 6), round(e["y"] / sh, 6), round((e["x"] + (i + 1) * fw) / sw, 6),
                                round((e["y"] + fh) / sh, 6)] for i in range(an["frames"])]
    manifest = {"version": 1, "palette": pal.id, "sheets": sheet_info, "assets": entries}
    if extra.get("effects"):
        manifest["flipbooks"] = {e["kind"]: e["id"] for e in extra["effects"]["effects"]}
    if extra.get("foliage"):
        manifest["foliage"] = {"leaf_clumps": [c["id"] for c in extra["foliage"]["clumps"]], "ramp": extra["foliage"]["ramp"],
                               "ramp_hex": [pal.colors[n] for n in extra["foliage"]["ramp"]], "glint": pal.colors[extra["foliage"]["glint"]],
                               "card_px": [24, 24], "note": "cutout cards (alpha < 0.5 discarded); light them with the canopy sphere normal"}
    if extra.get("world_kit"):
        wk = extra["world_kit"]
        manifest["world_kit"] = {
            "buildings": [f"{b['category']}_{b['biome']}_{b['era']}_{b['variant']}" for b in wk["buildings"]],
            "props": [e["id"] for e in wk["props"]], "terrain": [t["id"] for t in wk["terrain"]],
            "crowd": [{"id": c["id"], "name": c["name"], "culture": c["culture"], "era": c["era"]} for c in wk["crowd"]],
            "note": "appended after all existing sprites; place them from the layout or era data as needed"}
    era_file = root / "data/art/recipes/era_signifiers.json"
    if era_file.exists():
        ids = {a["id"] for a in manifest["assets"]}
        eras = json.loads(era_file.read_text())["eras"]
        fb = manifest.get("flipbooks", {})
        errs = []
        for e in eras:
            if e["icon"] not in ids:
                errs.append(f"era {e['index']}: unknown icon {e['icon']}")
            errs += [f"era {e['index']}: unknown colour {n}" for n in e["accent"] + e["building_tint"] if n not in pal.colors]
            errs += [f"era {e['index']}: unknown flipbook {k}" for k in e["world_fx"] if k not in fb]
        if [e["index"] for e in eras] != list(range(1, len(eras) + 1)):
            errs.append("era indices must be 1..N in order")
        if errs:
            raise PipelineError("era_signifiers.json: " + "; ".join(errs))
        manifest["era_signifiers"] = [{**e, "icon_uv": next(a["uv"] for a in manifest["assets"] if a["id"] == e["icon"]),
                                       "accent_hex": [pal.colors[n] for n in e["accent"]],
                                       "world_fx_ids": [fb[k] for k in e["world_fx"]]} for e in eras]
    manifest["animations"] = annotate_animations(entries, tiles, cast, profs)

    # --- 3D / shader support data (NOT art sheets: these are data maps and are exempt from palette checks) ---
    lut_im, lut_info = palette_lut(pal)
    _save(root, lut_im, root / "assets/packed/palette_lut.png")
    manifest["palette_lut"] = lut_info
    lut3_im, lut3_info = palette_lut_3d(pal)
    _save(root, lut3_im, root / "assets/packed/palette_lut_3d.png")
    manifest["palette_lut_3d"] = lut3_info
    nrm = rch.normal_sheet(sheets["sprites"], SHEET_PX["sprites"][0])
    _save(root, nrm, root / "assets/packed/sprites_normal.png")
    manifest["data_maps"] = {"sprites_normal": {
        "file": "sprites_normal.png", "pairs_with": "sprites.png", "cell": list(SHEET_PX["sprites"]),
        "columns": GRID_SHEETS[0][1], "size": list(nrm.size),
        "encoding": "rgb = n*0.5+0.5 (+x right, +y up, +z toward viewer); alpha = sprite alpha; solid tiles are flat (128,128,255)",
        "note": "Same UV layout as sprites.png. A data map, not art: intentionally not on the palette."}}
    srf = rsf.surface_sheet(sheets["sprites"], SHEET_PX["sprites"][0])
    _save(root, srf, root / "assets/packed/sprites_surface.png")
    manifest["data_maps"]["sprites_surface"] = {
        "file": "sprites_surface.png", "pairs_with": "sprites.png", "cell": list(SHEET_PX["sprites"]),
        "columns": GRID_SHEETS[0][1], "size": list(srf.size),
        "encoding": "R brush/strata detail (128 neutral); G edge wear (255 on convex highlights + rims); B contact shadow/AO (255 open); A sprite alpha",
        "note": "Same UV layout as sprites.png. A data map, not art: intentionally not on the palette."}
    if "sprites_tall" in sheets:
        tw, th = SHEET_PX["sprites_tall"]
        nrm_t = rch.normal_sheet(sheets["sprites_tall"], SHEET_PX["sprites_tall"])
        _save(root, nrm_t, root / "assets/packed/sprites_tall_normal.png")
        manifest["data_maps"]["sprites_tall_normal"] = {
            "file": "sprites_tall_normal.png", "pairs_with": "sprites_tall.png", "cell": [tw, th],
            "columns": dict(GRID_SHEETS)["sprites_tall"], "size": list(nrm_t.size),
            "encoding": manifest["data_maps"]["sprites_normal"]["encoding"],
            "note": "Same UV layout as sprites_tall.png. A data map, not art."}
        srf_t = rsf.surface_sheet(sheets["sprites_tall"], SHEET_PX["sprites_tall"])
        _save(root, srf_t, root / "assets/packed/sprites_tall_surface.png")
        manifest["data_maps"]["sprites_tall_surface"] = {
            "file": "sprites_tall_surface.png", "pairs_with": "sprites_tall.png", "cell": [tw, th],
            "columns": dict(GRID_SHEETS)["sprites_tall"], "size": list(srf_t.size),
            "encoding": manifest["data_maps"]["sprites_surface"]["encoding"],
            "note": "Same UV layout as sprites_tall.png. A data map, not art."}
    layout = sc.build_layout(images, cast["characters"], profs, manifest.get("flipbooks"))
    lpath = root / "assets/packed/island_layout.json"
    _guard_write(root, lpath)
    lpath.write_text(json.dumps(layout, separators=(",", ":")) + "\n")
    manifest["island_layout"] = {"file": "island_layout.json", "size": layout["size"], "tile_px": layout["tile_px"],
                                 "buildings": len(layout["buildings"]), "villagers": len(layout["villagers"]),
                                 "professions": len(layout["professions"]), "props": len(layout["props"])}
    # --- scenes: composed from the validated tiles; palette-checked like everything else
    scene_entries = []
    for s in sc.build_scenes(images, pal, cast["characters"]):
        parse_name(s["id"])
        rows = image_rows(s["image"])
        bad = {v for r in rows for v in r if v is None or v not in pal.hexes}
        if bad:
            raise PipelineError(f"scene {s['id']}: off-palette or transparent pixels {sorted(map(str, bad))[:4]}")
        _save(root, s["image"], root / "assets/packed/scenes" / f"{s['id']}.png")
        m = parse_name(s["id"])
        scene_entries.append({"id": s["id"], "file": f"scenes/{s['id']}.png", "pixels": list(s["image"].size),
                              "category": "scene", "culture_biome": m["culture"], "era": m["era"],
                              "variant": m["variant"], "state": m["state"], "tile_size": 24,
                              "palette": sorted({v for r in rows for v in r}), "details": s["meta"]})
    manifest["scenes"] = scene_entries
    mpath = root / "assets/packed/manifest.json"
    _guard_write(root, mpath)
    mpath.write_text(json.dumps(manifest, indent=1) + "\n")
    table = summary_table(manifest)
    ipath = root / "assets/packed/asset_index.md"
    _guard_write(root, ipath)
    ipath.write_text(table + "\n")
    if not quiet:
        print(table)
        if orphans:
            print(f"\nWARNING: hand_refined files with no matching recipe id (ignored): {orphans}")
    return manifest


WALK_CYCLE = ("walking-a", "walking-c", "walking-b", "walking-d")   # contact L -> passing -> contact R -> passing
WALK_STRIDE_TILES = 0.6        # distance covered by one full 4-frame cycle: frames advance with distance, so feet never slide
WALK_SPEED_TILES = 1.9         # default stroll speed (tiles / second) -> ~12.7 frames per second


def annotate_animations(entries, tiles, cast, profs):
    """Fill each entry's `animation` block and return the list of named sequences (also in manifest["animations"]).

    `drive` says what advances the frames: "time" (fps), "distance" (walk cycles: one cycle per stride_tiles moved),
    or "lifetime" (particles: the sequence is spread over the particle's life).
    """
    by = {e["id"]: e for e in entries}
    seqs = []

    def seq(name, ids, fps, drive="time", **extra):
        ids = [i for i in ids if i in by]
        if len(ids) < 2:
            return
        s_ = {"name": name, "frames": ids, "fps": fps, "drive": drive, **extra}
        seqs.append(s_)
        for k, i in enumerate(ids):
            by[i]["animation"] = {"frames": len(ids), "fps": fps, "sequence": name, "index": k, "drive": drive, **extra}

    for an in tiles.get("animated", []):
        pre = an["base"].rsplit("_", 1)[0]
        seq(an["base"], [an["base"]] + [f"{pre}_flow-{k}" for k in (1, 2, 3)], an["fps"])
    for c in cast["characters"]:
        pre = f"character_{c['culture']}_{c['era']}_{c['id']}-adult"
        seq(f"{pre}_walk", [f"{pre}_{st}" for st in WALK_CYCLE], round(4 * WALK_SPEED_TILES / WALK_STRIDE_TILES, 2),
            drive="distance", stride_tiles=WALK_STRIDE_TILES, speed_tiles=WALK_SPEED_TILES, rest=f"{pre}_idle")
    chars = {c["id"]: c for c in cast["characters"]}
    for p, v in profs.items():
        c = chars[v["showcase"]]
        pre = f"profession_{c['culture']}_{c['era']}_{p}-{c['id']}"
        seq(f"{pre}_work", [f"{pre}_idle", f"{pre}_working"], 2)
    for ea in tiles.get("element_animations", []):
        seq(ea["frames"][0].rsplit("_", 1)[0] if "frames" in ea else ea["sequence"][0].rsplit("_", 1)[0],
            ea["sequence"], ea["fps"], drive="lifetime" if ea.get("mode") == "lifetime" else "time")
    return seqs


def palette_lut(pal: Palette):
    """1-row RGBA PNG of every official palette hex, for a WebGL palette-snap shader.

    Layout: [base colours][dawn ramp][sunset ramp][night ramp]; each segment is de-duplicated on its own, so a shader
    snaps against `base` + the segment of the current time of day (noon = base only).
    """
    segs, texels = {}, []

    def add(label, hexes):
        seen, out = set(), []
        for h in hexes:
            if h not in seen:
                seen.add(h)
                out.append(h)
        segs[label] = {"offset": len(texels), "count": len(out)}
        texels.extend(out)

    add("base", pal.colors.values())
    for st in ("dawn", "sunset", "night"):
        add(st, pal.lighting.get(st, {}).values())
    im = Image.new("RGBA", (len(texels), 1))
    for i, h in enumerate(texels):
        im.putpixel((i, 0), tuple(int(h[k:k + 2], 16) for k in (1, 3, 5)) + (255,))
    info = {"file": "palette_lut.png", "width": len(texels), "height": 1, "count": len(texels), "segments": segs,
            "ink_index": texels.index(pal.colors["ink"]),
            "note": "texel i = i-th palette hex; snap to nearest over base + the active ramp segment. A data texture."}
    return im, info


LUT3_CUBE = 16
LUT3_STATES = ("noon", "dawn", "sunset", "night")      # row order; "noon" = the base palette on its own
LUT3_WEIGHTS = (2, 4, 3)                                # perceptual RGB weights (same metric as the 1-D LUT / old shader loop)


def palette_lut_3d(pal: Palette):
    """16x16x16 RGB -> palette cube(s) packed for a single texelFetch (O(1) palette lock; no per-pixel loops).

    A palette colour owns the cell it falls in (so exact palette colours - INK especially - snap to themselves); every
    other cell takes the nearest palette colour to the cell centre.

    Layout: texel(x = r + 16*b, y = row*16 + g) with r,g,b in 0..15 (channel value = i*17). Row 0 is the 256x16
    cube for the base palette; rows 1-3 are the same cube restricted to base + dawn / sunset / night ramp, so the
    shader just adds `row*16` for the active time of day. Every texel is an official palette colour.
    """
    def uniq(hexes):
        seen, out = set(), []
        for h in hexes:
            if h not in seen:
                seen.add(h)
                out.append(tuple(int(h[k:k + 2], 16) for k in (1, 3, 5)))
        return out

    base = uniq(pal.colors.values())
    sets = {"noon": base}
    for st in LUT3_STATES[1:]:
        sets[st] = uniq(list(pal.colors.values()) + list(pal.lighting.get(st, {}).values()))
    wr, wg, wb = LUT3_WEIGHTS
    n = LUT3_CUBE
    im = Image.new("RGBA", (n * n, n * len(LUT3_STATES)))
    px = im.load()
    cell = lambda c: tuple(int(v / 255 * (n - 1) + 0.5) for v in c)        # same rounding as the shader: floor(c*15+0.5)
    for row, st in enumerate(LUT3_STATES):
        cols = sets[st]
        owner = {}                                                           # a palette colour owns the cell it falls in,
        for c in cols:                                                       # so exact palette colours (INK!) snap to
            owner.setdefault(cell(c), c)                                     # themselves; first in palette order wins
        for b in range(n):
            tb = b * 17
            for g in range(n):
                tg = g * 17
                for r in range(n):
                    tr = r * 17
                    best = owner.get((r, g, b)) or min(
                        cols, key=lambda c: wr * (c[0] - tr) ** 2 + wg * (c[1] - tg) ** 2 + wb * (c[2] - tb) ** 2)
                    px[r + n * b, row * n + g] = best + (255,)
    info = {"file": "palette_lut_3d.png", "size": list(im.size), "cube": n,
            "rows": {st: i for i, st in enumerate(LUT3_STATES)},
            "layout": "texel(x = r + 16*b, y = row*16 + g); channel value = index*17; sample with texelFetch(floor(c*15+0.5)); a palette colour owns its own cell",
            "weights": list(LUT3_WEIGHTS), "colours": {st: len(sets[st]) for st in LUT3_STATES},
            "note": "Row 0 = the 256x16 base-palette cube. A data texture, not art."}
    return im, info


def summary_table(manifest) -> str:
    rows = manifest["assets"]
    w = max(len(r["id"]) for r in rows)
    lines = [f"{'ASSET ID':<{w}}  {'SHEET':<9}  {'X':>4}  {'Y':>4}  {'SIZE':<6}  {'SOURCE':<13}",
             f"{'-' * w}  {'-' * 9}  {'-' * 4}  {'-' * 4}  {'-' * 6}  {'-' * 13}"]
    for r in rows:
        lines.append(f"{r['id']:<{w}}  {r['sheet'][:-4]:<9}  {r['x']:>4}  {r['y']:>4}  "
                     f"{str(r['w']) + 'x' + str(r['h']):<6}  {r['source']:<13}")
    by = {}
    for r in rows:
        by[r["category"]] = by.get(r["category"], 0) + 1
    lines.append("")
    if manifest.get("scenes"):
        lines.append("SCENES (assets/packed/scenes/)")
        for s in manifest["scenes"]:
            lines.append(f"  {s['id']:<52} {s['pixels'][0]}x{s['pixels'][1]} px  {s['details'].get('buildings', '')} buildings")
        lines.append("")
    if manifest.get("palette_lut"):
        L = manifest["palette_lut"]
        lines.append(f"SHADER DATA  palette_lut_3d.png {manifest['palette_lut_3d']['size'][0]}x{manifest['palette_lut_3d']['size'][1]}; palette_lut.png {L['width']}x1 ({', '.join(f'{k}={v['count']}' for k, v in L['segments'].items())});"
                     f" sprites_normal.png {manifest['data_maps']['sprites_normal']['size'][0]}x{manifest['data_maps']['sprites_normal']['size'][1]};"
                     f" island_layout.json")
        lines.append("")
    lines.append("TOTAL %d assets (%s)" % (len(rows), ", ".join(f"{k}={v}" for k, v in sorted(by.items()))))
    for k, v in manifest["sheets"].items():
        layout = f"{v['cell'][0]}x{v['cell'][1]} cells, {v['columns']} columns" if v.get("layout") == "grid" else "shelf-packed (mixed sizes)"
        lines.append(f"  {v['file']}: {v['size'][0]}x{v['size'][1]} px, {layout}")
    return "\n".join(lines)


# ------------------------------------------------------------------ validate (existing outputs)
def validate(root: Path):
    root = Path(root).resolve()
    pal = Palette.load(root)
    man = json.loads((root / "assets/packed/manifest.json").read_text())
    errs = []
    for sh, info in man["sheets"].items():
        im = Image.open(root / "assets/packed" / info["file"]).convert("RGBA")
        if list(im.size) != info["size"]:
            errs.append(f"{sh}: sheet size mismatch")
        bad = {v for r in image_rows(im) for v in r if v is not None and v not in pal.hexes}
        if bad:
            errs.append(f"{sh}: off-palette pixels {sorted(bad)[:4]}")
    for e in man["assets"]:
        try:
            parse_name(e["id"])
        except PipelineError as ex:
            errs.append(str(ex))
    dims = {e["id"]: tuple(e["pixels"]) for e in man["assets"]}
    sheet_of = {e["id"]: e["sheet"][:-4] for e in man["assets"]}
    for dd in sorted(p for p in (root / "assets/raw_generated").iterdir() if p.is_dir()):
        for f in sorted(dd.glob("*.png")):
            errs += check_image(Image.open(f), pal, sheet_of.get(f.stem, dd.name), f.stem, dims.get(f.stem, SHEET_PX.get(dd.name, (24, 24))))
    for f in sorted((root / "assets/hand_refined").glob("*.png")):
        try:
            parse_name(f.stem)
        except PipelineError as ex:
            errs.append(str(ex))
            continue
        if f.stem not in dims:
            errs.append(f"{f.stem} [hand_refined]: no matching asset in manifest")
            continue
        errs += check_image(Image.open(f), pal, sheet_of[f.stem], f"{f.stem} [hand_refined]", dims[f.stem])
    lut = man.get("palette_lut")
    if lut:
        with Image.open(root / "assets/packed" / lut["file"]) as raw:
            li = raw.convert("RGBA")
        if li.size != (lut["width"], 1):
            errs.append("palette_lut.png size mismatch")
        bad = {"#%02X%02X%02X" % li.getpixel((i, 0))[:3] for i in range(li.width)} - pal.hexes
        if bad:
            errs.append(f"palette_lut.png has non-palette hexes {sorted(bad)[:4]}")
    l3 = man.get("palette_lut_3d")
    if l3:
        with Image.open(root / "assets/packed" / l3["file"]) as raw:
            li3 = raw.convert("RGBA")
        if list(li3.size) != l3["size"]:
            errs.append("palette_lut_3d.png size mismatch")
        bad = {"#%02X%02X%02X" % li3.getpixel((x, y))[:3] for x in range(li3.width) for y in range(li3.height)} - pal.hexes
        if bad:
            errs.append(f"palette_lut_3d.png has non-palette hexes {sorted(bad)[:4]}")
    for k, v in man.get("data_maps", {}).items():
        with Image.open(root / "assets/packed" / v["file"]) as d:
            dsize = list(d.size)
        if dsize != man["sheets"][v["pairs_with"][:-4]]["size"]:
            errs.append(f"{k}: size does not match {v['pairs_with']}")
    if errs:
        raise PipelineError("validation failed:\n  " + "\n  ".join(errs))
    print(f"OK: {len(man['assets'])} assets, all palette/naming/noise rules pass")


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("command", choices=["build", "validate", "list"])
    ap.add_argument("--root", default=".")
    ap.add_argument("--quiet", action="store_true", help="skip the summary table")
    a = ap.parse_args(argv)
    try:
        if a.command == "build":
            build(Path(a.root), quiet=a.quiet)
        elif a.command == "validate":
            validate(Path(a.root))
        else:
            print(summary_table(json.loads((Path(a.root) / "assets/packed/manifest.json").read_text())))
    except PipelineError as e:
        print(f"ERROR: {e}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
