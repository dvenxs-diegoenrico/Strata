"""Procedural 24x24 character sprites and 48x48 portraits (Art Bible §06 layer assembly).

All colours are palette *names*; see canvas.py. Light comes from the top-left.
"""
from __future__ import annotations

import math

from PIL import Image

from canvas import Canvas
from shading import dark_partner

# ---------------------------------------------------------------- colour helpers
HAIR_SHADE_LIGHT = {  # base -> (shade, light), all existing palette names
    "hair_black": ("ink", "hair_brown"),
    "hair_brown": ("hair_black", "hair_auburn"),
    "hair_auburn": ("hair_brown", "roof_light"),
    "hair_blond": ("thatch_mid", "sand_light"),
    "hair_gray": ("rock_light", "parchment"),
    "hair_white": ("dust", "bone"),
}


def cloth(hue, tone=""):
    return f"cloth_{hue}{('_' + tone) if tone else ''}"


def skin(k, tone=""):
    return f"skin_{k}{('_' + tone) if tone else ''}"


def hair_for_age(base, age, side=False):
    if age == "elder":
        return "hair_gray" if base != "hair_gray" else "hair_white"
    if age == "middle_aged" and side:
        return "hair_gray"
    return base


def mouth_ink(ch):
    return "ink" if ch["skin"] in "def" else "roof_dark"


# =================================================================== SPRITES 24x24
AGE_SPR = {
    "youth": dict(legs=3, torso=4, half=3, head_h=7, stoop=0),
    "adult": dict(legs=5, torso=7, half=4, head_h=8, stoop=0),
    "middle_aged": dict(legs=5, torso=7, half=5, head_h=8, stoop=0),
    "elder": dict(legs=4, torso=6, half=4, head_h=8, stoop=1),
}
FEET = 22
CX = 12


def _tool(c, name, x, torso_top, head_top, dy):
    """Held tool/prop to the right of the body. dy<0 = raised (working pose)."""
    t = torso_top + dy
    if name == "net":
        c.vline(x, t - 1, FEET, "wood_mid")
        c.rect(x, t - 3, x + 2, t - 1, "sand_mid")
        c.hline(x, x + 2, t - 3, "sand_dark")
    elif name == "hoe":
        c.vline(x, t - 2, FEET, "wood_mid")
        c.rect(x, t - 3, x + 2, t - 3, "rock_light")
        c.px(x + 2, t - 2, "rock_mid")
    elif name == "hammer":
        c.vline(x, t, t + 5, "wood_mid")
        c.rect(x - 1, t - 2, x + 1, t - 1, "rock_mid")
        c.hline(x - 1, x + 1, t - 2, "rock_light")
    elif name == "herbs":
        c.rect(x, t + 2, x + 1, t + 5, "grass_mid")
        c.px(x, t + 2, "grass_hi")
        c.px(x + 1, t + 1, "berry")
    elif name == "satchel":
        c.rect(x - 1, t + 3, x + 1, t + 5, "wood_dark")
        c.hline(x - 1, x + 1, t + 3, "wood_light")
        c.px(x, t + 4, "pale_gold")
    elif name == "staff":
        c.vline(x, t - 4, FEET, "wood_light")
        c.rect(x - 1, t - 6, x, t - 5, "brass")


WALKS = ("walking-a", "walking-b", "walking-c", "walking-d")   # 4-frame loop: contact L, passing, contact R, passing
POSES = ("walking-a", "walking-b", "walking-c", "walking-d", "sleeping", "socializing", "eating", "carrying", "celebrating",
         "arguing", "grieving", "illness")


