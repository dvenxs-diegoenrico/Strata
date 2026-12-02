"""T8 street-zoom characters: 32x48, adult proportions (~6 face-heights tall), larger expressive face.

Same 12-layer assembly as the 24px sprites (render_characters.py): the identical recipe fields drive skin, head shape,
eyes/brows, nose/mouth, hair, facial hair, clothing cut + ramps, headwear and accessory, so a character keeps its identity
across the two sets. Poses: idle, walking-a (contact: body sinks 1px, one leg steps wide, the other lifts), walking-b
(passing). Light from the top-left; selective outline; baked stepped oval drop shadow in the last two rows.

Layout (y down, centre line between pixel columns 15|16):
    y 2..3   hair crown          y 13..25 torso (shoulders 12 wide -> waist 10)   y 26..43 legs / robe
    y 4..11  face (10 wide, 8 high) y 14..27 arms (2 wide) + hands        y 44..45 shoes, y 46..47 shadow
"""
from __future__ import annotations

from canvas import Canvas
from render_characters import HAIR_SHADE_LIGHT, cloth, hair_for_age, mouth_ink, skin
from shading import dark_partner

W, H = 32, 48
POSES = ("idle", "walking-a", "walking-b")
HEAD_TOP, HEAD_ROWS = 4, 8                      # face rows y 4..11
X0, X1 = 11, 20                                 # face columns


def _inset(shape):
    return {"oval": [2, 1, 0, 0, 0, 0, 1, 3], "round": [2, 1, 0, 0, 0, 0, 1, 2], "square": [1, 0, 0, 0, 0, 0, 0, 1]}[shape]


