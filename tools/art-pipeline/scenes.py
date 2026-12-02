"""Composes the vertical-slice scenes from validated tiles (Art Bible §19 'World' + 'Settlement').

  * a 40x30-tile volcanic island map
  * a 16-building village view cropped from it (intact / construction / damaged buildings)
  * 4 time-of-day lighting states (dawn, noon, sunset, night) and 3 weather conditions
    (rain, ashfall, fog)

Lighting is a palette swap: every colour is tinted, then snapped to the nearest colour of the
core palette, so scenes remain strictly on-palette (no new hexes, no alpha blending).
"""
from __future__ import annotations

import math

from PIL import Image

from canvas import seeded_rng

W, H, TS = 40, 30, 24
VOLCANO = (15, 10)
VILLAGE = (11, 16, 30, 26)      # x0, y0, x1, y1 (inclusive) - forced to be buildable land
CROP = (8, 14, 35, 28)          # village view crop in tiles (x0, y0, x1, y1 exclusive)

# material -> base tile id
BASE = {
    "deep": "water_coastal_origins_deep-a_base", "shallow": "water_coastal_origins_shallow-a_base",
    "sand": "terrain_coastal_origins_beach-a_base", "grass": "terrain_woodland_origins_meadow-a_base",
    "forest": "vegetation_woodland_origins_forest-a_base", "rock": "terrain_highland_origins_mountain-a_base",
    "fertile": "terrain_farmland_village_fertile-a_base", "ash": "terrain_volcanic_origins_ash-a_base",
    "lava": "terrain_volcanic_origins_lava-a_base",
}
# (this cell's material, neighbouring material) -> transition tile whose edge (north) faces the neighbour
TRANS = {
    ("grass", "sand"): "terrain_coastal_origins_grass-sand_base",
    ("sand", "shallow"): "terrain_coastal_origins_sand-shallow_base",
    ("shallow", "deep"): "water_coastal_origins_shallow-deep_base",
    ("grass", "forest"): "vegetation_woodland_origins_grass-forest_base",
    ("grass", "rock"): "terrain_highland_origins_grass-rock_base",
    ("grass", "fertile"): "terrain_farmland_village_grass-fertile_base",
    ("ash", "grass"): "terrain_volcanic_origins_ash-grass_base",
    ("ash", "lava"): "terrain_volcanic_origins_lava-edge_base",
}
ROT = {"N": None, "E": Image.Transpose.ROTATE_270, "S": Image.Transpose.ROTATE_180, "W": Image.Transpose.ROTATE_90}
DIRS = {"N": (0, -1), "E": (1, 0), "S": (0, 1), "W": (-1, 0)}

GRADES = {"dawn": True, "noon": None, "sunset": True, "night": True}   # ramps live in the palette file


# ------------------------------------------------------------------ terrain generation
def _noise(rng, cell):
    gw, gh = (W + 40) // cell + 3, (H + 40) // cell + 3
    lat = [[rng.random() for _ in range(gw)] for _ in range(gh)]

    def f(x, y):
        fx, fy = x / cell, y / cell
        x0, y0 = int(fx), int(fy)
        tx, ty = fx - x0, fy - y0
        tx, ty = tx * tx * (3 - 2 * tx), ty * ty * (3 - 2 * ty)
        a = lat[y0][x0] * (1 - tx) + lat[y0][x0 + 1] * tx
        b = lat[y0 + 1][x0] * (1 - tx) + lat[y0 + 1][x0 + 1] * tx
        return a * (1 - ty) + b * ty
    return f