def render_sprite(ch, age="adult", profession=None, prof=None, state="idle"):
    """ch: character recipe; prof: profession recipe dict (or None); state: idle/working/<pose>."""
    pose = state if state in POSES else "idle"
    c = Canvas(24, 24)
    a = AGE_SPR[age]
    half, legs, torso_h, head_h = a["half"], a["legs"], a["torso"], a["head_h"]
    stoop = a["stoop"]
    cut = ch["cut"]
    base, acc = ch["cloth_base"], ch["cloth_accent"]
    sk = skin(ch["skin"])
    sh = skin(ch["skin"], "shade")
    bob = {"walking-a": 1, "walking-b": 1}.get(pose, 0)   # contact frames sink 1px; passing frames (c/d) ride high (never clips the canvas top)
    head_dy = 1 if pose in ("grieving", "illness") else 0               # head sinks: slumped shoulders
    torso_bot = FEET - legs + bob
    torso_top = torso_bot - torso_h + 1
    x0, x1 = CX - half, CX + half - 1
    ht = torso_top - head_h + stoop + head_dy
    shift = stoop + (1 if pose == "illness" else 0)
    hx0, hx1 = CX - 4 + shift, CX + 3 + shift
    hair_main = hair_for_age(ch["hair_color"], age)
    hair_side = hair_for_age(ch["hair_color"], age, side=True)
    headwear = ch["headwear"]
    apron = False
    tool = None
    if prof:
        headwear = prof["headwear"]
        apron = prof["apron"]
        tool = prof["tool"]

    # legs + shoes. Walking: one leg steps wide while the other lifts and tucks in; celebrating: both feet leave the ground.
    # contact frames: one leg steps wide, the other tucks; passing frames: legs under the body, swing leg lifted
    wide, tuck = {"walking-a": (CX - 3, CX + 1), "walking-b": (CX + 1, CX - 3),
                  "walking-c": (None, CX + 1), "walking-d": (None, CX - 3)}.get(pose, (None, None))
    leg_top = FEET - legs + 1 + min(bob, 0)
    for lx in (CX - 3, CX + 1):
        left = lx < CX
        ox = (-1 if left else 1) if lx == wide else ((1 if left else -1) if lx == tuck else 0)
        up = 1 if (lx == tuck or pose == "celebrating") else 0
        x = lx + ox
        if cut != "robe":
            c.rect(x, leg_top, x + 1, FEET - up, cloth(base, "dark"))
        shoe_y = FEET - up if cut != "robe" else (FEET - 1 if lx == tuck else FEET)
        if cut == "robe" and pose in WALKS:
            c.hline(x, x + 1, shoe_y, "wood_dark")
        elif cut == "robe":
            if pose != "celebrating":                         # jumping: feet leave the floor (no shoe row)
                c.hline(lx, lx + 1, FEET, "wood_dark")
        else:
            c.hline(x - 1 if left else x, x + 1 if left else x + 2, shoe_y, "wood_dark")
    # torso
    c.rect(x0, torso_top, x1, torso_bot, cloth(base))
    c.vline(x1, torso_top, torso_bot, cloth(base, "dark"))
    c.vline(x0 + 1, torso_top + 1, torso_bot - 1, cloth(base, "light"))
    c.px(x0, torso_bot, sk)
    c.px(x1, torso_bot, sk)
    if cut == "robe":
        for y in range(torso_bot + 1, FEET):
            c.hline(x0 - 1, x1 + 1, y, cloth(base))
            c.px(x1 + 1, y, cloth(base, "dark"))
        c.hline(x0 - 1, x1 + 1, FEET - 1, cloth(base, "dark"))
    if acc:
        if cut == "wrap":
            for i in range(torso_h):
                c.hline(x0 + 1 + i, x0 + 2 + i, torso_top + i, cloth(acc))
        else:
            c.hline(CX - 2, CX + 1, torso_top, cloth(acc))        # collar
            if cut == "tunic":
                c.hline(x0, x1, torso_bot - 1, cloth(acc))         # belt
    if apron:
        c.rect(CX - 2, torso_top + 2, CX + 1, FEET - 1 if cut == "robe" else torso_bot + 2, "wood_dark")
        c.hline(CX - 2, CX + 1, torso_top + 2, "wood_mid")

    # head
    insets = {r: 0 for r in range(head_h)}
    insets[0] = 1
    if ch["head_shape"] in ("oval", "round"):
        insets[head_h - 1] = 2 if ch["head_shape"] == "oval" else 1
        if ch["head_shape"] == "oval":
            insets[head_h - 2] = 1
    for r in range(head_h):
        i = insets[r]
        c.hline(hx0 + i, hx1 - i, ht + r, sk)
        if hx1 - i >= hx0 + i:
            c.px(hx1 - i, ht + r, sh)
    c.hline(hx0 + insets[head_h - 1], hx1 - insets[head_h - 1], ht + head_h - 1, sh)
    ey = ht + 3
    ex_l, ex_r = CX - 2 + shift, CX + 1 + shift
    ek = "ink"
    c.px(ex_l, ey, ek)
    c.px(ex_r, ey, ek)
    if ch["eyes"] == "round":
        c.px(ex_l, ey + 1, ek)
        c.px(ex_r, ey + 1, ek)
    mouth_y = ht + head_h - 2
    nose_y = mouth_y - 1
    if ch["nose"] == "long":
        c.px(CX + shift, nose_y, sh)
    elif ch["nose"] == "broad":
        c.hline(CX - 1 + shift, CX + shift, nose_y, sh)
    mcol = "ink" if ch["facial_hair"] == "beard" else sh
    c.hline(CX - 1 + shift, CX + shift, mouth_y, mcol)
    if age in ("middle_aged", "elder"):
        c.px(hx0 + 1, mouth_y - 1, sh)
        c.px(hx1 - 2, mouth_y - 1, sh)

    # hair / hood
    style = "covered" if headwear == "hood" else ch["hair"]
    if style == "short":
        c.hline(hx0 + 1, hx1 - 1, ht - 1, hair_main)
        c.rect(hx0, ht, hx1, ht + 1, hair_main)
        c.px(hx0, ht + 2, hair_side)
        c.px(hx1, ht + 2, hair_side)
    elif style in ("cropped", "bun"):
        c.hline(hx0 + 1, hx1 - 1, ht - 1, hair_main)
        c.hline(hx0, hx1, ht, hair_main)
        if style == "bun":
            c.rect(CX - 1 + shift, ht - 3, CX + 1 + shift, ht - 2, hair_main)
    elif style == "long":
        c.hline(hx0 + 1, hx1 - 1, ht - 1, hair_main)
        c.rect(hx0, ht, hx1, ht + 1, hair_main)
        c.vline(hx0, ht + 2, ht + head_h + 1, hair_side)
        c.vline(hx1, ht + 2, ht + head_h + 1, hair_side)
    elif style == "covered":
        hood = acc if headwear != "hood" else base
        c.hline(hx0 + 1, hx1 - 1, ht - 1, cloth(hood, "dark"))
        c.rect(hx0 - 1, ht, hx1 + 1, ht + 1, cloth(hood))
        for y in range(ht + 2, ht + head_h):
            c.px(hx0 - 1, y, cloth(hood, "dark"))
            c.px(hx0, y, cloth(hood))
            c.px(hx1, y, cloth(hood, "dark"))
            c.px(hx1 + 1, y, cloth(hood, "dark"))
    # headwear
    if headwear == "headband":
        c.hline(hx0, hx1, ht + 1, cloth(acc))
    elif headwear == "strawhat":
        c.hline(hx0 - 2, hx1 + 2, ht, "thatch_mid")
        c.hline(hx0 - 1, hx1 + 1, ht + 1, "thatch_dark")
        c.hline(hx0 + 1, hx1 - 1, ht - 1, "thatch_mid")
        c.hline(hx0 + 2, hx1 - 2, ht - 2, "thatch_mid")
    elif headwear == "cap":
        c.hline(hx0 + 1, hx1 - 1, ht - 1, cloth(base, "dark"))
        c.hline(hx0, hx1, ht, cloth(base, "dark"))
        c.px(hx0 + 1, ht - 1, cloth(base))
    # facial hair
    fh = ch["facial_hair"]
    if fh == "stubble":
        c.hline(hx0 + 2, hx1 - 2, ht + head_h - 2, sh)
    elif fh == "mustache":
        c.hline(CX - 2 + shift, CX + 1 + shift, nose_y, hair_main)
    elif fh == "beard":
        c.hline(hx0 + 1, hx1 - 1, ht + head_h - 2, hair_main)
        c.hline(hx0 + 2, hx1 - 2, ht + head_h - 1, hair_main)
        c.hline(CX - 2 + shift, CX + 1 + shift, nose_y, hair_main)
        c.hline(CX - 1 + shift, CX + shift, mouth_y, "ink")
    # accessory
    accs = ch["accessory"]
    if accs == "necklace":
        c.hline(CX - 1, CX, torso_top + 1, "brass")
    elif accs == "earring":
        c.px(hx0 - 0, ht + head_h - 3, "brass")
        c.px(hx1 + 0, ht + head_h - 3, "brass")
    elif accs == "satchel" and not tool:
        c.vline(CX + 2, torso_top, torso_bot, "wood_mid")
        c.rect(x1 + 1, torso_bot - 2, x1 + 3, torso_bot, "wood_dark")
    elif accs == "scarf":
        c.hline(CX - 3, CX + 2, torso_top, cloth(acc))
        c.vline(CX + 2, torso_top + 1, torso_top + 3, cloth(acc, "dark"))
    # age props
    if age == "elder":
        cane_x = x1 + 2
        c.vline(cane_x, torso_top + 3, FEET, "wood_mid")
        c.hline(cane_x - 1, cane_x, torso_top + 2, "wood_mid")
    cm, cd = cloth(base), cloth(base, "dark")
    if pose == "socializing":                        # open-handed gesture
        c.vline(x1 + 1, torso_top - 1, torso_top + 1, cm)
        c.px(x1 + 1, torso_top - 2, sk)
        c.px(x1, torso_bot, cd)
    elif pose in ("walking-c", "walking-d"):         # passing: arms swing back past the body, hands at the hips
        hand_x = x1 if pose == "walking-c" else x0
        c.px(hand_x + (1 if hand_x == x1 else -1), torso_bot - 1, cm)
        c.px(hand_x + (1 if hand_x == x1 else -1), torso_bot, sk)
        c.px(x0 if hand_x == x1 else x1, torso_bot, cd)
    elif pose in ("walking-a", "walking-b"):         # arms counter-swing against the legs: bent forward arm, tucked back arm
        fwd_x, back_x = (x0, x1) if pose == "walking-a" else (x1, x0)
        out = -1 if fwd_x == x0 else 1
        c.px(fwd_x + out, torso_bot - 2, cm)
        c.px(fwd_x + out, torso_bot - 1, cm)
        c.px(fwd_x + out, torso_bot, sk)
        c.px(fwd_x, torso_bot, cd)
        c.px(back_x, torso_bot, cd)
        c.px(back_x, torso_bot - 1, cd)
    elif pose == "eating":                           # bread raised to an open mouth
        c.vline(x1 + 1, mouth_y + 1, torso_top + 1, cm)
        c.px(x1 + 1, mouth_y, sk)
        c.rect(hx1 - 1, mouth_y - 1, hx1 + 1, mouth_y, "thatch_mid")
        c.hline(hx1 - 1, hx1 + 1, mouth_y - 1, "pale_gold")
        c.hline(CX - 1 + shift, CX + shift, mouth_y, "ink")
        c.px(x0, torso_bot, cd)
    elif pose == "carrying":                         # both arms hug a produce crate
        top = torso_top + 1
        bot = min(torso_top + 5, FEET - 3)
        c.rect(x0 - 1, top, x1 + 1, bot, "wood_mid")
        c.hline(x0 - 1, x1 + 1, top, "wood_light")
        c.hline(x0 - 1, x1 + 1, bot, "wood_dark")
        c.vline(CX, top + 1, bot - 1, "wood_dark")
        c.vline(x0 - 1, top, bot, "wood_dark")
        c.vline(x1 + 1, top, bot, "wood_dark")
        c.vline(x0 - 1, top + 1, top + 2, sk)
        c.vline(x1 + 1, top + 1, top + 2, sk)
        c.hline(CX - 2, CX + 1, top - 1, "grass_hi")
        c.hline(CX - 1, CX + 2, top - 2, "grass_mid")
    elif pose == "celebrating":                      # both arms up in a V, confetti, open smile
        for ax in (x0 - 1, x1 + 1):
            c.vline(ax, ht - 1, torso_top + 1, cm)
            c.px(ax, ht - 2, sk)
        c.hline(x0 - 4, x0 - 3, ht - 1, "pale_gold")                 # confetti: 2px flecks, never single pixels
        c.hline(x1 + 3, x1 + 4, ht - 1, "berry")
        c.hline(x0 - 4, x0 - 3, ht + 2, "berry")
        c.hline(x1 + 3, x1 + 4, ht + 2, "pale_gold")
        c.hline(CX - 1 + shift, CX + shift, mouth_y, "ink")
        c.hline(CX - 2 + shift, CX + 1 + shift, mouth_y - 1, sh)
    elif pose == "arguing":                          # jabbing finger, fist on hip, scowl
        c.hline(x1 + 1, x1 + 2, torso_top + 1, cm)
        c.px(x1 + 3, torso_top + 1, sk)
        c.px(x1 + 4, torso_top + 1, sk)
        c.px(x0 - 1, torso_top + 2, cm)
        c.px(x0 - 1, torso_top + 3, sk)
        c.hline(ex_l - 1, ex_l, ey - 1, "ink")
        c.hline(ex_r, ex_r + 1, ey - 1, "ink")
        c.rect(CX - 1 + shift, mouth_y - 1, CX + shift, mouth_y, "ink")
    elif pose == "grieving":                         # face buried in both hands, tears, slumped shoulders
        for sx, ax in ((0, hx0), (1, hx1)):
            c.vline(ax, ht + head_h - 1, torso_top + 1, cm)
        hy = ey + 2
        c.rect(CX - 3 + shift, hy, CX - 2 + shift, hy + 1, sk)
        c.rect(CX + 1 + shift, hy, CX + 2 + shift, hy + 1, sk)
        c.hline(CX - 3 + shift, CX - 2 + shift, hy + 1, sh)
        c.hline(CX + 1 + shift, CX + 2 + shift, hy + 1, sh)
        c.px(ex_l, ey + 1, "water_shallow")
        c.px(ex_r, ey + 1, "water_shallow")
    elif pose == "illness":                          # hunched, green about the gills, hand on stomach, sweat
        c.px(hx0 + 1, ey + 2, "grass_light")
        c.px(hx1 - 1, ey + 2, "grass_light")
        c.rect(CX - 1, torso_top + 3, CX, torso_top + 3, sk)
        c.px(x0, torso_top + 3, cm)
        c.px(x0 + 1, torso_top + 3, cm)
        c.vline(hx1 + 1, ht + 1, ht + 2, "water_shallow")
        c.px(hx1 + 1, ht, "water_foam")
    # profession tool
    if tool:
        dy = -2 if state == "working" else 0
        _tool(c, tool, x1 + 2, torso_top, ht, dy)
        if state == "working":
            c.px(x1 + 1, torso_top + 1, cloth(base))
            c.px(x1 + 1, torso_top, sk)

    if pose == "sleeping":                           # lie the figure down on a bedroll, head left
        r = Canvas(24, 24)
        for y in range(24):
            for x in range(24):
                r.g[23 - x][y] = c.g[y][x]           # 90 deg counter-clockwise
        c = Canvas(24, 24)
        c.stamp(r, 0, 5)                             # settle onto the floor
        c.rect(1, 21, 22, 22, "cloth_undyed")
        c.hline(1, 22, 22, "cloth_undyed_dark")
        c.rect(1, 19, 3, 20, "cloth_undyed")         # pillow
        c.outline_sel(dark_partner)
        c.despeckle()
        return c
    c.outline_sel(dark_partner)
    # contact shadow (after outline so it stays soft)
    c.hline(CX - 4, CX + 3, 23, "warm_charcoal")
    c.despeckle()
    return c


