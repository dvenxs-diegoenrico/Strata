"""Procedural 24x24 world tiles, transitions, roads, bridge and settlement buildings.

Oblique 2D view, light from the top-left. Terrain tiles are fully opaque; buildings/props
have transparent backgrounds with a selective ink silhouette outline.
Transition tiles carry the edge on the NORTH side (B above, A below); the engine rotates them.
"""
from __future__ import annotations

from canvas import Canvas, seeded_rng
from shading import dark_partner

T = 24


# ----------------------------------------------------------------- textures
def _dabs(c, rng, color, n, shapes=((2, 1), (1, 2), (2, 2)), occ=None, pad=1):
    """Place n clustered dabs (never single noisy pixels), keeping 1px spacing."""
    occ = occ if occ is not None else set()
    tries = 0
    placed = 0
    while placed < n and tries < n * 30:
        tries += 1
        w, h = rng.choice(shapes)
        x, y = rng.randrange(0, T - w + 1), rng.randrange(0, T - h + 1)
        cells = {(x + i, y + j) for i in range(-pad, w + pad) for j in range(-pad, h + pad)}
        if cells & occ:
            continue
        c.rect(x, y, x + w - 1, y + h - 1, color)
        occ |= {(x + i, y + j) for i in range(w) for j in range(h)} | cells
        placed += 1
    return occ


def texture(material, rng):
    c = Canvas(T, T)
    if material == "grass":
        c.fill("grass_mid")
        occ = _dabs(c, rng, "grass_dark", 6)
        occ = _dabs(c, rng, "grass_light", 7, occ=occ)
        _dabs(c, rng, "grass_hi", 2, shapes=((2, 1),), occ=occ)
    elif material == "sand":
        c.fill("sand_mid")
        occ = _dabs(c, rng, "sand_light", 8)
        _dabs(c, rng, "sand_dark", 5, shapes=((2, 1), (3, 1)), occ=occ)
    elif material == "deep":
        c.fill("water_deep")
        _dabs(c, rng, "water_mid", 8, shapes=((3, 1), (4, 1)))
    elif material == "shallow":
        c.fill("water_shallow")
        occ = _dabs(c, rng, "water_mid", 5, shapes=((3, 1), (4, 1)))
        _dabs(c, rng, "water_foam", 3, shapes=((2, 1), (3, 1)), occ=occ)
    elif material == "river":
        c.fill("water_mid")
        occ = _dabs(c, rng, "water_shallow", 5, shapes=((1, 3), (1, 2), (2, 1)))
        _dabs(c, rng, "water_foam", 2, shapes=((1, 2),), occ=occ)
    elif material == "forest":
        c.fill("leaf_dark")
        centres = [(3, 3), (12, 2), (20, 4), (6, 11), (16, 10), (3, 19), (11, 18), (20, 18), (23, 12), (0, 12)]
        for (cx, cy) in sorted(centres, key=lambda p: p[1]):
            cx += rng.choice((-1, 0, 1))
            cy += rng.choice((-1, 0, 1))
            r = 4.6
            c.disc(cx, cy, r, "leaf_mid")
            c.disc(cx - 1.4, cy - 1.4, 2.6, "leaf_light")
            for y in range(T):
                for x in range(T):
                    if (x - cx) ** 2 + (y - cy) ** 2 <= r * r and (x - cx) + (y - cy) >= r * 1.05:
                        c.px(x, y, "leaf_dark")
    elif material == "rock":
        c.fill("rock_mid")
        occ = set()
        for _ in range(14):                                  # slabs: lit top-left, shadowed bottom-right
            w, h = rng.choice(((5, 3), (6, 3), (4, 3), (5, 4), (3, 2)))
            x, y = rng.randrange(0, T - w), rng.randrange(0, T - h)
            cells = {(x + i, y + j) for i in range(-1, w + 1) for j in range(-1, h + 1)}
            if cells & occ:
                continue
            occ |= cells
            c.rect(x, y, x + w - 1, y + h - 1, "rock_light")
            c.hline(x, x + w - 1, y + h - 1, "rock_mid")
            c.vline(x + w - 1, y, y + h - 1, "rock_mid")
            c.hline(x + 1, x + w, y + h, "rock_dark")           # cast shadow below-right
            c.vline(x + w, y + 1, y + h, "rock_dark")
        _dabs(c, rng, "rock_dark", 3, shapes=((2, 1),), occ=occ)
    elif material == "fertile":
        c.fill("soil_mid")
        for y in range(T):
            if y % 4 == 3:
                c.hline(0, T - 1, y, "soil_dark")
            elif y % 4 == 0:
                c.hline(0, T - 1, y, "soil_light")
        for y in range(T):
            if y % 4 == 1:
                for x in range(rng.randrange(0, 3), T, 5):
                    c.hline(x, min(T - 1, x + 1), y, "soil_light")
    elif material == "ash":
        c.fill("ash_mid")
        occ = _dabs(c, rng, "ash_dark", 8)
        _dabs(c, rng, "rock_dark", 3, occ=occ)
    elif material == "lava":
        c.fill("lava_dark")
        occ = _dabs(c, rng, "terracotta", 7, shapes=((2, 1), (3, 1), (2, 2)))
        _dabs(c, rng, "lava_hot", 3, shapes=((2, 1),), occ=occ)
    else:
        raise ValueError(f"unknown material {material}")
    return c


