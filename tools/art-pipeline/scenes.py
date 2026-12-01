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


def build_island(images, seed="strata-island-a"):
    """Returns (ground Image, info dict). `images` maps asset id -> RGBA Image."""
    rng = seeded_rng(seed, "tiles")
    mat, river = generate_island(seed)
    rset = set(river)
    ground = Image.new("RGBA", (W * TS, H * TS), (0, 0, 0, 0))

    def at(x, y):
        return mat[y][x] if 0 <= x < W and 0 <= y < H else "deep"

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
                if (n_ or s_) and not (e_ or w_) or (n_ and s_):
                    t = images["water_riverine_origins_river-ns_base"]
                elif (e_ or w_) and not (n_ or s_):
                    t = images["water_riverine_origins_river-ew_base"]
                else:
                    t = images["water_riverine_origins_river-bend-ne_base"]
                    if s_ and e_:
                        t = t.transpose(Image.Transpose.FLIP_TOP_BOTTOM)
                    elif n_ and w_:
                        t = t.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
                    elif s_ and w_:
                        t = t.transpose(Image.Transpose.ROTATE_180)
                if (x, y) in bridge:
                    t = images["prop_riverine_village_bridge-ew_intact"]
                ground.paste(t, (x * TS, y * TS))
                continue
            if (x, y) in road:
                n_, s_, e_, w_ = ((x, y - 1) in road, (x, y + 1) in road, (x + 1, y) in road, (x - 1, y) in road)
                cnt = n_ + s_ + e_ + w_
                if cnt >= 3:
                    t = images["terrain_riverine_village_road-cross_intact"]
                elif n_ and s_ or (cnt == 1 and (n_ or s_)):
                    t = images["terrain_riverine_village_road-ns_intact"]
                elif e_ and w_ or cnt == 1:
                    t = images["terrain_riverine_village_road-ew_intact"]
                else:
                    t = images["terrain_riverine_village_road-bend-se_intact"]
                    if s_ and w_:
                        t = t.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
                    elif n_ and e_:
                        t = t.transpose(Image.Transpose.FLIP_TOP_BOTTOM)
                    elif n_ and w_:
                        t = t.transpose(Image.Transpose.ROTATE_180)
                ground.paste(t, (x * TS, y * TS))
                continue
            tile = None
            for d, (dx, dy) in DIRS.items():
                nm = "river" if (x + dx, y + dy) in rset else at(x + dx, y + dy)
                tid = TRANS.get((m, nm))
                if tid and nm != m:
                    tile = images[tid]
                    if ROT[d] is not None:
                        tile = tile.transpose(ROT[d])
                    break
            if tile is None:
                alt = {"rock": ("terrain_highland_origins_mountain-b_base" if math.hypot(x - VOLCANO[0], y - VOLCANO[1]) < 4.6 and (x * 5 + y * 3) % 3 == 0
                                else "terrain_highland_origins_mountain-a_base" if (x * 7 + y * 13) % 5 == 0
                                else "terrain_highland_origins_scree-a_base"),
                       "forest": "vegetation_woodland_origins_forest-b_base" if rng.random() < 0.25 else None,
                       "fertile": "terrain_farmland_village_fertile-b_base" if (x + y) % 3 == 0 else None}.get(m)
                tile = images[alt or BASE[m]]
                if m in ("deep", "shallow", "grass", "sand", "ash", "rock"):
                    tile = _flip(tile, rng)
            ground.paste(tile, (x * TS, y * TS))
    return ground, dict(materials=mat, river=river, road=road, bridge=bridge)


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
        (24, 23, "yara", "illness"), (18, 17, "iven", "carrying"), (27, 21, "brann", "socializing"),
    ]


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