# =================================================================== PORTRAITS 48x48
EXPR = {
    "neutral":   dict(bl=[0, 0, 0, 0, 0], br=[0, 0, 0, 0, 0], lid=0, wide=0, mouth="flat"),
    "content":   dict(bl=[0, 0, 0, 0, 0], br=[0, 0, 0, 0, 0], lid=1, wide=0, mouth="smile", blush=True, arc=True),
    "curious":   dict(bl=[0, 0, 0, 0, 0], br=[-2, -2, -2, -2, -2], lid=0, wide=1, mouth="o"),
    "confident": dict(bl=[1, 1, 1, 0, 0], br=[0, 0, 1, 1, 1], lid=1, wide=0, mouth="smirk"),
    "worried":   dict(bl=[2, 1, 0, -1, -2], br=[-2, -1, 0, 1, 2], lid=0, wide=1, mouth="wobble", sweat=True),
    "tired":     dict(bl=[1, 1, 1, 1, 1], br=[1, 1, 1, 1, 1], lid=2, wide=0, mouth="small", bags=True),
    "angry":     dict(bl=[-2, -1, 0, 1, 2], br=[2, 1, 0, -1, -2], lid=1, wide=0, mouth="frown_tight"),
    "grieving":  dict(bl=[2, 1, 0, -2, -3], br=[-3, -2, 0, 1, 2], lid=1, wide=0, mouth="frown", tears=True),
}
MOUTHS = {  # (dx, dy) relative to (23, mouth_y); face centre is x=23.5
    "flat":        [(dx, 0) for dx in range(-2, 2)],
    "small":       [(dx, 0) for dx in range(-1, 1)],
    "smile":       [(dx, 0) for dx in range(-3, 3)] + [(-3, -1), (2, -1)],
    "smirk":       [(dx, 0) for dx in range(-2, 3)] + [(3, 0), (3, -1)],
    "o":           [(dx, dy) for dx in (-1, 0) for dy in (-1, 0, 1)],
    "wobble":      [(dx, 0) for dx in range(-3, 1)] + [(dx, 1) for dx in range(0, 3)],
    "frown":       [(dx, 0) for dx in range(-3, 3)] + [(-3, 1), (2, 1)],
    "frown_tight": [(dx, 0) for dx in range(-2, 2)] + [(-2, 1), (1, 1)],
}
HEAD = {  # rx, ry, cy
    "youth": (9.5, 10.5, 22.5),
    "adult": (10.5, 12.0, 20.5),
    "middle_aged": (11.0, 12.0, 20.5),
    "elder": (10.0, 12.5, 21.5),
}
PCX = 23.5