def boundary(rng, base=11, amp=3):
    """Organic edge profile: y(x) with y(0)==y(T-1) so tiles repeat seamlessly."""
    ys, y = [], base
    for x in range(T):
        ys.append(y)
        if x % 3 == 2 or rng.random() < 0.15:
            y += rng.choice((-1, 0, 1))
        y = max(base - amp, min(base + amp, y))
    # pull the last 4 columns back to base so left/right edges match
    for k in range(4):
        i = T - 1 - k
        ys[i] = round(ys[i] + (base - ys[i]) * (1 - k / 4)) if k else base
    ys[0] = base
    return ys


def transition(a, b, rim, rng):
    """Material A fills the tile; material B takes over above a wavy edge."""
    ca, cb = texture(a, rng), texture(b, rng)
    ys = boundary(rng)
    out = Canvas(T, T)
    for y in range(T):
        for x in range(T):
            out.g[y][x] = cb.g[y][x] if y < ys[x] else ca.g[y][x]
    if rim:
        for x in range(T):
            out.px(x, ys[x], rim)
    return out


# ----------------------------------------------------------------- terrain kinds
def _band_tile(kind, rng):
    """Grass tile with a river band (ns / ew / bend) with sand banks."""
    c = texture("grass", rng)
    water = set()
    wig = [0, 0, 0, 1, 1, 0, 0, -1, -1, 0, 0, 0, 1, 1, 0, 0, -1, -1, 0, 0, 0, 0, 0, 0]
    for y in range(T):
        for x in range(T):
            if kind == "ns":
                if 8 + wig[y] <= x <= 15 + wig[y]:
                    water.add((x, y))
            elif kind == "ew":
                if 8 + wig[x] <= y <= 15 + wig[x]:
                    water.add((x, y))
            else:  # bend connecting north and east (pivot = top-right corner)
                d = ((x - 24) ** 2 + (y + 0) ** 2) ** 0.5
                if 8 <= d <= 16:
                    water.add((x, y))
    riv = texture("river", rng)
    for (x, y) in water:
        c.px(x, y, riv.g[y][x])
    for y in range(T):
        for x in range(T):
            if (x, y) in water:
                continue
            if any((x + dx, y + dy) in water for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                c.px(x, y, "sand_dark")
    for (x, y) in water:  # lit bank edge
        if any((x + dx, y + dy) not in water and c.inside(x + dx, y + dy) for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))):
            c.px(x, y, "water_shallow")
    return c, water


def _road_tile(kind, rng):
    c = texture("grass", rng)
    road = set()
    for y in range(T):
        for x in range(T):
            h = 8 <= y <= 15
            v = 8 <= x <= 15
            if kind == "ew" and h:
                road.add((x, y))
            elif kind == "ns" and v:
                road.add((x, y))
            elif kind == "cross" and (h or v):
                road.add((x, y))
            elif kind == "bend-se" and ((v and y >= 8) or (h and x >= 8)):
                road.add((x, y))
    if kind == "bend-se":
        road.discard((8, 8))
    for (x, y) in road:
        c.px(x, y, "road_mid")
    occ = set()
    for _ in range(5):
        x, y = rng.choice(sorted(road))
        if (x + 1, y) in road and all((x + i, y + j) not in occ for i in range(-1, 3) for j in range(-1, 2)):
            c.hline(x, x + 1, y, "road_light")
            occ |= {(x + i, y + j) for i in range(-1, 3) for j in range(-1, 2)}
    for (x, y) in road:
        if any((x + dx, y + dy) not in road and c.inside(x + dx, y + dy) for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))):
            c.px(x, y, "road_dark")
    return c


def _ridge(c, rng, peaks, lit, shade, ledge_lit, ledge_shade, crest, snow, floor=21):
    """Draw one mountain range. peaks: (cx, y_top, slope_left, slope_right); right faces are steeper and shadowed."""
    tops, owner = [], []
    for x in range(T):
        best, who = 99.0, 0
        for i, (cx, yt, sl, sr) in enumerate(peaks):
            d = x - cx
            y = yt + (-d * sl if d < 0 else d * sr)
            if y < best:
                best, who = y, i
        tops.append(int(round(best)))
        owner.append(who)
    for x in range(T):
        cx = peaks[owner[x]][0]
        face_lit = x <= cx
        for y in range(max(0, tops[x]), floor + 1):
            depth = y - tops[x]
            if face_lit:
                col = lit
                if depth % 4 == 3 and (x + depth) % 5 < 3:
                    col = ledge_lit                          # strata ledge on the lit face
            else:
                col = shade
                if depth % 4 == 2 and (x * 3 + depth) % 5 < 3:
                    col = ledge_shade
            if snow and depth < 3 + (1 if face_lit else 0):
                col = "bone" if face_lit else "rock_light"   # snow cap: bright on the lit side
            c.px(x, y, col)
        if tops[x] >= 0:
            c.px(x, tops[x], crest if face_lit else shade)   # crest highlight vs dark spine