def generate_island(seed="strata-island-a"):
    rng = seeded_rng(seed)
    n1, n2, n3 = _noise(rng, 7), _noise(rng, 3), _noise(rng, 5)
    vx0, vy0, vx1, vy1 = VILLAGE
    mat = [[None] * W for _ in range(H)]
    for y in range(H):
        for x in range(W):
            dx, dy = (x - 20.5) / 19.0, (y - 15.0) / 13.5
            r = math.hypot(dx, dy)
            h = 1.0 - r ** 1.7 + (n1(x, y) - 0.5) * 0.55 + (n2(x, y) - 0.5) * 0.18
            dv = math.hypot(x - VOLCANO[0], y - VOLCANO[1])
            h += max(0.0, 1 - dv / 8.5) * 0.55
            if vx0 - 1 <= x <= vx1 + 3 and vy0 - 2 <= y <= vy1:
                h = max(h, 0.45)
            if h < 0.10:
                m = "deep"
            elif h < 0.22:
                m = "shallow"
            elif h < 0.30:
                m = "sand"
            else:
                if dv < 1.7:
                    m = "lava"
                elif dv < 3.1:
                    m = "ash"
                elif dv < 6.4 or h > 0.92:
                    m = "rock"
                elif n3(x, y) > 0.60 and h > 0.42:
                    m = "forest"
                else:
                    m = "grass"
            mat[y][x] = m
    # village plain: grass, beach on the south rim, a fertile belt for the farm
    for y in range(vy0 - 1, vy1 + 2):
        for x in range(vx0 - 1, vx1 + 3):
            if mat[y][x] in ("deep", "shallow", "rock", "forest", "ash", "lava", "fertile"):
                mat[y][x] = "grass"
    for x in range(vx0 - 2, vx1 + 4):
        if mat[vy1 + 1][x] == "grass":
            mat[vy1 + 1][x] = "sand"
    for y in (24, 25):
        for x in range(12, 20):
            mat[y][x] = "fertile"
    # river: mountain foot -> east side of the village -> south coast (deterministic path, no double lines)
    path = [(24, y) for y in range(13, 16)] + [(x, 15) for x in range(25, 32)] + [(31, y) for y in range(16, H)]
    river = []
    for (x, y) in path:
        if mat[y][x] in ("deep", "shallow"):
            break
        river.append((x, y))
    for (x, y) in river:
        mat[y][x] = "river"
    # scattered trees on open grass outside the village plain
    for y in range(H):
        for x in range(W):
            inside = vx0 - 2 <= x <= vx1 + 4 and vy0 - 3 <= y <= vy1 + 2
            if mat[y][x] == "grass" and not inside and n3(x + 17, y + 5) > 0.70:
                mat[y][x] = "forest"
    return mat, river


# ------------------------------------------------------------------ composition
def _flip(im, rng):
    if rng.random() < 0.5:
        im = im.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
    return im


OPS = {"flipx": Image.Transpose.FLIP_LEFT_RIGHT, "flipy": Image.Transpose.FLIP_TOP_BOTTOM,
       "rot90": Image.Transpose.ROTATE_90, "rot180": Image.Transpose.ROTATE_180, "rot270": Image.Transpose.ROTATE_270}
ROT_OP = {"N": None, "E": "rot270", "S": "rot180", "W": "rot90"}


def apply_ops(im, ops):
    for o in ops:
        im = im.transpose(OPS[o])
    return im


def uv_corners(ops):
    """Source-tile corner index (TL=0, TR=1, BR=2, BL=3) that lands on each output corner [TL, TR, BR, BL].

    Lets a 3D viewer reproduce the exact rotation/flip applied to a 2D tile with a UV permutation.
    """
    probe = Image.new("L", (2, 2))
    for (x, y), v in (((0, 0), 0), ((1, 0), 1), ((1, 1), 2), ((0, 1), 3)):
        probe.putpixel((x, y), v)
    probe = apply_ops(probe, ops)
    return [probe.getpixel(p) for p in ((0, 0), (1, 0), (1, 1), (0, 1))]