def render_tall(ch, pose="idle") -> Canvas:
    c = Canvas(W, H)
    base, acc = ch["cloth_base"], ch["cloth_accent"]
    sk, sh, sl = skin(ch["skin"]), skin(ch["skin"], "shade"), skin(ch["skin"], "light")
    hair_main = hair_for_age(ch["hair_color"], "adult")
    h_shade, h_light = HAIR_SHADE_LIGHT[hair_main]
    cut = ch["cut"]
    headwear = ch["headwear"]
    walking = pose in ("walking-a", "walking-b")
    dy = 1 if pose == "walking-a" else 0                              # contact frame sinks 1px; passing frame stays high
    wide, tuck = {"walking-a": ("L", "R"), "walking-b": ("R", "L")}.get(pose, (None, None))

    # ---------------------------------------------------------------- legs, shoes (a robe hides the legs)
    leg_top, leg_bot = 26 + dy, 43
    for side, lx in (("L", 12), ("R", 17)):
        ox = (-2 if side == "L" else 2) if side == wide else ((1 if side == "L" else -1) if side == tuck else 0)
        up = 2 if side == tuck else 0
        x = lx + ox
        if cut != "robe":
            c.rect(x, leg_top, x + 2, leg_bot - up, cloth(base, "dark"))
        sx0, sx1 = (x - 1, x + 3) if side == "L" else (x - 1, x + 3)
        c.rect(sx0, 44 - up, sx1, 45 - up, "wood_dark")
        c.hline(sx0, sx1, 44 - up, "wood_mid")
    # ---------------------------------------------------------------- torso
    t_top, t_bot = 13 + dy, 25 + dy
    for y in range(t_top, t_bot + 1):
        k = (y - t_top) / (t_bot - t_top)
        x0, x1 = (10, 21) if k < 0.45 else (11, 20)
        c.hline(x0, x1, y, cloth(base))
        c.px(x0, y, cloth(base, "light"))
        c.px(x1, y, cloth(base, "dark"))
        if k > 0.3:
            c.px(x1 - 1, y, cloth(base, "dark"))
    if cut == "robe":                                                  # skirt flares to the hem; feet peek below
        for y in range(t_bot + 1, 43):
            k = (y - t_bot) / (43 - t_bot)
            x0, x1 = 11 - int(k * 2.4), 20 + int(k * 2.4)
            c.hline(x0, x1, y, cloth(base))
            c.px(x0, y, cloth(base, "light"))
            c.hline(x1 - 1, x1, y, cloth(base, "dark"))
        c.hline(8, 23, 43, cloth(base, "dark"))
    elif cut == "tunic":
        for y in range(t_bot + 1, 30 + dy):                            # hip-length skirt of the tunic
            c.hline(10, 21, y, cloth(base))
            c.px(21, y, cloth(base, "dark"))
        c.hline(10, 21, 29 + dy, cloth(base, "dark"))
    if acc:
        if cut == "wrap":
            for i in range(11):
                c.hline(11 + i // 2, 12 + i // 2 + 1, t_top + i, cloth(acc))
        else:
            c.hline(14, 17, t_top, cloth(acc))                         # collar
            if cut == "tunic":
                c.hline(10, 21, t_bot - 1, cloth(acc))                 # belt
                c.hline(10, 21, t_bot, cloth(acc, "dark"))
    # ---------------------------------------------------------------- arms (swing against the legs when walking)
    for side, ax in (("L", 8), ("R", 22)):
        fwd = walking and side == ("R" if wide == "L" else "L")        # arm opposite the wide leg swings forward
        back = walking and not fwd
        top = 14 + dy
        bot = 25 + dy + (1 if fwd else 0) - (1 if back else 0)
        ox = (-1 if side == "L" else 1) if fwd else 0
        c.rect(ax + ox, top, ax + ox + 1, bot, cloth(base))
        c.vline(ax + ox + (0 if side == "L" else 1), top + 1, bot, cloth(base, "light" if side == "L" else "dark"))
        c.rect(ax + ox, bot + 1, ax + ox + 1, bot + 2, sk)
        c.hline(ax + ox, ax + ox + 1, bot + 2, sh)
    # ---------------------------------------------------------------- head
    hy = HEAD_TOP + dy
    ins = _inset(ch["head_shape"])
    for r in range(HEAD_ROWS):
        i = ins[r]
        c.hline(X0 + i, X1 - i, hy + r, sk)
        c.px(X1 - i, hy + r, sh)
        if 2 <= r <= 5:
            c.px(X0 + i, hy + r, sl)
    c.hline(X0 + ins[-1], X1 - ins[-1], hy + HEAD_ROWS - 1, sh)
    c.hline(14, 17, hy + HEAD_ROWS, sh)                                # neck: ONE row, so the collar row below stays visible
    ey = hy + 3
    eshape = ch["eyes"]
    for side, ex in (("L", 13), ("R", 17)):                            # two eyes with a 2px gap across the centre line
        out = -1 if side == "L" else 1                                  # which way is "outer corner"
        lash = (ex + out, ex + 1 + (1 if side == "R" else 0)) if side == "R" else (ex - 1, ex + 1)
        if eshape == "round":
            c.hline(lash[0], lash[1], ey, "ink")                       # upper lash line, 3px, ends at the outer corner
            c.rect(ex, ey + 1, ex + 1, ey + 2, "ink")                  # 2x2 iris
            c.px(ex, ey + 1, "bone")                                   # catch-light
            c.px(ex - 1 if side == "L" else ex + 2, ey + 1, "bone")    # white of the eye at the outer side
        elif eshape == "almond":
            c.hline(lash[0], lash[1], ey, "ink")
            c.rect(ex, ey + 1, ex + 1, ey + 1, "ink")
            c.px(ex - 1 if side == "L" else ex + 2, ey + 1, "bone")
            c.px(ex + 1 if side == "L" else ex, ey + 2, sh)
        else:
            c.hline(ex, ex + 1, ey, "ink")
            c.hline(ex, ex + 1, ey + 1, "ink")
            c.px(ex, ey + 1, "bone")
    for ex in (13, 17):
        wide = ch["brows"] == "thick"
        c.hline(ex - (1 if wide else 0), ex + 1, ey - 2, hair_main if hair_main != "hair_black" else h_light)
        if ch["brows"] == "straight":
            c.hline(ex, ex + 1, ey - 2, h_shade)
    ny = ey + 3
    if ch["nose"] == "long":
        c.vline(15, ey + 1, ny, sh)
    elif ch["nose"] == "broad":
        c.hline(14, 17, ny, sh)
    else:
        c.px(15, ny, sh)
        c.px(16, ny, sh)
    my = ny + 1
    mcol = "ink" if ch["facial_hair"] == "beard" else mouth_ink(ch)
    c.hline(15, 16, my, mcol)
    # ---------------------------------------------------------------- hair / hood / headwear
    style = "covered" if headwear == "hood" else ch["hair"]
    hy_ = hy                                                           # hair hangs from the head position
    if style in ("short", "long", "bun", "cropped"):
        rows = {"short": [(12, 19), (11, 20), (11, 20)], "long": [(12, 19), (11, 20), (11, 20)],
                "bun": [(12, 19), (11, 20)], "cropped": [(12, 19), (11, 20)]}[style]
        for i, (a, b) in enumerate(rows):
            y = hy_ - 2 + i
            c.hline(a, b, y, hair_main)
            if i == 0:
                c.hline(a, a + (b - a) // 2, y, h_light)
            c.px(b, y, h_shade)
        if style in ("short", "long"):
            for sx in (11, 20):
                c.vline(sx, hy_ + 1, hy_ + 2, hair_main)
            c.hline(13, 15, hy_ + 1, hair_main)                       # a fringe, swept off-centre
        if style == "bun":
            c.rect(14, hy_ - 5, 17, hy_ - 3, hair_main)
            c.hline(14, 15, hy_ - 5, h_light)
            c.px(17, hy_ - 3, h_shade)
        if style == "long":
            for y in range(hy_ + 1, 23 + dy):
                c.hline(9, 10, y, hair_main)
                c.hline(21, 22, y, h_shade)
            c.hline(9, 10, hy_ + 2, h_light)
    elif style == "covered":
        hood = acc if headwear != "hood" else base
        c.hline(12, 19, hy_ - 2, cloth(hood, "dark"))
        c.rect(10, hy_ - 1, 21, hy_ + 1, cloth(hood))
        for y in range(hy_ + 2, hy_ + HEAD_ROWS + 1):
            c.hline(10, 11, y, cloth(hood))
            c.hline(20, 21, y, cloth(hood, "dark"))
    if headwear == "headband":
        c.hline(X0, X1, hy_ + 1, cloth(acc))
        c.hline(X0, X1, hy_ + 2, cloth(acc, "dark"))
    elif headwear == "strawhat":
        c.hline(7, 24, hy_, "thatch_mid")
        c.hline(9, 22, hy_ + 1, "thatch_dark")
        c.rect(12, hy_ - 3, 19, hy_ - 1, "thatch_mid")
        c.hline(12, 19, hy_ - 1, "brass")
        c.hline(13, 15, hy_ - 3, "brass")
    elif headwear == "cap":
        c.rect(11, hy_ - 2, 20, hy_ + 1, cloth(base, "dark"))
        c.hline(11, 15, hy_ - 2, cloth(base))
        c.hline(9, 16, hy_ + 2, cloth(base, "dark"))                  # visor
    fh = ch["facial_hair"]
    if fh == "stubble":
        c.hline(X0 + 2, X1 - 2, hy + HEAD_ROWS - 2, sh)
        c.hline(X0 + 3, X1 - 3, hy + HEAD_ROWS - 1, sh)
    elif fh == "mustache":
        c.hline(13, 18, ny, hair_main)
        c.hline(13, 14, ny + 1, hair_main)
        c.hline(17, 18, ny + 1, hair_main)
    elif fh == "beard":
        c.hline(12, 19, my - 1, hair_main)
        c.hline(12, 19, my, hair_main)
        c.hline(13, 18, my + 1, hair_main)
        c.hline(14, 17, my + 2, h_shade)
        c.hline(15, 16, my, "ink")
    # ---------------------------------------------------------------- accessory
    accs = ch["accessory"]
    if accs == "necklace":
        c.hline(14, 17, t_top + 1, "brass")
        c.rect(15, t_top + 2, 16, t_top + 3, "pale_gold")
    elif accs == "earring":
        for ex in (10, 21):
            c.vline(ex, hy + 4, hy + 5, "brass")
    elif accs == "satchel":
        for i in range(11):
            c.hline(11 + i, 12 + i, t_top + i, "wood_mid")
        c.rect(21, t_bot - 3, 24, t_bot + 2, "wood_dark")
        c.hline(21, 24, t_bot - 3, "wood_light")
    elif accs == "scarf":
        c.rect(12, t_top, 19, t_top + 1, cloth(acc))
        c.rect(19, t_top + 2, 20, t_top + 5, cloth(acc, "dark"))
    c.outline_sel(dark_partner)
    # stepped oval drop shadow (after the outline so it stays soft)
    c.hline(9, 22, 46, "warm_charcoal")
    c.hline(11, 20, 47, "warm_charcoal")
    c.despeckle()
    return c