def _head_mask(shape, rx, ry, cy):
    def inside(x, y, grow=0.0):
        dx, dy = (x - PCX) / (rx + grow), (y - cy) / (ry + grow)
        if shape == "oval":
            taper = 1 - 0.28 * max(0.0, dy) ** 2
            return (dx / taper) ** 2 + dy ** 2 <= 1.0
        if shape == "round":
            return (dx / 1.07) ** 2 + (dy / 0.96) ** 2 <= 1.0
        return abs(dx) ** 4 + abs(dy) ** 4 <= 1.0  # square, softened corners
    return inside


def render_portrait(ch, age="adult", expr="neutral"):
    c = Canvas(48, 48)
    rx, ry, cy = HEAD[age]
    ytop = cy - ry
    sk, sh, sl = skin(ch["skin"]), skin(ch["skin"], "shade"), skin(ch["skin"], "light")
    base, acc = ch["cloth_base"], ch["cloth_accent"]
    hair_main = hair_for_age(ch["hair_color"], age)
    hair_side = hair_for_age(ch["hair_color"], age, side=True)
    hs_main, hl_main = HAIR_SHADE_LIGHT[hair_main]
    hs_side, hl_side = HAIR_SHADE_LIGHT[hair_side]
    inside = _head_mask(ch["head_shape"], rx, ry, cy)
    ex = EXPR[expr]
    hood = ch["headwear"] == "hood"
    style = "covered" if hood else ch["hair"]
    eye_y = int(round(cy)) - 1
    mouth_y = int(round(cy + ry * 0.60))
    ink = "ink"
    mink = mouth_ink(ch)

    def in_ellipse(x, y, ecx, ecy, erx, ery):
        return ((x - ecx) / erx) ** 2 + ((y - ecy) / ery) ** 2 <= 1.0

    # ---- back hair (long) -------------------------------------------------
    if style == "long":
        for y in range(int(ytop) + 2, 48):
            for x in range(48):
                if abs(x - PCX) <= rx + 3.2 and (y < ytop + ry + 10 or abs(x - PCX) > rx - 1):
                    if in_ellipse(x, y, PCX, cy + 4, rx + 3.6, ry + 9) or y > cy:
                        c.px(x, y, hair_side)
    # ---- ears ---------------------------------------------------------------
    for sx in (-1, 1):
        for y in range(48):
            for x in range(48):
                if in_ellipse(x, y, PCX + sx * (rx + 0.2), cy + 1, 2.0, 3.2):
                    c.px(x, y, sh)
    # ---- shoulders / clothing ---------------------------------------------
    sy = 37 if age != "elder" else 39
    for y in range(sy, 48):
        i = max(0, [5, 3, 2, 1, 1][min(y - sy, 4)] if age != "elder" else [7, 5, 4, 3, 2, 1][min(y - sy, 5)])
        for x in range(6 + i, 42 - i):
            col = cloth(base)
            if x >= 33:
                col = cloth(base, "dark")
            elif x <= 11:
                col = cloth(base, "light")
            c.px(x, y, col)
    cut = ch["cut"]
    neck_top = int(cy + ry) - 3
    for y in range(neck_top, sy + 4):
        c.hline(20, 27, y, sh)
    if cut == "robe":
        c.rect(17, sy - 3, 30, sy + 1, cloth(acc, "dark"))
        c.rect(18, sy - 3, 29, sy - 1, cloth(acc))
        c.rect(21, sy - 2, 26, sy + 1, sh)
    elif cut == "wrap":
        for i in range(0, 10):
            c.hline(16 + i, 18 + i, sy + i, cloth(acc))
            c.hline(31 - i - 2, 31 - i, sy + i, cloth(base, "dark"))
        for i in range(0, 5):
            c.hline(21 + i, 26 - i, sy + i - 1, sh)
    else:
        c.ellipse(PCX, sy - 1.0, 6.2, 5.0, cloth(acc, "dark"))
        c.ellipse(PCX, sy - 1.4, 5.2, 4.2, sh)
    # ---- head ---------------------------------------------------------------
    for y in range(48):
        for x in range(48):
            if inside(x, y):
                col = sk
                if x >= PCX + rx * 0.55:
                    col = sh
                elif y >= cy + ry * 0.78:
                    col = sh
                elif x <= PCX - rx * 0.45 and y < cy + 2 and y > ytop + 8:
                    col = sl
                c.px(x, y, col)
    # ---- nose ---------------------------------------------------------------
    ny = eye_y + 5
    if ch["nose"] == "small":
        c.hline(23, 24, ny, sh)
    elif ch["nose"] == "long":
        c.vline(24, eye_y + 1, ny, sh)
        c.hline(22, 24, ny + 1, sh)
    else:
        c.hline(21, 26, ny, sh)
        c.hline(23, 24, ny - 1, sh)
    # ---- facial hair --------------------------------------------------------
    fh = ch["facial_hair"]
    if fh == "stubble":
        for y in range(int(mouth_y - 2), 48):
            for x in range(48):
                if inside(x, y) and not (abs(x - 23.5) < 3.5 and abs(y - mouth_y) < 1.6):
                    c.px(x, y, sh)
    elif fh == "mustache":
        c.rect(20, mouth_y - 3, 27, mouth_y - 2, hair_main)
        c.px(19, mouth_y - 2, hair_main)
        c.px(28, mouth_y - 2, hair_main)
        c.hline(21, 26, mouth_y - 3, hs_main)
    elif fh == "beard":
        for y in range(int(mouth_y - 3), 48):
            for x in range(48):
                if inside(x, y):
                    c.px(x, y, hair_main)
        c.hline(18, 29, mouth_y - 3, hs_main)
    # ---- mouth ---------------------------------------------------------------
    for dx, dy in MOUTHS[ex["mouth"]]:
        c.px(23 + dx, mouth_y + dy, mink if fh != "beard" else ink)
    if ex["mouth"] == "o":
        c.rect(23 - 1, mouth_y, 23, mouth_y, "ink")
    # ---- eyes ---------------------------------------------------------------
    eshape = ch["eyes"]
    w, h = {"round": (5, 5), "almond": (6, 4), "small": (4, 4)}[eshape]
    if age == "youth":
        h += 1
    h += ex["wide"]
    for sx in (-1, 1):
        cx_eye = 23.5 + sx * 4.6
        x0 = int(round(cx_eye - w / 2.0 + 0.5))
        y0 = eye_y - 1
        if ex.get("arc"):                                      # happy closed eye: ^ shape
            c.hline(x0 + 1, x0 + w - 2, y0 + 1, ink)
            c.vline(x0, y0 + 2, y0 + 2, ink)
            c.vline(x0 + w - 1, y0 + 2, y0 + 2, ink)
        else:
            c.hline(x0, x0 + w - 1, y0, ink)                   # lash line
            for yy in range(1, h):
                c.hline(x0, x0 + w - 1, y0 + yy, "bone")
            iw = 2 if w < 6 else 3
            ix = x0 + (w - iw) // 2
            for yy in range(1, h):
                c.hline(ix, ix + iw - 1, y0 + yy, ink)
            if h > 2:
                c.px(ix, y0 + 1, "bone")                       # catch-light
            for yy in range(1, 1 + ex["lid"]):
                c.hline(x0, x0 + w - 1, y0 + yy, sh)
        if ex.get("bags") or age == "elder":
            c.hline(x0 + 1, x0 + w - 2, y0 + h, sh)
        if ex.get("tears"):
            tx = x0 + (1 if sx < 0 else w - 2)
            c.vline(tx, y0 + h + 1, y0 + h + 5, "water_shallow")
        # brows (2px thick, shade colour so they stay visible against the hairline)
        arr = ex["bl"] if sx < 0 else ex["br"]
        bcol = hs_main if age != "elder" else "rock_light"
        by = eye_y - 4
        bx0 = x0 - 1
        for i, off in enumerate(arr + [arr[-1]]):
            xx = bx0 + i
            c.px(xx, by + off, bcol)
            c.px(xx, by + off + 1, bcol)
    if ex.get("blush") or age == "youth":
        for sx in (-1, 1):
            bx = 23 + sx * 7 - (1 if sx < 0 else 0)
            c.hline(bx, bx + 2, mouth_y - 3, "roof_light")
            c.hline(bx, bx + 2, mouth_y - 2, "roof_light")
    if ex.get("sweat"):
        c.rect(34, eye_y - 7, 35, eye_y - 5, "water_shallow")
        c.px(34, eye_y - 7, "water_foam")
    # ---- age wear -----------------------------------------------------------
    if age in ("middle_aged", "elder"):
        for sx in (-1, 1):
            c.vline(23 + sx * 6 - (1 if sx < 0 else 0), mouth_y - 3, mouth_y, sh)
    if age == "elder":
        c.hline(19, 28, eye_y - 8, sh)
        c.hline(21, 26, eye_y - 10, sh)
        for sx in (-1, 1):
            c.vline(23 + sx * 9 - (1 if sx < 0 else 0), eye_y, eye_y + 2, sh)
    # ---- hair (front) -------------------------------------------------------
    def hairline(x, kind):
        d = abs(x - PCX)
        if kind == "short":
            return ytop + 6 + 0.38 * d
        return ytop + 4 + 0.25 * d

    if style in ("short", "cropped", "bun", "long"):
        kind = "short" if style in ("short", "long") else "cropped"
        for y in range(48):
            for x in range(48):
                gx = rx + (1.4 if kind == "short" else 0.8)
                gy = ry + (2.0 if kind == "short" else 1.2)
                if in_ellipse(x, y, PCX, cy - 1.6, gx, gy) and y < hairline(x, kind):
                    side = abs(x - PCX) > rx - 3
                    mc, ms, ml = (hair_side, hs_side, hl_side) if side else (hair_main, hs_main, hl_main)
                    col = mc
                    if y < ytop + 3 and x < PCX - 1:
                        col = ml
                    elif y >= hairline(x, kind) - 1.6 and not side:
                        col = ms
                    c.px(x, y, col)
        if style == "bun":
            c.disc(PCX, ytop - 1.5, 4.4, hair_main)
            c.disc(PCX - 1.2, ytop - 2.6, 2.0, hl_main)
            c.hline(21, 26, int(ytop + 1), hs_main)
        if style == "long":
            for y in range(int(ytop + 9), 46):
                c.hline(int(PCX - rx - 3), int(PCX - rx + 1), y, hair_side)
                c.hline(int(PCX + rx - 1.5), int(PCX + rx + 2.5), y, hs_side)
    elif style == "covered":
        hc = acc if not hood else base
        for y in range(48):
            for x in range(48):
                in_outer = in_ellipse(x, y, PCX, cy - 0.5, rx + 3.4, ry + 3.2) and y < cy + ry + 2
                in_face = in_ellipse(x, y, PCX, cy + 1.5, rx - 1.6, ry - 2.0) and y > ytop + 6
                if in_outer and not in_face:
                    col = cloth(hc)
                    if x >= PCX + 5:
                        col = cloth(hc, "dark")
                    elif x <= PCX - 7 and y < cy:
                        col = cloth(hc, "light")
                    c.px(x, y, col)
    # ---- headwear -----------------------------------------------------------
    hw = ch["headwear"]
    if hw == "headband":
        for y in range(int(ytop + 5), int(ytop + 7)):
            for x in range(48):
                if inside(x, y, 0.6):
                    c.px(x, y, cloth(acc, "dark") if y == int(ytop + 6) else cloth(acc))
    elif hw == "strawhat":
        c.ellipse(PCX, ytop + 6, 19, 3.6, "thatch_dark")
        c.ellipse(PCX, ytop + 4.5, 19, 3.4, "thatch_mid")
        c.ellipse(PCX, ytop + 1, 9.5, 6.5, "thatch_mid")
        c.rect(15, int(ytop + 2.5), 32, int(ytop + 3.5), "brass")
        c.ellipse(PCX - 3, ytop - 1, 3.5, 2.2, "brass")
    elif hw == "cap":
        for y in range(int(ytop - 6), int(ytop + 8)):
            for x in range(48):
                if in_ellipse(x, y, PCX, ytop + 4.5, rx + 1.4, 9) and y < ytop + 7:
                    col = cloth(base, "dark")
                    if y < ytop + 1 and x < PCX - 1:
                        col = cloth(base)
                    c.px(x, y, col)
        c.hline(int(PCX - rx - 2), int(PCX + rx + 2), int(ytop + 7), cloth(base, "dark"))
    # ---- accessory ----------------------------------------------------------
    ac = ch["accessory"]
    if ac == "necklace":
        for (x0_, x1_, y_) in ((19, 20, sy + 1), (20, 21, sy + 3), (22, 25, sy + 5), (26, 27, sy + 3), (27, 28, sy + 1)):
            c.hline(x0_, x1_, y_, "brass")
        c.rect(23, sy + 6, 24, sy + 7, "pale_gold")
    elif ac == "earring":
        for sx in (-1, 1):
            xx = int(PCX + sx * (rx + 0.6)) - (1 if sx < 0 else 0)
            c.rect(xx, int(cy + 4), xx + 1, int(cy + 5), "brass")
    elif ac == "satchel":
        for y in range(sy, 48):
            xs = 9 + int((y - sy) * 1.3)
            c.hline(xs, xs + 3, y, "wood_mid")
            c.px(xs + 3, y, "wood_dark")
        c.rect(23, 44, 25, 46, "brass")
    elif ac == "scarf":
        c.ellipse(PCX, sy + 0.5, 9.6, 3.6, cloth(acc))
        c.ellipse(PCX, sy + 1.6, 9.6, 2.6, cloth(acc, "dark"))
        c.rect(26, sy + 2, 29, sy + 8, cloth(acc))
        c.vline(29, sy + 2, sy + 8, cloth(acc, "dark"))

    c.outline_sel(dark_partner)
    c.despeckle()
    return c