def build_island(images, seed="strata-island-a"):
    """Returns (ground Image, info dict). `images` maps asset id -> RGBA Image.

    info["cells"][(x, y)] = (tile id, ops, kind) records exactly what was pasted, for the 3D viewer export.
    """
    rng = seeded_rng(seed, "tiles")
    mat, river = generate_island(seed)
    rset = set(river)
    ground = Image.new("RGBA", (W * TS, H * TS), (0, 0, 0, 0))
    cells = {}

    def at(x, y):
        return mat[y][x] if 0 <= x < W and 0 <= y < H else "deep"

    def put(x, y, tid, ops, kind):
        ground.paste(apply_ops(images[tid], ops), (x * TS, y * TS))
        cells[(x, y)] = (tid, list(ops), kind)

    # roads: main street + north-south lane + causeway over the river
    vx0, vy0, vx1, vy1 = VILLAGE
    road = {(x, 21) for x in range(vx0 + 1, 33)} | {(20, y) for y in range(17, 24)}
    bridge = {(p) for p in rset if p in road}
    road -= {p for p in road if p in rset and p not in bridge}
    for x in (31, 32):
        if at(x, 21) == "deep" or at(x, 21) == "shallow":
            mat[21][x] = "grass"
    for y in range(H):
        for x in range(W):
            m = mat[y][x]
            if (x, y) in rset:
                nb = lambda dx, dy: (x + dx, y + dy) in rset
                n_, s_, e_, w_ = nb(0, -1), nb(0, 1), nb(1, 0), nb(-1, 0)
                ops = []
                if (n_ or s_) and not (e_ or w_) or (n_ and s_):
                    tid = "water_riverine_origins_river-ns_base"
                elif (e_ or w_) and not (n_ or s_):
                    tid = "water_riverine_origins_river-ew_base"
                else:
                    tid = "water_riverine_origins_river-bend-ne_base"
                    if s_ and e_:
                        ops = ["flipy"]
                    elif n_ and w_:
                        ops = ["flipx"]
                    elif s_ and w_:
                        ops = ["rot180"]
                kind = "river"
                if (x, y) in bridge:
                    tid, ops, kind = "prop_riverine_village_bridge-ew_intact", [], "bridge"
                put(x, y, tid, ops, kind)
                continue
            if (x, y) in road:
                n_, s_, e_, w_ = ((x, y - 1) in road, (x, y + 1) in road, (x + 1, y) in road, (x - 1, y) in road)
                cnt = n_ + s_ + e_ + w_
                ops = []
                if cnt >= 3:
                    tid = "terrain_riverine_village_road-cross_intact"
                elif n_ and s_ or (cnt == 1 and (n_ or s_)):
                    tid = "terrain_riverine_village_road-ns_intact"
                elif e_ and w_ or cnt == 1:
                    tid = "terrain_riverine_village_road-ew_intact"
                else:
                    tid = "terrain_riverine_village_road-bend-se_intact"
                    if s_ and w_:
                        ops = ["flipx"]
                    elif n_ and e_:
                        ops = ["flipy"]
                    elif n_ and w_:
                        ops = ["rot180"]
                put(x, y, tid, ops, "road")
                continue
            tid, ops = None, []
            for d, (dx, dy) in DIRS.items():
                nm = "river" if (x + dx, y + dy) in rset else at(x + dx, y + dy)
                t_ = TRANS.get((m, nm))
                if t_ and nm != m:
                    tid = t_
                    ops = [ROT_OP[d]] if ROT_OP[d] else []
                    break
            if tid is None:
                alt = {"rock": ("terrain_highland_origins_mountain-b_base" if math.hypot(x - VOLCANO[0], y - VOLCANO[1]) < 4.6 and (x * 5 + y * 3) % 3 == 0
                                else "terrain_highland_origins_mountain-a_base" if (x * 7 + y * 13) % 5 == 0
                                else "terrain_highland_origins_scree-a_base"),
                       "forest": "vegetation_woodland_origins_forest-b_base" if rng.random() < 0.25 else None,
                       "fertile": "terrain_farmland_village_fertile-b_base" if (x + y) % 3 == 0 else None}.get(m)
                tid = alt or BASE[m]
                if m in ("deep", "shallow", "grass", "sand", "ash", "rock"):
                    ops = ["flipx"] if rng.random() < 0.5 else []     # same single rng draw as before
            put(x, y, tid, ops, "terrain")
    return ground, dict(materials=mat, river=river, road=road, bridge=bridge, cells=cells)


def village_layout():
    """(tile x, tile y, variant, state). 16 buildings along the main street and lane."""
    return [
        (12, 20, "house-a", "intact"), (13, 20, "house-b", "intact"), (14, 20, "workshop-a", "intact"),
        (15, 20, "house-c", "intact"), (17, 20, "market-a", "intact"), (18, 20, "house-a", "intact"),
        (22, 20, "house-d", "damaged"), (23, 20, "house-b", "intact"), (24, 20, "house-c", "intact"),
        (12, 22, "house-c", "construction"), (13, 22, "house-d", "intact"), (14, 22, "house-a", "intact"),
        (16, 22, "house-b", "intact"), (17, 22, "house-c", "intact"), (22, 22, "civic-a", "intact"),
        (23, 22, "house-a", "intact"), (15, 18, "house-b", "intact"), (22, 18, "house-c", "intact"),
        (14, 24, "farm-a", "intact"),
    ]


