"""World kit: extra buildings, props and terrain tiles (palette-name Canvas, same rules as render_tiles).

Buildings reuse render_tiles' wall / roof / door / window helpers and its construction + damage passes, so a kit building
reads as part of the same town: lit top-left, selective outline, 2x2 glass clusters that glow at night.
All art is 24x24; props stand with their feet on row 21.
"""
from __future__ import annotations

from canvas import Canvas
from render_tiles import (T, _dabs, _door, _lit_disc, _tri_roof, _wall, _window, apply_construction, apply_damage,
                          texture)
from shading import dark_partner


# ------------------------------------------------------------------ buildings
def kit_intact(style):
    c = Canvas(T, T)
    info = {"x0": 3, "x1": 20, "wall_top": 12, "floor": 21, "roof": (4, 11)}
    if style == "inn":
        _wall(c, 2, 12, 21, 21, "plaster")
        c.hline(2, 21, 12, "wood_dark")
        for x in (2, 7, 14, 20):
            c.vline(x, 12, 21, "wood_dark")
        _tri_roof(c, 3, 11, 11, "roof_dark", "roof_light", "ash_dark")
        c.rect(16, 1, 18, 6, "rock_mid")
        c.hline(16, 18, 1, "rock_dark")
        _door(c, 10, 15, 21)
        _window(c, 4, 15)
        _window(c, 16, 15)
        c.hline(21, 23, 13, "wood_dark")                       # hanging sign on a bracket
        c.rect(22, 14, 23, 16, "brass")
        info.update(wall_top=12, roof=(3, 11))
    elif style == "mill":
        _wall(c, 7, 11, 16, 21, "stone")
        _tri_roof(c, 5, 10, 7, "thatch_mid", "brass", "thatch_dark")
        c.rect(11, 16, 12, 21, "wood_dark")
        c.px(12, 8, "brass")
        for d in range(1, 8):                                 # four sails on a 2px diagonal cross
            for sx, sy in ((-1, -1), (1, -1), (-1, 1), (1, 1)):
                x, y = 12 + sx * d, 8 + sy * d
                if 0 <= x < T and 0 <= y < T:
                    c.px(x, y, "wood_light" if d % 2 else "wood_mid")
        c.rect(11, 7, 12, 8, "brass")
        info.update(wall_top=11, roof=(5, 10))
    elif style == "chapel":
        _wall(c, 4, 13, 19, 21, "stone")
        _tri_roof(c, 9, 12, 8, "roof_dark", "roof_light", "ash_dark")
        c.rect(10, 4, 13, 12, "rock_mid")                     # bell tower
        c.vline(10, 4, 12, "rock_light")
        c.vline(13, 4, 12, "rock_dark")
        c.rect(11, 6, 12, 8, "ink")
        c.px(11, 7, "brass")
        _tri_roof(c, 1, 3, 3, "roof_dark", "roof_light", "ash_dark")
        c.vline(12, 0, 1, "pale_gold")
        c.rect(10, 16, 13, 21, "wood_dark")                   # arched door
        c.rect(11, 15, 12, 15, "wood_dark")
        c.vline(12, 18, 19, "pale_gold")
        _window(c, 5, 15)
        _window(c, 16, 15)
        info.update(wall_top=13, roof=(1, 12))
    elif style == "granary":
        c.rect(4, 18, 5, 21, "wood_dark")
        c.rect(18, 18, 19, 21, "wood_dark")
        c.rect(3, 17, 20, 17, "rock_mid")                     # staddle caps
        _wall(c, 3, 9, 20, 16, "plank")
        _tri_roof(c, 2, 8, 11, "thatch_mid", "brass", "thatch_dark")
        c.rect(10, 11, 13, 16, "wood_dark")
        c.vline(11, 11, 16, "wood_mid")
        for i, y in enumerate((19, 20, 21)):                  # sacks at the foot
            c.rect(7 + i, y, 8 + i, y, "sand_light")
        c.hline(7, 10, 21, "sand_dark")
        c.vline(1, 14, 21, "wood_mid")                        # ladder
        for y in range(15, 21, 2):
            c.hline(1, 2, y, "wood_dark")
        info.update(wall_top=9, roof=(2, 8))
    elif style == "watchtower":
        _wall(c, 8, 9, 15, 21, "basalt")
        c.rect(6, 6, 17, 8, "wood_mid")                       # platform
        c.hline(6, 17, 6, "wood_light")
        c.hline(6, 17, 8, "wood_dark")
        for x in (6, 9, 12, 15, 17):
            c.vline(x, 4, 5, "wood_dark")
        _tri_roof(c, 1, 3, 5, "roof_dark", "roof_light", "ash_dark")
        c.rect(11, 12, 12, 14, "ink")
        c.rect(11, 18, 12, 21, "wood_dark")
        c.rect(15, 0, 16, 1, "lava_hot")
        info.update(wall_top=9, roof=(1, 8))
    elif style == "lighthouse":
        for i, y in enumerate(range(20, 3, -1)):
            hw = 5 - (20 - y) // 6
            band = "bone" if ((20 - y) // 3) % 2 == 0 else "terracotta"
            c.hline(12 - hw, 11 + hw, y, band)
            c.px(11 + hw, y, "plaster_shadow" if band == "bone" else "cloth_madder_dark")
        c.rect(5, 20, 18, 21, "rock_mid")
        c.hline(5, 18, 20, "rock_light")
        c.rect(9, 3, 14, 5, "pale_gold")
        c.hline(9, 14, 5, "brass")
        c.rect(8, 2, 15, 2, "roof_dark")
        c.rect(11, 0, 12, 1, "roof_dark")
        c.rect(11, 17, 12, 20, "wood_dark")
        _window(c, 10, 10)
        info.update(wall_top=6, roof=(2, 5))
    elif style == "bakery":
        _wall(c, 4, 12, 19, 21, "plaster")
        _tri_roof(c, 4, 11, 10, "thatch_mid", "brass", "thatch_dark")
        c.rect(15, 1, 17, 8, "rock_mid")
        c.vline(15, 1, 8, "rock_light")
        c.hline(15, 17, 1, "rock_dark")
        c.rect(6, 15, 9, 21, "wood_dark")                     # oven arch glowing hot
        c.rect(7, 17, 8, 20, "lava_dark")
        c.hline(7, 8, 19, "lava_hot")
        _door(c, 12, 15, 21)
        _window(c, 16, 15)
        c.rect(3, 17, 4, 18, "brass")                         # bread sign
        info.update(wall_top=12, roof=(4, 11))
    elif style == "school":
        _wall(c, 3, 13, 20, 21, "plaster")
        _tri_roof(c, 6, 12, 10, "roof_light", "bone", "plaster_shadow")
        c.rect(10, 2, 13, 5, "wood_mid")                      # cupola with bell
        c.rect(11, 3, 12, 4, "brass")
        _tri_roof(c, 0, 1, 2, "roof_dark", "roof_light", "ash_dark")
        for x in (5, 11, 16):
            _window(c, x, 15)
        _door(c, 10, 17, 21)
        c.hline(8, 15, 21, "rock_light")
        info.update(wall_top=13, roof=(6, 12))
    else:
        raise ValueError(style)
    return c, info


def render_kit_building(style, state, rng):
    if state == "intact":
        c, _ = kit_intact(style)
    elif state == "construction":
        c = apply_construction(style)
    elif state == "damaged":
        c, info = kit_intact(style)
        apply_damage(c, info, rng)
    else:
        raise ValueError(state)
    c.outline_sel(dark_partner)
    c.despeckle()
    return c


# ------------------------------------------------------------------ props (transparent, feet on row 21)
def kit_prop(kind, rng):
    c = Canvas(T, T)
    if kind == "well":
        c.rect(7, 16, 16, 21, "rock_mid")
        c.hline(7, 16, 16, "rock_light")
        c.hline(7, 16, 21, "rock_dark")
        c.hline(8, 15, 17, "water_deep")
        c.vline(7, 16, 21, "rock_light")
        c.vline(16, 16, 21, "rock_dark")
        c.rect(8, 8, 8, 16, "wood_dark")
        c.rect(15, 8, 15, 16, "wood_dark")
        _tri_roof(c, 4, 8, 6, "thatch_mid", "brass", "thatch_dark")
        c.vline(12, 9, 12, "dust")
        c.rect(11, 13, 12, 14, "wood_mid")
    elif kind == "signpost":
        c.rect(11, 6, 12, 21, "wood_dark")
        c.vline(11, 6, 21, "wood_mid")
        c.rect(3, 7, 10, 10, "wood_light")
        c.hline(3, 10, 10, "wood_dark")
        c.px(3, 8, "wood_dark")
        c.rect(13, 12, 20, 15, "wood_light")
        c.hline(13, 20, 15, "wood_dark")
        c.hline(14, 19, 13, "brass")
        c.hline(4, 9, 8, "wood_dark")
    elif kind == "stall":
        for x in range(3, 21, 2):
            c.rect(x, 7, x + 1, 10, "terracotta" if (x // 2) % 2 == 0 else "bone")
        c.hline(3, 20, 11, "cloth_madder_dark")
        c.rect(3, 12, 3, 21, "wood_dark")
        c.rect(20, 12, 20, 21, "wood_dark")
        c.rect(3, 16, 20, 21, "wood_mid")
        c.hline(3, 20, 16, "wood_light")
        c.hline(3, 20, 21, "wood_dark")
        for x, col in ((5, "berry"), (9, "leaf_light"), (13, "brass"), (17, "terracotta")):
            c.rect(x, 14, x + 1, 15, col)
    elif kind == "cart":
        c.rect(5, 13, 18, 17, "wood_mid")
        c.hline(5, 18, 13, "wood_light")
        c.hline(5, 18, 17, "wood_dark")
        c.rect(6, 11, 17, 12, "sand_light")                   # straw load
        c.hline(6, 17, 11, "sand_mid")
        c.disc(8, 19, 3, "wood_dark")
        c.disc(8, 19, 2, "wood_light")
        c.px(8, 19, "brass")
        c.disc(16, 19, 3, "wood_dark")
        c.disc(16, 19, 2, "wood_light")
        c.px(16, 19, "brass")
        c.hline(18, 22, 16, "wood_dark")                      # shafts
    elif kind == "campfire":
        for x, y in ((6, 20), (8, 21), (15, 21), (17, 20)):
            c.rect(x, y, x + 1, y, "rock_mid")
        c.hline(8, 15, 20, "wood_dark")
        c.hline(9, 14, 19, "wood_mid")
        c.rect(10, 14, 13, 18, "lava_hot")
        c.rect(11, 12, 12, 13, "lava_hot")
        c.rect(11, 15, 12, 18, "pale_gold")
        c.px(11, 11, "lava_hot")
    elif kind == "menhir":
        for y in range(3, 22):
            hw = 3 if y > 7 else 2
            x0, x1 = 12 - hw, 11 + hw
            c.hline(x0, x1, y, "rock_mid")
            c.px(x0, y, "rock_light")
            c.px(x1, y, "rock_dark")
        c.rect(9, 17, 14, 21, "leaf_mid")
        c.hline(9, 14, 17, "leaf_light")
        c.rect(11, 8, 12, 9, "brass")
        c.rect(11, 12, 12, 12, "brass")
    elif kind == "flowers":
        c.rect(5, 17, 18, 21, "grass_mid")
        c.hline(7, 16, 16, "grass_mid")
        c.hline(5, 18, 17, "grass_light")
        for x, y, col in ((6, 18, "berry"), (10, 17, "pale_gold"), (14, 18, "bone"), (8, 20, "bone"), (12, 20, "berry"),
                          (16, 20, "pale_gold")):
            c.rect(x, y, x + 1, y, col)
            c.px(x, y + 1, "leaf_dark")
    elif kind == "logpile":
        for r, y in enumerate((19, 15, 11)):                  # three stacked rows, each row 3px tall, 1px dark gap beneath
            x0, x1 = 3 + r * 2, 20 - r * 2
            c.rect(x0, y, x1, y + 2, "wood_mid")
            c.hline(x0, x1, y, "wood_light")
            c.hline(x0, x1, y + 3, "wood_dark")
            for ex in (x0, x1 - 1):                           # end-grain discs
                c.rect(ex, y, ex + 1, y + 2, "sand_mid")
                c.px(ex, y + 1, "wood_dark")
            for sx in range(x0 + 4, x1 - 3, 4):               # log seams
                c.vline(sx, y + 1, y + 2, "wood_dark")
    elif kind == "fence":
        for x in (3, 10, 17):
            c.rect(x, 13, x + 1, 21, "wood_dark")
            c.vline(x, 13, 21, "wood_mid")
        c.hline(3, 18, 15, "wood_light")
        c.hline(3, 18, 16, "wood_mid")
        c.hline(3, 18, 18, "wood_light")
        c.hline(3, 18, 19, "wood_mid")
    else:
        raise ValueError(kind)
    c.outline_sel(dark_partner)
    c.despeckle()
    return c


# ------------------------------------------------------------------ terrain (opaque, seamless: all dabs stay inside)
def kit_terrain(kind, rng):
    if kind == "field":
        c = Canvas(T, T)
        for y in range(T):
            band = y % 4
            c.hline(0, T - 1, y, ("soil_mid", "soil_light", "soil_mid", "soil_dark")[band])
        occ = set()
        for y in (1, 5, 9, 13, 17, 21):
            for x in range(1, T - 2, 4):
                if rng.random() < 0.8:
                    c.rect(x, y, x + 1, y, "leaf_light")
                    c.px(x, y - 1, "leaf_mid") if y > 0 else None
        return c
    if kind == "meadow":
        c = texture("grass", rng)
        occ = set()
        for col, n in (("bone", 3), ("pale_gold", 3), ("berry", 2)):
            occ = _dabs(c, rng, col, n, shapes=((2, 1),), occ=occ, pad=2)
        return c
    if kind == "marsh":
        c = Canvas(T, T)
        c.fill("grass_dark")
        occ = _dabs(c, rng, "water_shallow", 4, shapes=((4, 2), (5, 2), (3, 2)))
        occ = _dabs(c, rng, "water_mid", 3, shapes=((3, 1), (4, 1)), occ=occ)
        _dabs(c, rng, "grass_mid", 5, occ=occ)
        _dabs(c, rng, "leaf_light", 3, shapes=((1, 3),), occ=occ)
        return c
    if kind == "plaza":
        c = Canvas(T, T)
        c.fill("road_mid")
        for r, y in enumerate(range(0, T, 4)):
            c.hline(0, T - 1, y + 3, "road_dark")
            off = 0 if r % 2 == 0 else 3
            for x in range(off, T, 6):
                c.vline(x % T, y, y + 2, "road_dark")
                c.hline((x + 1) % T, (x + 3) % T if (x + 3) < T else T - 1, y, "road_light") if x + 3 < T else None
        return c
    raise ValueError(kind)