# =================================================================== NORMAL MAPS (for 3D billboards)
NORMAL_RADIUS = 3          # px over which a silhouette edge bends the normal away from the viewer
NORMAL_FLAT = (128, 128, 255)


def normal_map_cell(cell):
    """Normal map for one sprite cell (RGBA PIL image, 24x24).

    Encoding: rgb = n * 0.5 + 0.5 with +x right, +y UP, +z toward the viewer; alpha = sprite alpha.
    * Silhouette-driven bulge: pixels within NORMAL_RADIUS of a transparent neighbour lean toward that edge
      (left edge -> -x, right edge -> +x, top edge -> +y, bottom edge -> -y), the interior faces the viewer.
    * Top-lit slope: free-standing sprites (characters, buildings) get a gentle vertical ramp so the head/roof
      catches sunlight (+y) and the feet face downward.
    * Fully opaque tiles stay flat (0, 0, 1): the 3D viewer supplies their real geometry.
    """
    w, h = cell.size
    px = cell.load()
    opaque = [[px[x, y][3] > 0 for x in range(w)] for y in range(h)]
    out = Image.new("RGBA", (w, h), NORMAL_FLAT + (0,))
    po = out.load()
    pts = [(x, y) for y in range(h) for x in range(w) if opaque[y][x]]
    if not pts:
        return out
    if len(pts) == w * h:                                   # solid tile -> flat
        for (x, y) in pts:
            po[x, y] = NORMAL_FLAT + (255,)
        return out
    top, bot = min(p[1] for p in pts), max(p[1] for p in pts)
    span = max(1, bot - top)
    R = NORMAL_RADIUS

    def run(x, y, dx, dy):
        """Steps to the first transparent pixel (outside the cell counts as solid), capped at R."""
        for k in range(1, R + 1):
            nx, ny = x + dx * k, y + dy * k
            if not (0 <= nx < w and 0 <= ny < h):
                return R
            if not opaque[ny][nx]:
                return k
        return R

    for (x, y) in pts:
        a_l, a_r = 1 - run(x, y, -1, 0) / R, 1 - run(x, y, 1, 0) / R
        a_u, a_d = 1 - run(x, y, 0, -1) / R, 1 - run(x, y, 0, 1) / R
        nx = (a_r - a_l) * 0.9
        ny = (a_u - a_d) * 0.9 + 0.30 * (0.5 - (y - top) / span)
        nz2 = 1.0 - nx * nx - ny * ny
        nz = math.sqrt(nz2) if nz2 > 0.1 else math.sqrt(0.1)
        ln = math.sqrt(nx * nx + ny * ny + nz * nz)
        nx, ny, nz = nx / ln, ny / ln, nz / ln
        po[x, y] = tuple(int(round((v * 0.5 + 0.5) * 255)) for v in (nx, ny, nz)) + (255,)
    return out


def normal_sheet(sheet, cell=24):
    """Normal map sheet with the exact UV layout of `sheet` (per-cell, so edges never leak between sprites).

    `cell` is an int (square cells) or a (w, h) tuple (e.g. the 32x48 tall sheet)."""
    cw, ch = (cell, cell) if isinstance(cell, int) else tuple(cell)
    out = Image.new("RGBA", sheet.size, NORMAL_FLAT + (0,))
    for cy in range(0, sheet.height, ch):
        for cx in range(0, sheet.width, cw):
            out.paste(normal_map_cell(sheet.crop((cx, cy, cx + cw, cy + ch))), (cx, cy))
    return out