def village_folk():
    """(tile x, tile y, character id, action): villagers on the streets, showing the new action loops."""
    return [
        (14, 21, "mara", "walking-a"), (16, 21, "tomas", "carrying"), (18, 21, "sela", "socializing"),
        (19, 21, "odo", "arguing"), (21, 21, "hale", "walking-b"), (23, 21, "nia", "celebrating"),
        (20, 19, "kerr", "eating"), (25, 21, "zuri", "walking-a"), (19, 23, "lumi", "grieving"),
        (24, 23, "yara", "illness"), (18, 17, "iven", "carrying"), (27, 21, "brann", "walking-c"),
    ]


def village_professions():
    """(tile x, tile y, profession): the six professions standing at their workplaces (3D viewer)."""
    return [(30, 22, "fisher"), (16, 25, "farmer"), (14, 19, "smith"),
            (21, 19, "healer"), (17, 19, "merchant"), (22, 21, "priest")]


# boats ply straight deep-water lanes (the island fills most of the map), turning about at each end
BOAT_LANES = [((1.5, 3.5), (1.5, 26.5)), ((4.5, 0.5), (36.5, 0.5)), ((2.5, 28.6), (16.5, 28.6)), ((37.5, 22.5), (38.6, 28.6))]
GULL_LOOPS = [(33.0, 24.0, 2.6, 4.2), (20.0, 20.5, 4.5, 5.0), (8.0, 27.0, 3.0, 4.6)]     # (cx, cy, radius, altitude)
LANTERNS = [(12, 21), (17, 21), (20, 22), (24, 21), (28, 21), (20, 19)]     # street lanterns (night glow, torchlight)


VARIANT_ID = {
    "house-a": "building_coastal_village_house-a", "house-b": "building_highland_village_house-b",
    "house-c": "building_riverine_village_house-c", "house-d": "building_ashland_village_house-d",
    "market-a": "building_harbor_town_market-a", "workshop-a": "building_highland_town_workshop-a",
    "farm-a": "building_terraced_village_farm-a", "civic-a": "building_riverine_institutions_civic-a",
}


def place_village(ground, images, info, cast=None):
    scene = ground.copy()
    placed = []
    for (x, y, variant, state) in sorted(village_layout(), key=lambda b: b[1]):
        info["materials"][y][x] = info["materials"][y][x]
        base = images[BASE["grass"]]
        scene.paste(base, (x * TS, y * TS))
        spr = images[f"{VARIANT_ID[variant]}_{state}"]
        scene.alpha_composite(spr, (x * TS, y * TS))
        placed.append(f"{VARIANT_ID[variant]}_{state}")
    folk = []
    chars = {c["id"]: c for c in (cast or [])}
    for (x, y, cid, act) in sorted(village_folk(), key=lambda f: f[1]):
        c = chars[cid]
        sid = f"character_{c['culture']}_{c['era']}_{cid}-adult_{act}"
        scene.alpha_composite(images[sid], (x * TS, y * TS))
        folk.append(sid)
    return scene, placed, folk


def crop_tiles(img, box):
    x0, y0, x1, y1 = box
    return img.crop((x0 * TS, y0 * TS, x1 * TS, y1 * TS))


