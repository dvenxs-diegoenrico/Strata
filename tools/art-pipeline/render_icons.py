"""§13 Simulation icon & symbol set: 16x16 badges that read on both PARCHMENT and INK panels.

Construction: a light-filled badge (circle = profession, rounded square = need/emotion, octagon = overlay,
so category is carried by SHAPE, not colour) holding a dark ink glyph with one accent colour.
  * on INK the light fill carries the silhouette; on PARCHMENT the dark outline + glyph do.
  * selective outline: lit edges (top/left) warm_charcoal, shadow edges (bottom/right) ink.
"""
from __future__ import annotations

from canvas import Canvas

S = 16


def _in_shape(shape, x, y):
    if shape == "circle":
        return (x - 7.5) ** 2 + (y - 7.5) ** 2 <= 6.5 ** 2
    if not (1 <= x <= 14 and 1 <= y <= 14):
        return False
    if shape == "banner":                                   # era emblems (a pennant with a notched foot): category by shape
        return not (y >= 13 and abs(x - 7.5) <= (y - 12) * 1.5 + 0.5 - (0 if y == 14 else 1))
    cut = {"square": 1, "octagon": 3}[shape]
    return min(x - 1, 14 - x) + min(y - 1, 14 - y) >= cut


def icon_partner(name):
    return "warm_charcoal"       # lit-side outline colour (shadow side is always ink)


def render_icon(rec, spec):
    grp = spec["groups"][rec["group"]]
    fill = grp["fill"]
    shade = spec["shade_of_fill"][fill]
    legend = spec["legend"]
    c = Canvas(S, S)
    mask = {(x, y) for y in range(S) for x in range(S) if _in_shape(grp["shape"], x, y)}
    for (x, y) in mask:
        c.px(x, y, fill)
    for (x, y) in mask:                                   # bevel: bottom/right inner rim in the shade colour
        if (x + 1, y) not in mask or (x, y + 1) not in mask:
            c.px(x, y, shade)
    gx, gy = spec["glyph_origin"]
    for j, row in enumerate(rec["glyph"]):
        for i, ch in enumerate(row):
            if ch != ".":
                c.px(gx + i, gy + j, legend[ch])
    c.outline_sel(icon_partner)
    c.despeckle()
    return c