def mountain(snow, rng):
    c = texture("rock", rng)
    j = lambda: rng.choice((-1, 0, 1))
    # distant range (cool, low contrast) behind the main range
    _ridge(c, rng, [(4 + j(), 10, 0.9, 0.7), (17 + j(), 8, 0.8, 1.1)], "rock_mid", "rock_dark", "rock_light", "rock_dark", "rock_light", False)
    # main range: asymmetric - gentle lit left slope, steep shadowed right slope
    top = 2 if snow else 4
    _ridge(c, rng, [(9 + j(), top, 0.85, 1.5), (19 + j(), top + 8, 0.7, 1.2)], "rock_light", "rock_dark", "rock_mid", "ash_mid", "bone" if snow else "rock_light", snow)
    c.rect(0, 22, T - 1, T - 1, "rock_dark")                 # shadowed skirt
    occ = _dabs(c, rng, "rock_mid", 3, shapes=((2, 1),), occ=set())
    return c


def render_terrain(kind, params, rng):
    p = params or {}
    if kind in ("grass", "sand", "deep", "shallow", "ash", "lava", "rock"):
        return texture(kind, rng)
    if kind == "coast_shore":
        return transition("sand", "shallow", "water_foam", rng)
    if kind == "lava_edge":
        return transition("ash", "lava", "lava_dark", rng)
    if kind == "forest_dense":
        return texture("forest", rng)
    if kind == "forest_sparse":
        c = texture("grass", rng)
        for (cx, cy) in ((6, 8), (17, 7), (11, 17)):
            cx += rng.choice((-1, 0, 1))
            c.ellipse(cx + 1, cy + 5, 4, 1.3, "grass_dark")
            c.vline(cx, cy + 3, cy + 5, "wood_dark")
            c.disc(cx, cy, 4.2, "leaf_mid")
            c.disc(cx - 1.2, cy - 1.2, 2.3, "leaf_light")
            for y in range(T):
                for x in range(T):
                    if (x - cx) ** 2 + (y - cy) ** 2 <= 4.2 ** 2 and (x - cx) + (y - cy) >= 4.2:
                        c.px(x, y, "leaf_dark")
        return c
    if kind in ("mountain", "mountain_snow"):
        return mountain(kind == "mountain_snow", rng)
    if kind in ("fertile_rows", "fertile_sprout"):
        c = texture("fertile", rng)
        if kind == "fertile_sprout":
            for y in range(1, T, 4):
                off = rng.choice((0, 2))
                for x in range(1 + off, T - 1, 5):
                    c.vline(x, y, y + 1, "grass_hi")
                    c.px(x + 1, y, "grass_mid")
        return c
    if kind.startswith("river"):
        o = p.get("orient", "ns")
        return _band_tile(o, rng)[0]
    raise ValueError(f"unknown terrain kind {kind}")


def render_road(kind, rng):
    return _road_tile(kind, rng)


def render_bridge(rng):
    c, water = _band_tile("ns", rng)
    for x in range(T):
        c.px(x, 7, "wood_dark")
        c.px(x, 8, "wood_light")
        for y in range(9, 15):
            c.px(x, y, "wood_mid" if x % 4 else "wood_dark")
        c.px(x, 15, "wood_dark")
    for x in (7, 8, 15, 16):
        c.vline(x, 16, 18, "wood_dark")
    c.hline(7, 8, 18, "wood_mid")
    c.hline(15, 16, 18, "wood_mid")
    for x in (1, 22):
        c.vline(x, 5, 8, "wood_dark")
        c.px(x, 4, "wood_light")
    return c


# ----------------------------------------------------------------- buildings
def _tri_roof(c, y_top, y_bot, half_full, main, light, dark, cx=12):
    """Gable roof as widening rows; left slope lit, bottom eave dark."""
    n = y_bot - y_top + 1
    for i, y in enumerate(range(y_top, y_bot + 1)):
        hw = max(1, round((i + 1) / n * half_full))
        c.hline(cx - hw, cx + hw - 1, y, main)
        c.hline(cx - hw, cx - hw + 1, y, light)
        c.px(cx + hw - 1, y, dark)
    c.hline(cx - half_full, cx + half_full - 1, y_bot, dark)