def add_weather(img, overlay, seed):
    rng = seeded_rng(seed)
    out = img.copy()
    for ty in range(img.height // TS):
        for tx in range(img.width // TS):
            t = _flip(overlay, rng)
            if rng.random() < 0.5:
                t = t.transpose(Image.Transpose.FLIP_TOP_BOTTOM)
            out.alpha_composite(t, (tx * TS, ty * TS))
    return out


def grade(img, state, pal):
    """Time-of-day grade: each base colour maps to its explicit lighting-ramp partner from the palette file."""
    if GRADES[state] is None:
        return img.copy()
    ramp = pal.lighting[state]
    hex_to = {}
    for name, hx in pal.colors.items():
        if name in ramp:
            hex_to.setdefault(hx, ramp[name])
    out = img.copy()
    px = out.load()
    for y in range(out.height):
        for x in range(out.width):
            r, g, b, a = px[x, y]
            if a:
                hx = "#%02X%02X%02X" % (r, g, b)
                t = hex_to.get(hx, hx)
                px[x, y] = (int(t[1:3], 16), int(t[3:5], 16), int(t[5:7], 16), 255)
    return out


# ------------------------------------------------------------------ public entry
def build_scenes(images, pal, cast=None):
    """Return list of dicts: id, image, meta."""
    ground, info = build_island(images)
    full, placed, folk = place_village(ground, images, info, cast)
    crop = crop_tiles(full, CROP)
    out = []
    out.append(dict(id="scene_volcanic_village_island-map_noon", image=full,
                    meta=dict(tiles=[W, H], kind="island-map", buildings=len(placed), villagers=len(folk),
                              features=["volcano", "river", "coast", "mountain", "forest", "fertile", "village"])))
    for st in ("dawn", "noon", "sunset", "night"):
        out.append(dict(id=f"scene_volcanic_village_village-view_{st}", image=grade(crop, st, pal),
                        meta=dict(tiles=[CROP[2] - CROP[0], CROP[3] - CROP[1]], kind="village-view", lighting=st,
                                  buildings=len(placed), building_ids=sorted(set(placed)), villagers=len(folk),
                                  villager_actions=sorted({f.rsplit("_", 1)[1] for f in folk}),
                                  states_shown=sorted({p.rsplit("_", 1)[1] for p in placed}))))
    for (wid, kind, st) in (("village-rain", "rain-light", "noon"), ("village-ashfall", "ashfall", "sunset"),
                            ("village-fog", "fog-low", "dawn")):
        ov = images[f"effect_volcanic_origins_{kind}_overlay"]
        base = grade(add_weather(crop, ov, f"w-{wid}"), st, pal) if kind != "fog-low" else \
            add_weather(grade(crop, st, pal), ov, f"w-{wid}")
        out.append(dict(id=f"scene_volcanic_village_{wid}_{st}", image=base,
                        meta=dict(tiles=[CROP[2] - CROP[0], CROP[3] - CROP[1]], kind="weather-view", weather=kind,
                                  lighting=st, buildings=len(placed), villagers=len(folk))))
    return out


PROP_IDS = {
    "tree-a": "vegetation_woodland_origins_tree-a_base", "tree-b": "vegetation_woodland_origins_tree-b_base",
    "palm": "vegetation_coastal_origins_palm-a_base", "shrub-a": "vegetation_woodland_origins_shrub-a_base",
    "shrub-b": "vegetation_woodland_origins_shrub-b_base", "reeds": "vegetation_riverine_origins_reeds-a_base",
    "rock-a": "prop_volcanic_origins_rock-a_intact", "rock-b": "prop_volcanic_origins_rock-b_intact",
    "crate": "prop_harbor_town_crate-a_intact", "barrel": "prop_harbor_town_barrel-a_intact",
    "haystack": "prop_terraced_village_haystack-a_intact",
}
# hand-placed working props around the market, workshop, civic square and farm: (kind, tile x, tile y, offset x, offset y)
PROP_ANCHORS = [
    ("crate", 16, 20, 0.30, 0.66), ("barrel", 16, 20, 0.74, 0.42), ("crate", 13, 19, 0.38, 0.62),
    ("barrel", 21, 22, 0.52, 0.55), ("barrel", 15, 19, 0.30, 0.70), ("crate", 19, 22, 0.62, 0.48),
    ("haystack", 19, 24, 0.55, 0.60), ("haystack", 11, 24, 0.40, 0.55), ("crate", 21, 19, 0.70, 0.40),
]


def scatter_props(info, blocked, seed="strata-props"):
    """Deterministic scatter of trees, shrubs, rocks, reeds and village props, with sub-tile offsets so nothing sits
    on the grid. Returns [{'sprite', 'x', 'y', 's', 'kind'}] in world tile coordinates."""
    rng = seeded_rng(seed)
    mat = info["materials"]
    river, road = set(info["river"]), set(info["road"]) | set(info["bridge"])
    vx0, vy0, vx1, vy1 = VILLAGE
    water = {"deep", "shallow"}
    out = []

    def near(x, y, pred, r=1):
        return any(pred(x + dx, y + dy) for dx in range(-r, r + 1) for dy in range(-r, r + 1) if (dx or dy))

    def is_water(x, y):
        return 0 <= x < W and 0 <= y < H and (mat[y][x] in water or (x, y) in river)

    def add(kind, x, y, scale=1.0, jitter=True):
        ox, oy = (0.18 + rng.random() * 0.64, 0.18 + rng.random() * 0.64) if jitter else (0.5, 0.5)
        out.append({"sprite": PROP_IDS[kind], "x": round(x + ox, 3), "y": round(y + oy, 3),
                    "s": round(scale * (0.9 + rng.random() * 0.25), 3), "kind": kind})

    for (kind, x, y, ox, oy) in PROP_ANCHORS:
        out.append({"sprite": PROP_IDS[kind], "x": x + ox, "y": y + oy, "s": 0.8 if kind != "haystack" else 1.05, "kind": kind})
    for y in range(H):
        for x in range(W):
            if (x, y) in blocked or (x, y) in road or (x, y) in river:
                continue
            m = mat[y][x]
            r = rng.random()
            in_village = vx0 <= x <= vx1 and vy0 <= y <= vy1
            ring = (not in_village) and (vx0 - 4 <= x <= vx1 + 4 and vy0 - 4 <= y <= vy1 + 3)
            edge_band = in_village and (x <= vx0 + 1 or x >= vx1 - 1 or y <= vy0 + 1 or y >= vy1 - 1)
            shore = near(x, y, is_water)
            if m == "forest":
                if r < 0.72:
                    add("tree-b" if rng.random() < 0.3 else "tree-a", x, y, 1.15)
                if rng.random() < 0.18:
                    add("shrub-a", x, y, 0.8)
            elif (m in ("grass", "fertile") and shore or (m == "sand" and near(x, y, lambda a, b: (a, b) in river))) and r < 0.34:
                add("reeds", x, y, 0.9)
            elif m == "sand":
                if r < 0.14 and near(x, y, lambda a, b: 0 <= a < W and 0 <= b < H and mat[b][a] in water, 2):
                    add("palm", x, y, 1.2)
                elif r < 0.18:
                    add("rock-a", x, y, 0.7)
            elif m == "grass":
                if edge_band:
                    if r < 0.30:
                        add(rng.choice(("tree-a", "tree-b", "shrub-a", "shrub-b")), x, y, 1.0)
                elif in_village:
                    if r < 0.025:
                        add(rng.choice(("shrub-a", "shrub-b")), x, y, 0.8)
                elif ring:
                    if r < 0.14:
                        add(rng.choice(("tree-a", "tree-b", "tree-a")), x, y, 1.1)
                    elif r < 0.27:
                        add(rng.choice(("shrub-a", "shrub-b")), x, y, 0.85)
                    elif r < 0.31:
                        add("rock-a", x, y, 0.75)
                elif r < 0.07:
                    add(rng.choice(("tree-a", "shrub-a", "shrub-b", "tree-b")), x, y, 1.0)
            elif m == "rock":
                if r < 0.22:
                    add("rock-a" if rng.random() < 0.6 else "rock-b", x, y, 0.95)
            elif m == "ash":
                if r < 0.30:
                    add("rock-b", x, y, 0.95)
    return out


def build_emitters(info, flipbooks):
    """Where the flipbook effects go that are not tied to a building: splashes and ash. (Smoke comes from the buildings
    flagged `chimney`, flames from the lanterns.) `flipbooks` maps effect kind -> asset id (manifest.flipbooks)."""
    river = sorted(info["river"])
    splashes = [[31.5, 21.1], [30.7, 21.8], [32.2, 20.6]]                    # the bridge piers
    splashes += [[x + 0.5, y + 0.9] for (x, y) in river[-3:]]                # where the river meets the sea
    mat = info["materials"]
    shore = [(x, y) for y in range(H) for x in range(W) if mat[y][x] == "sand" and y + 1 < H and mat[y + 1][x] in ("shallow", "deep")]
    step = max(1, len(shore) // 5)
    splashes += [[x + 0.5, y + 1.0] for (x, y) in shore[::step][:5]]         # surf along the south beach
    vx, vy = VOLCANO
    ash = [[vx + 0.3, vy + 0.5], [vx + 1.1, vy - 0.2], [vx - 0.4, vy + 0.1], [vx + 0.6, vy - 0.9], [vx - 0.9, vy + 0.9]]
    return {"splash": splashes, "ash": ash, "flipbooks": flipbooks or {}}


CHIMNEY_VARIANTS = {"house-b", "house-d", "workshop-a"}                      # buildings that smoke (intact / damaged only)


def build_layout(images, cast, profs, flipbooks=None):
    """JSON-able description of the island for the Three.js HD-2D viewer (same data the 2D scenes use)."""
    ground, info = build_island(images)
    chars = {c["id"]: c for c in cast}
    tiles, tindex, cells = [], {}, []
    for y in range(H):
        for x in range(W):
            tid, ops, kind = info["cells"][(x, y)]
            if tid not in tindex:
                tindex[tid] = len(tiles)
                tiles.append(tid)
            cells.append([tindex[tid]] + uv_corners(ops) + [kind])
    states = ("intact", "construction", "damaged")
    buildings = [{"x": x, "y": y, "variant": v, "state": st, "chimney": v in CHIMNEY_VARIANTS and st != "construction",
                  "sprites": {s_: f"{VARIANT_ID[v]}_{s_}" for s_ in states}}
                 for (x, y, v, st) in village_layout()]
    villagers = []
    for (x, y, cid, act) in village_folk():
        c = chars[cid]
        villagers.append({"x": x, "y": y, "id": cid, "action": act,
                          "sprite": f"character_{c['culture']}_{c['era']}_{cid}-adult_{act}",
                          "tall": {st: f"character_{c['culture']}_{c['era']}_{cid}-tall_{st}" for st in ("idle", "walking-a", "walking-b")}})
    pros = []
    for (x, y, p) in village_professions():
        cid = profs[p]["showcase"]
        c = chars[cid]
        pros.append({"x": x, "y": y, "profession": p, "sprite": f"profession_{c['culture']}_{c['era']}_{p}-{cid}_idle"})
    blocked = {(b["x"], b["y"]) for b in buildings} | {(v["x"], v["y"]) for v in villagers} | \
        {(p["x"], p["y"]) for p in pros} | set(LANTERNS)
    props = scatter_props(info, blocked)
    return {
        "version": 1, "size": [W, H], "tile_px": TS, "volcano": list(VOLCANO), "village": list(VILLAGE), "props": props, "emitters": build_emitters(info, flipbooks),
        "materials": info["materials"], "tiles": tiles,
        "cell_format": "row-major [tile_index, uvTL, uvTR, uvBR, uvBL, kind]; uv* = source corner (TL=0,TR=1,BR=2,BL=3) on that output corner",
        "cells": cells, "river": [list(p) for p in info["river"]], "road": sorted([list(p) for p in info["road"]]),
        "bridge": sorted([list(p) for p in info["bridge"]]), "buildings": buildings, "villagers": villagers,
        "professions": pros, "lanterns": [list(p) for p in LANTERNS],
        **place_elements(info, villagers, pros),
    }


def place_elements(info, villagers, pros):
    """The moving 3D-only elements (vegetation is `scatter_props`): boats on deep-water lanes, gull loops, and the
    sprite ids the viewer animates (gull/smoke name animation sequences in manifest["animations"])."""
    boats = [{"a": list(a), "b": list(b), "speed": round(0.55 + 0.12 * i, 2), "phase": round(0.31 * i, 2)}
             for i, (a, b) in enumerate(BOAT_LANES)]
    gulls = [{"cx": cx, "cy": cy, "r": r, "alt": alt, "speed": round(0.55 + 0.1 * i, 2), "dir": 1 if i % 2 == 0 else -1}
             for i, (cx, cy, r, alt) in enumerate(GULL_LOOPS)]
    return {"boats": boats, "gulls": gulls,
            "element_sprites": {"boat": "prop_coastal_village_boat-a_base",
                                "gull": "fauna_coastal_origins_gull-a",
                                "smoke": "effect_volcanic_origins_smoke-a"}}