def _wall(c, x0, y0, x1, y1, style):
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            if style == "plank":
                col = ["wood_light", "wood_mid", "wood_mid", "wood_dark"][(x - x0) % 4]
            elif style == "stone":
                r = (y - y0) // 3
                col = "rock_mid"
                if (y - y0) % 3 == 2:
                    col = "rock_dark"
                elif (x - x0) % 6 == (0 if r % 2 else 3):
                    col = "rock_dark"
                elif (y - y0) % 3 == 0 and (x - x0) % 6 in ((1, 2) if r % 2 else (4, 5)):
                    col = "rock_light"          # 2px lit chunk on each block's top edge
            elif style == "plaster":
                col = "aged_paper"
                if x >= x1 - 1 or y >= y1 - 1:
                    col = "plaster_shadow"
            elif style == "basalt":
                col = "ash_mid"
                if (y - y0) % 4 == 3:
                    col = "ash_dark"
                elif (x - x0) % 5 == (0 if ((y - y0) // 4) % 2 else 2) and (y - y0) % 4 < 2:
                    col = "ash_dark"
            elif style == "barn":
                col = ["cloth_madder", "cloth_madder", "cloth_madder_dark"][(x - x0) % 3]
            else:
                col = "wood_mid"
            c.px(x, y, col)


def _door(c, x, y0, y1, w=4):
    c.rect(x, y0, x + w - 1, y1, "wood_dark")
    c.rect(x + 1, y0 + 1, x + w - 2, y1, "wood_mid")
    c.vline(x + w - 2, (y0 + y1) // 2, (y0 + y1) // 2 + 1, "pale_gold")


def _window(c, x, y, glass_hi="window_glass", glass_lo="window_glass_lo"):
    """4x4 frame with a 2x2 glass cluster. Night ramp maps glass -> PALE GOLD over BRASS (warm lit window)."""
    c.rect(x, y, x + 3, y + 3, "wood_dark")
    c.hline(x + 1, x + 2, y + 1, glass_hi)
    c.hline(x + 1, x + 2, y + 2, glass_lo)


def build_intact(style):
    c = Canvas(T, T)
    info = {"x0": 3, "x1": 20, "wall_top": 12, "floor": 21, "roof": (4, 11)}
    if style == "house_plank":
        _wall(c, 3, 12, 20, 21, "plank")
        _tri_roof(c, 3, 11, 10, "thatch_mid", "brass", "thatch_dark")
        _door(c, 10, 15, 21)
        _window(c, 5, 15)
        _window(c, 16, 15)
    elif style == "house_stone":
        _wall(c, 3, 12, 20, 21, "stone")
        _tri_roof(c, 4, 11, 10, "rock_dark", "rock_mid", "ash_dark")
        c.rect(15, 2, 17, 8, "rock_mid")
        c.hline(15, 17, 2, "rock_dark")
        c.px(16, 1, "dust")
        _door(c, 10, 15, 21)
        _window(c, 5, 15)
        _window(c, 16, 15)
    elif style == "house_plaster":
        _wall(c, 3, 12, 20, 21, "plaster")
        _tri_roof(c, 3, 11, 10, "terracotta", "roof_light", "roof_dark")
        _door(c, 10, 15, 21)
        _window(c, 5, 15)
        _window(c, 16, 15)
        c.vline(4, 15, 17, "cloth_indigo")
        c.vline(9, 15, 18, "cloth_indigo")
    elif style == "house_basalt":
        _wall(c, 3, 12, 20, 21, "basalt")
        _tri_roof(c, 4, 11, 10, "ash_dark", "ash_mid", "soft_black")
        _door(c, 10, 15, 21)
        _window(c, 5, 15)
        _window(c, 16, 15)
        c.rect(3, 2, 5, 8, "ash_mid")
        c.px(4, 1, "dust")
        c.px(5, 0, "dust")
    elif style == "market":
        for x in (2, 21):
            c.vline(x, 8, 21, "wood_dark")
        for x in range(2, 22):
            for y in range(5, 10):
                stripe = "cloth_madder" if ((x - 2) // 2) % 2 == 0 else "cloth_undyed"
                c.px(x, y, stripe)
        c.hline(2, 21, 9, "cloth_madder_dark")
        for x in range(3, 21, 4):
            c.hline(x, x + 1, 10, "cloth_madder_dark")
        c.rect(3, 15, 20, 18, "wood_mid")
        c.hline(3, 20, 15, "wood_light")
        c.hline(3, 20, 18, "wood_dark")
        c.rect(4, 19, 6, 21, "wood_dark")
        c.rect(17, 19, 19, 21, "wood_dark")
        for (gx, gc) in ((4, "lava_hot"), (8, "grass_hi"), (12, "brass"), (16, "grass_light")):
            c.rect(gx, 13, gx + 2, 14, gc)
        c.rect(9, 19, 15, 21, "wood_light")
        c.hline(9, 15, 19, "wood_dark")
        info["wall_top"] = 9
    elif style == "workshop":
        _wall(c, 3, 12, 20, 21, "plank")
        c.rect(3, 12, 10, 21, "rock_mid")
        c.rect(3, 12, 10, 12, "rock_dark")
        c.rect(5, 2, 8, 11, "rock_mid")
        c.vline(8, 2, 11, "rock_dark")
        c.hline(5, 8, 2, "rock_dark")
        c.px(6, 1, "dust")
        c.px(7, 0, "dust")
        c.rect(5, 16, 8, 19, "lava_dark")
        c.rect(6, 17, 7, 18, "lava_hot")
        for y in range(7, 12):
            c.hline(2, 21, y, "roof_dark" if y > 7 else "roof_light")
        c.hline(2, 21, 11, "ash_dark")
        c.rect(13, 14, 19, 21, "wood_dark")
        c.rect(14, 14, 18, 15, "ash_dark")
        c.rect(14, 19, 17, 20, "rock_dark")
        c.hline(14, 17, 19, "rock_light")
        c.rect(15, 21, 16, 21, "wood_mid")
        info["roof"] = (7, 11)
    elif style == "farm":
        _wall(c, 3, 8, 20, 17, "barn")
        _tri_roof(c, 1, 7, 10, "roof_dark", "terracotta", "ash_dark")
        c.rect(9, 10, 14, 17, "wood_dark")
        c.rect(10, 11, 13, 17, "wood_mid")
        c.vline(11, 11, 17, "wood_dark")
        c.vline(12, 11, 17, "wood_dark")
        c.hline(10, 13, 14, "wood_dark")
        c.rect(2, 18, 21, 21, "soil_mid")
        c.hline(2, 21, 19, "soil_dark")
        c.hline(2, 21, 21, "soil_dark")
        for x in range(3, 21, 4):
            c.vline(x, 17, 18, "grass_hi")
            c.vline(x + 1, 20, 20, "grass_mid")
        info.update(wall_top=8, roof=(1, 7))
    elif style == "civic":
        c.rect(2, 20, 21, 21, "rock_light")
        c.hline(2, 21, 21, "rock_mid")
        c.rect(3, 11, 20, 19, "ash_dark")
        for x in (3, 8, 14, 19):
            c.rect(x, 11, x + 1, 19, "parchment")
            c.vline(x + 1, 11, 19, "plaster_shadow")
        c.hline(2, 21, 10, "brass")
        _tri_roof(c, 3, 9, 10, "aged_paper", "parchment", "plaster_shadow")
        c.rect(11, 5, 12, 7, "brass")
        c.rect(11, 1, 12, 2, "pale_gold")
        c.rect(10, 16, 13, 19, "wood_dark")
        c.rect(11, 15, 12, 15, "wood_dark")
        c.vline(12, 17, 18, "pale_gold")
        info.update(wall_top=11, roof=(3, 9))
    else:
        raise ValueError(style)
    return c, info


def apply_construction(style):
    """Foundation + timber frame + partial walls + material stack; no finished roof."""
    c = Canvas(T, T)
    c.rect(2, 20, 21, 21, "rock_mid")
    c.hline(2, 21, 20, "rock_light")
    c.hline(2, 21, 21, "rock_dark")
    wall = {"house_plank": "plank", "house_stone": "stone", "house_plaster": "plaster",
            "house_basalt": "basalt", "workshop": "plank", "farm": "barn"}.get(style, "stone")
    _wall(c, 3, 16, 9, 19, wall)
    for x in (3, 9, 15, 20):
        c.vline(x, 8, 19, "wood_light")
        if x != 3:
            c.vline(x + 1 if x < 20 else x - 1, 8, 19, "wood_dark")
    c.hline(3, 20, 8, "wood_light")
    c.hline(3, 20, 9, "wood_dark")
    c.hline(3, 20, 13, "wood_light")
    c.hline(3, 20, 14, "wood_dark")
    # first rafters / ridge started
    c.vline(11, 3, 8, "wood_light")
    c.vline(12, 3, 8, "wood_dark")
    c.hline(8, 15, 3, "wood_light")
    c.hline(5, 10, 5, "wood_light")
    # plank stack + ladder
    for i, y in enumerate((17, 18, 19)):
        c.hline(16, 21, y, "wood_light" if i % 2 == 0 else "wood_mid")
    c.hline(16, 21, 20, "wood_dark")
    c.vline(1, 9, 20, "wood_mid")
    c.vline(2, 9, 20, "wood_mid")
    for y in range(10, 20, 3):
        c.hline(1, 2, y, "wood_dark")
    return c


def apply_damage(c, info, rng):
    """Roof breach, scorched wall, crack, rubble: state read by shape, not colour alone."""
    r0, r1 = info["roof"]
    ry = r0 + max(2, (r1 - r0) // 2)
    c.rect(11, ry, 14, ry + 2, "ash_dark")
    c.vline(12, ry, ry + 2, "wood_dark")
    c.vline(14, ry, ry + 2, "wood_dark")
    for y in range(r0 - 1, r0 + 3):                     # ragged sky notch at ridge
        c.hline(13, 15, y, None) if y == ry - 1 else None
    c.rect(14, ry - 2, 15, ry - 1, None)
    wt = info["wall_top"]
    for i in range(0, 5):                               # stepped crack, 2px tall segments
        c.px(8 + i // 2, wt + 2 + i, "ink")
        c.px(8 + (i + 1) // 2, wt + 2 + i, "ink")
    c.rect(17, wt + 1, 19, wt + 2, "ash_mid")           # soot
    c.rect(2, 20, 3, 21, None)                          # missing corner
    c.rect(18, 19, 21, 21, "rock_mid")
    c.hline(18, 21, 19, "rock_light")
    c.hline(19, 21, 21, "rock_dark")
    c.hline(16, 19, 18, "wood_dark")
    return c


def render_building(style, state, rng):
    if state == "intact":
        c, _ = build_intact(style)
    elif state == "construction":
        c = apply_construction(style)
    elif state == "damaged":
        c, info = build_intact(style)
        apply_damage(c, info, rng)
    else:
        raise ValueError(state)
    c.outline_sel(dark_partner)
    c.despeckle()
    return c


# ----------------------------------------------------------------- weather overlays
def render_effect(kind, rng):
    """Sparse transparent overlay tiles. Clusters only (no single-pixel noise)."""
    c = Canvas(T, T)
    if kind == "rain":                       # light rain: slanted 3px streaks, falling down-left
        spots = [(3, 1), (11, 4), (19, 2), (7, 9), (16, 11), (1, 14), (22, 15), (10, 18), (5, 21), (18, 20)]
        for (x, y) in spots:
            x += rng.choice((0, 1))
            c.px(x + 1, y, "water_foam")
            c.px(x + 1, y + 1, "water_foam")
            c.px(x, y + 2, "water_shallow")
            c.px(x, y + 3, "water_shallow")
    elif kind == "ashfall":                  # drifting ash: 2x2 flakes + grey streak trails
        spots = [(2, 2), (14, 1), (20, 7), (8, 8), (3, 14), (16, 15), (11, 20), (21, 21)]
        for (x, y) in spots:
            x += rng.choice((0, 1))
            c.rect(x, y, x + 1, y + 1, "dust")
            c.px(x, y + 2, "rock_mid")
            c.px(x - 1, y + 3, "rock_mid")
    elif kind == "fog":                      # low fog: two thin drifting banks per tile (sparse: no alpha available)
        for (x, y, w) in ((2, 7, 10), (11, 18, 11)):
            x += rng.choice((-1, 0, 1))
            c.hline(x + 1, x + w - 2, y, "aged_paper")
            c.hline(x + 3, x + w - 4, y + 1, "plaster_shadow")
    else:
        raise ValueError(kind)
    return c


# ----------------------------------------------------------------- animated tile frames
# Frame k of an animated tile is derived from the validated base tile, so frame 0 == the base art exactly and every
# frame tiles seamlessly (rolls wrap around the 24px period). Waves sway back and forth; rivers flow one way; lava
# churns and its hot crust pulses.
SWAY = {1: (2, 0), 2: (4, 1), 3: (2, 1)}             # deep / shallow sea: (dx, dy) roll per frame (ping-pong-ish)
FLOW = {"ns": (0, 1), "ew": (1, 0), "bend": (1, 1)}  # river flow direction (down-stream)


def _roll(c, dx, dy, mask=None):
    """Wrap-around roll. With `mask` only pixels inside the mask move, sampling from inside the mask."""
    out = Canvas(c.w, c.h)
    out.g = [row[:] for row in c.g]
    for y in range(c.h):
        for x in range(c.w):
            if mask is not None and (x, y) not in mask:
                continue
            sx, sy = (x - dx) % c.w, (y - dy) % c.h
            if mask is not None and (sx, sy) not in mask:
                # walk upstream until we land back inside the band (keeps the band's own texture)
                for k in range(1, c.w):
                    sx, sy = (x - dx * (k + 1)) % c.w, (y - dy * (k + 1)) % c.h
                    if (sx, sy) in mask:
                        break
            out.g[y][x] = c.g[sy][sx]
    return out


def _arc_flow(base, inner, k, pivot=(24.0, 0.0)):
    """Rotate the channel texture along the quarter-circle bend: 4 frames x 22.5 deg = 90 deg, a seamless loop."""
    import math
    out = Canvas(base.w, base.h)
    out.g = [row[:] for row in base.g]
    quarter = math.pi / 2
    for (x, y) in inner:
        dx, dy = x + 0.5 - pivot[0], y + 0.5 - pivot[1]
        r, th = math.hypot(dx, dy), math.atan2(dy, dx)          # th in (pi/2, pi) inside the tile
        src = math.pi / 2 + ((th - math.pi / 2 - k * quarter / 4) % quarter)
        sx, sy = int(pivot[0] + r * math.cos(src)), int(pivot[1] + r * math.sin(src))
        if (sx, sy) in inner:
            out.g[y][x] = base.g[sy][sx]
    return out


def animate_tile(kind, params, base, k, rng):
    """Frame k (1..3) of an animated tile whose frame 0 is `base` (a Canvas)."""
    if kind in ("deep", "shallow"):
        dx, dy = SWAY[k]
        return _roll(base, dx, dy)
    if kind == "lava":
        c = _roll(base, k, (k + 1) // 2)
        if k == 2:                                   # crust pulse: hot and cooling crust trade places
            swap = {"lava_hot": "terracotta", "terracotta": "lava_hot"}
            c.g = [[swap.get(v, v) for v in row] for row in c.g]
        return c
    if kind == "river":
        o = (params or {}).get("orient", "ns")
        _, water = _band_tile(o, rng)                # same rng seed as the base -> identical band mask
        inner = {(x, y) for (x, y) in water
                 if all((x + dx, y + dy) in water or not base.inside(x + dx, y + dy) for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)))}
        if o == "bend":                              # flow follows the arc around the pivot (top-right corner)
            return _arc_flow(base, inner, k)
        fx, fy = FLOW[o]
        step = 6 * k                                 # 4 frames x 6px = one 24px period: a seamless loop
        return _roll(base, fx * step, fy * step, mask=inner)
    raise ValueError(f"no animation for {kind}")


# ----------------------------------------------------------------- new world elements (3D billboards / props)
def render_element(kind, rng):
    """Free-standing 24x24 moving elements: a fishing boat, gull flight frames, smoke puffs (vegetation = render_prop)."""
    c = Canvas(T, T)
    if kind == "boat":                                      # side view: hull, mast, furled-edge sail
        for y, (x0, x1) in zip(range(16, 21), ((2, 21), (3, 20), (4, 19), (5, 18), (7, 16))):
            c.hline(x0, x1, y, "wood_mid")
        c.hline(2, 21, 16, "wood_light")
        c.hline(4, 19, 18, "terracotta")                     # painted strake
        c.hline(7, 16, 20, "wood_dark")
        c.vline(11, 3, 15, "wood_dark")
        for y in range(4, 15):                                # triangular sail, lit on the left
            w = (y - 3) * 7 // 11
            c.hline(12, 12 + w, y, "cloth_undyed")
            if w >= 2:
                c.px(12 + w, y, "cloth_undyed_dark")
        c.hline(5, 10, 15, "cloth_undyed_dark")              # stowed net
        c.rect(6, 13, 7, 15, "wood_dark")
        c.outline_sel(dark_partner)
    elif kind in ("gull_up", "gull_down"):                    # wings up / wings down; body stays put
        c.rect(10, 11, 13, 12, "bone")
        c.hline(10, 13, 13, "dust")
        c.hline(14, 15, 11, "brass")                         # beak
        if kind == "gull_up":
            wing = [(9, 10), (8, 9), (7, 8), (6, 7), (14, 10), (15, 9), (16, 8), (17, 7)]
        else:
            wing = [(9, 12), (8, 13), (7, 13), (6, 14), (14, 12), (15, 13), (16, 13), (17, 14)]
        for (x, y) in wing:
            c.hline(x, x, y, "bone")
            c.px(x, y + 1 if kind == "gull_up" else y - 1, "dust")
        c.hline(6, 7, wing[3][1], "warm_charcoal")           # dark wing tips
        c.hline(16, 17, wing[7][1], "warm_charcoal")
        c.outline_sel(dark_partner)
    elif kind.startswith("smoke_"):                           # three puff stages: young, drifting, thinning
        r = {"smoke_a": 3.4, "smoke_b": 4.6, "smoke_c": 6.3}[kind]
        body, lit, shade = (("plaster_shadow", "aged_paper", "dust") if kind != "smoke_c"
                            else ("dust", "plaster_shadow", "rock_light"))
        cy = 16 - int(r)
        c.disc(12, cy, r, shade)                              # soft cool underside, no ink rim
        c.disc(11.4, cy - 0.6, r - 0.8, body)
        c.disc(12 - r * 0.35, cy - r * 0.35, r * 0.5, lit)
        if kind == "smoke_c":                                 # breaking up: two bites of transparency
            c.disc(12 + r * 0.7, cy + r * 0.7, r * 0.55, None)
            c.disc(12 - r * 0.8, cy + r * 0.8, r * 0.45, None)
    else:
        raise ValueError(f"unknown element {kind}")
    return c


# ----------------------------------------------------------------- scatter props (24x24 billboards for the 3D viewer)
def _lit_disc(c, cx, cy, r, mid, lo, hi):
    """Disc lit from the top-left: highlight cap, shadow crescent bottom-right."""
    c.disc(cx, cy, r, mid)
    c.disc(cx - r * 0.32, cy - r * 0.32, r * 0.55, hi)
    for y in range(T):
        for x in range(T):
            if (x - cx) ** 2 + (y - cy) ** 2 <= r * r and (x - cx) + (y - cy) >= r * 0.95:
                c.px(x, y, lo)


def render_prop(kind, rng):
    """Transparent-background scatter sprites (trees, shrubs, rocks, reeds, crates...). Feet at y=21."""
    c = Canvas(T, T)
    j = lambda: rng.choice((-1, 0, 1))
    if kind == "tree_round":
        c.rect(11, 14, 12, 21, "wood_mid")
        c.vline(12, 14, 21, "wood_dark")
        c.hline(9, 14, 21, "wood_dark")
        for (cx, cy, r) in ((12, 8 + j(), 6.4), (7 + j(), 11, 4.4), (17 + j(), 11, 4.4)):
            _lit_disc(c, cx, cy, r, "leaf_mid", "leaf_dark", "leaf_light")
        c.hline(8, 9, 5, "grass_hi")
    elif kind == "tree_pine":
        c.rect(11, 17, 12, 21, "wood_dark")
        for (top, bot, hw) in ((1, 8, 5), (6, 13, 7), (11, 18, 9)):
            for y in range(top, bot + 1):
                w = max(1, round((y - top + 1) / (bot - top + 1) * hw))
                c.hline(12 - w, 11 + w, y, "leaf_mid")
                c.hline(12 - w, 12 - w + 1, y, "leaf_light")
                c.px(11 + w, y, "leaf_dark")
            c.hline(12 - hw, 11 + hw, bot, "leaf_dark")
    elif kind == "palm":
        for y in range(21, 9, -1):
            x = 11 + int((21 - y) * 0.16)
            c.hline(x, x + 1, y, "wood_light" if y % 3 else "wood_mid")
        top = (13, 9)
        for sgn in (-1, 1):
            for dx in range(1, 8):
                y = top[1] + int(dx * 0.45) + (1 if dx > 5 else 0)
                x = top[0] + sgn * dx
                c.px(x, y, "leaf_mid")
                c.px(x, y - 1, "leaf_light")
                if dx > 2:
                    c.px(x, y + 1, "leaf_dark")
        c.vline(top[0], 3, 8, "leaf_mid")
        c.vline(top[0] - 1, 4, 8, "leaf_light")
        c.rect(top[0] - 1, 10, top[0], 11, "soil_mid")
    elif kind in ("shrub", "shrub_berry"):
        c.ellipse(12, 18, 8, 4.6, "leaf_mid")
        c.ellipse(9.5, 16.5, 4.2, 2.4, "leaf_light")
        c.ellipse(15, 16.5, 3.6, 2.2, "leaf_mid")
        c.hline(6, 18, 21, "leaf_dark")
        c.hline(9, 16, 20, "leaf_dark")
        if kind == "shrub_berry":
            for (bx, by) in ((8, 16), (14, 15), (17, 18), (11, 19)):
                c.rect(bx, by, bx + 1, by, "berry")
    elif kind == "boulder":
        c.ellipse(12, 17, 8, 5, "rock_mid")
        c.ellipse(9.5, 15, 4.6, 2.8, "rock_light")
        for y in range(T):
            for x in range(T):
                if ((x - 12) / 8) ** 2 + ((y - 17) / 5) ** 2 <= 1.0 and (x - 12) / 8 + (y - 17) / 5 >= 0.95:
                    c.px(x, y, "rock_dark")
        c.vline(14, 14, 17, "rock_dark")
        c.hline(14, 16, 17, "rock_dark")
        c.hline(5, 19, 21, "rock_dark")
    elif kind == "rocks_ash":
        for (cx, cy, rx, ry) in ((8, 18, 5, 3.4), (15, 17, 6, 4.2), (12, 20, 3.5, 2)):
            c.ellipse(cx, cy, rx, ry, "ash_mid")
            c.ellipse(cx - rx * 0.28, cy - ry * 0.35, rx * 0.5, ry * 0.45, "rock_mid")
            c.hline(int(cx - rx + 1), int(cx + rx - 1), int(cy + ry), "ash_dark")
    elif kind == "reeds":
        for x, h in ((5, 9), (8, 12), (11, 8), (14, 13), (17, 10), (20, 7)):
            c.vline(x, 21 - h, 21, "leaf_mid" if x % 2 else "grass_hi")
            c.vline(x + 1, 22 - h, 21, "leaf_dark")
            c.rect(x, 20 - h, x + 1, 21 - h, "wood_mid")      # seed head
        c.hline(3, 21, 21, "soil_dark")
    elif kind == "crate":
        c.rect(5, 12, 18, 21, "wood_mid")
        c.hline(5, 18, 12, "wood_light")
        c.hline(5, 18, 21, "wood_dark")
        c.vline(18, 12, 21, "wood_dark")
        c.vline(5, 12, 21, "wood_dark")
        c.hline(5, 18, 16, "wood_dark")
        c.vline(11, 12, 21, "wood_dark")
        c.rect(7, 9, 11, 11, "wood_light")
        c.hline(7, 11, 11, "wood_dark")
    elif kind == "barrel":
        c.ellipse(12, 16, 6.5, 6.5, "wood_mid")
        c.rect(6, 11, 17, 21, "wood_mid")
        c.rect(6, 11, 7, 21, "wood_light")
        c.rect(16, 11, 17, 21, "wood_dark")
        for y in (13, 19):
            c.hline(6, 17, y, "ash_mid")
        c.hline(7, 16, 10, "wood_light")
        c.hline(6, 17, 21, "wood_dark")
    elif kind == "haystack":
        c.ellipse(12, 16, 9, 6.5, "thatch_mid")
        c.rect(3, 16, 20, 21, "thatch_mid")
        c.ellipse(9.5, 13, 4.5, 3, "brass")
        for y in (15, 18):
            c.hline(4, 19, y, "thatch_dark")
        c.hline(3, 20, 21, "thatch_dark")
        c.vline(19, 16, 21, "thatch_dark")
    else:
        raise ValueError(kind)
    c.outline_sel(dark_partner)
    return c
