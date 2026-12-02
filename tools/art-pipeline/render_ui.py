"""§19 editorial UI frames + narrative stamps (historical-atlas / archive aesthetic).

Palette is the Art Bible UI set: INK, SOFT BLACK, WARM CHARCOAL, PARCHMENT, AGED PAPER, BRASS (+ PALE GOLD,
MUTED BLUE, TERRACOTTA, BERRY accents). Dark panels carry brass/pale-gold trim; light panels (ledgers, cards,
newspaper) carry ink rules. Everything is 9-slice friendly: 8px corners, 16px edges that repeat every 4px.
"""
from __future__ import annotations

import math

from canvas import Canvas, seeded_rng
from shading import dark_partner


def _rr(c, x0, y0, x1, y1, col):
    """Filled rect with its four corner pixels removed (restrained 1px corner radius)."""
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            if x in (x0, x1) and y in (y0, y1):
                continue
            c.px(x, y, col)


def _perimeter(c, x0, y0, x1, y1, col, dash=None, sides="tblr"):
    on, off = dash if dash else (1, 0)
    for x in range(x0, x1 + 1):
        if (x % (on + off)) < on:
            if "t" in sides:
                c.px(x, y0, col if isinstance(col, str) else col["t"])
            if "b" in sides:
                c.px(x, y1, col if isinstance(col, str) else col["b"])
    for y in range(y0, y1 + 1):
        if (y % (on + off)) < on:
            if "l" in sides:
                c.px(x0, y, col if isinstance(col, str) else col["l"])
            if "r" in sides:
                c.px(x1, y, col if isinstance(col, str) else col["r"])


# ------------------------------------------------------------------ 9-slice panel frame (32x32)
def render_frame(p):
    c = Canvas(32, 32)
    _rr(c, 0, 0, 31, 31, p["line"])
    _rr(c, 1, 1, 30, 30, p["bg"])
    _perimeter(c, 1, 1, 30, 30, p["bevel"])                      # paper / slate bevel just inside the edge
    style, inner = p["inner_style"], p["inner"]
    if style == "single":
        _perimeter(c, 3, 3, 28, 28, inner)
    elif style == "double":
        _perimeter(c, 3, 3, 28, 28, inner)
        _perimeter(c, 5, 5, 26, 26, inner)
    elif style == "thick":
        _perimeter(c, 2, 2, 29, 29, inner)
        _perimeter(c, 3, 3, 28, 28, inner)
    elif style == "split":                                       # A/B: cool top-left, warm bottom-right, dashed
        cols = {"t": "muted_blue", "l": "muted_blue", "b": "terracotta", "r": "terracotta"}
        _perimeter(c, 3, 3, 28, 28, cols, dash=(3, 1))
    d, dc = p["deco"], p["deco_color"]
    mid = range(10, 23, 4)                                       # 10,14,18,22: inside the stretchable 16px edge
    if d == "ticks":                                             # map graticule ticks
        for v in mid:
            c.vline(v, 5, 6, dc)
            c.vline(v, 25, 26, dc)
            c.hline(5, 6, v, dc)
            c.hline(25, 26, v, dc)
    elif d == "rungs":                                           # career ladder rungs on both sides
        for v in mid:
            c.hline(3, 7, v, dc)
            c.hline(24, 28, v, dc)
    elif d == "dots":                                            # causal nodes at edge midpoints
        for (x, y) in ((15, 3), (15, 27), (3, 15), (27, 15)):
            c.rect(x, y, x + 1, y + 1, dc)
            c.rect(x, y, x, y, "bone")
    elif d == "margin":                                          # ledger margin rule
        c.vline(7, 2, 29, dc)
    elif d == "rules":                                           # newspaper column rules
        for v in (10, 18):                                       # inside the edge strips only (centre tiles stay clean)
            c.vline(v, 5, 6, dc)
            c.vline(v, 25, 26, dc)
            c.hline(5, 6, v, dc)
            c.hline(25, 26, v, dc)
    if p.get("accent") and style != "split":                     # corner studs
        for (x, y) in ((3, 3), (27, 3), (3, 27), (27, 27)):
            c.rect(x, y, x + 1, y + 1, p["accent"])
    elif style == "split":
        c.rect(3, 3, 4, 4, "pale_gold")
        c.rect(27, 27, 28, 28, "pale_gold")
    c.despeckle()
    return c


# ------------------------------------------------------------------ header (96x16, 3-slice [16,16])
def render_header(p, emblems):
    c = Canvas(96, 16)
    _rr(c, 0, 0, 95, 15, p["line"])
    _rr(c, 1, 1, 94, 14, p["header_bg"])
    c.hline(3, 92, 2, p["bevel"])
    c.hline(3, 92, 12, p["inner"])                               # title underline
    if p["mode"] == "dark":
        c.hline(3, 92, 13, "ink")
    em = emblems[p["emblem"]]
    for j, row in enumerate(em):
        for i, ch in enumerate(row):
            if ch == "X":
                c.px(4 + i, 3 + j, p["emblem_color"])
            elif ch == "a":
                c.px(4 + i, 3 + j, "terracotta")
    c.hline(82, 85, 7, p["inner"])                               # right cap: rule + diamond
    for yy, w in ((5, 1), (6, 3), (7, 5), (8, 3), (9, 1)):
        c.hline(88 - w // 2, 88 + w // 2, yy, p["accent"])
    c.despeckle()
    return c


# ------------------------------------------------------------------ corner ornament (16x16, top-left)
def render_corner(p):
    c = Canvas(16, 16)
    k, inner, acc = p["corner"], p["inner"], p["accent"]
    if k == "rivet":                                             # world overlay: engineered rivet + short arms
        c.hline(0, 11, 0, inner)
        c.vline(0, 0, 11, inner)
        c.rect(2, 2, 4, 4, acc)
        c.px(2, 2, "bone")
    elif k == "cap":                                             # ledger: brass corner cap with ink hypotenuse
        for y in range(10):
            for x in range(10):
                if x + y <= 7:
                    c.px(x, y, "brass")
                elif x + y == 8:
                    c.px(x, y, "ink")
        c.rect(2, 2, 3, 3, "pale_gold")
    elif k == "bracket":                                         # career ladder: stepped bracket
        c.hline(0, 12, 0, inner)
        c.hline(0, 12, 1, inner)
        c.vline(0, 0, 12, inner)
        c.vline(1, 0, 12, inner)
        c.hline(9, 12, 2, inner)
        c.vline(2, 9, 12, inner)
        c.rect(3, 3, 5, 5, acc)
    elif k == "fleuron":                                         # decision card: diamond fleuron
        for dy, w in ((0, 1), (1, 3), (2, 5), (3, 3), (4, 1)):
            c.hline(5 - (w // 2), 5 + (w // 2), 2 + dy, acc)
        c.px(5, 4, "ink")
        c.hline(0, 2, 4, inner)
        c.vline(4, 0, 2, inner)
        c.hline(8, 14, 4, inner)
        c.vline(4, 8, 14, inner)
    elif k == "node":                                            # chronicle: node + link stem
        c.disc(3, 3, 2.3, inner)
        c.px(3, 3, "bone")
        c.hline(6, 13, 3, inner)
        c.vline(3, 6, 13, inner)
        c.rect(13, 2, 14, 4, inner)
        c.rect(2, 13, 4, 14, inner)
    elif k == "plain":                                           # newspaper: double rule corner
        c.hline(0, 12, 0, "ink")
        c.hline(0, 12, 2, "ink")
        c.vline(0, 0, 12, "ink")
        c.vline(2, 0, 12, "ink")
    elif k == "ab":                                              # lab: two-tone arms
        c.hline(0, 12, 0, "muted_blue")
        c.hline(0, 12, 1, "muted_blue")
        c.vline(0, 0, 12, "terracotta")
        c.vline(1, 0, 12, "terracotta")
        c.rect(3, 3, 5, 5, "pale_gold")
    if k != "plain":                                             # ink rules need no extra outline (it would double them)
        c.outline_sel(dark_partner)
    c.despeckle()
    return c


# ------------------------------------------------------------------ narrative stamps, seals, dividers
def render_stamp(rec):
    kind = rec["kind"]
    rng = seeded_rng("stamp", rec["name"])
    if kind == "wax":
        c = Canvas(24, 24)
        cx = cy = 11.5
        ph1, ph2 = rng.random() * 6.28, rng.random() * 6.28
        for y in range(24):
            for x in range(24):
                dx, dy = x - cx, y - cy
                a = math.atan2(dy, dx)
                r = 9.4 + 1.1 * math.sin(7 * a + ph1) + 0.6 * math.sin(3 * a + ph2)
                d = math.hypot(dx, dy)
                if d <= r:
                    col = "terracotta"
                    if dx + dy < -5 and d > r - 4:
                        col = "roof_light"
                    elif dx + dy > 6 and d > r - 4:
                        col = "roof_dark"
                    c.px(x, y, col)
        for y in range(24):
            for x in range(24):
                d = math.hypot(x - cx, y - cy)
                if 6.0 <= d <= 7.2:
                    c.px(x, y, "roof_dark")
        for (dx, dy) in ((0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (2, 0), (-2, 0), (0, 2), (0, -2), (1, 1), (-1, -1)):
            c.px(11 + dx, 11 + dy, "roof_dark" if abs(dx) + abs(dy) < 3 else "roof_light")
        c.px(11, 11, "roof_light")
        c.outline_sel(dark_partner)
        c.despeckle()
        return c
    if kind == "ink_stamp":
        c = Canvas(24, 24)
        cx = cy = 11.5
        gaps = ((0.35, 0.85), (3.5, 3.95))                      # worn arcs, never single-pixel noise
        for y in range(24):
            for x in range(24):
                dx, dy = x - cx, y - cy
                d, a = math.hypot(dx, dy), math.atan2(dy, dx) % 6.2832
                if any(lo <= a <= hi for lo, hi in gaps):
                    continue
                if 9.2 <= d <= 11.0 or 7.0 <= d <= 7.9:
                    c.px(x, y, "berry")
        for y in range(24):
            for x in range(24):
                if abs(x - cx) + abs(y - cy) <= 4.6 and abs(x - cx) + abs(y - cy) >= 2.6:
                    c.px(x, y, "berry")
        c.rect(11, 11, 12, 12, "cloth_berry_dark")
        c.despeckle()
        return c
    if kind == "divider_ledger":                                 # ink rule + brass diamond: for light ledgers
        c = Canvas(64, 8)
        c.hline(3, 28, 3, "ink")
        c.hline(36, 60, 3, "ink")
        c.hline(3, 28, 4, "aged_paper")                         # paper-shadow under the rule
        c.hline(36, 60, 4, "aged_paper")
        c.rect(0, 1, 1, 6, "ink")                                # end caps
        c.rect(62, 1, 63, 6, "ink")
        for yy, w in ((0, 1), (1, 3), (2, 5), (3, 7), (4, 5), (5, 3), (6, 1)):      # ink-bordered diamond
            c.hline(32 - w // 2, 32 + w // 2, yy, "ink")
        for yy, w in ((1, 1), (2, 3), (3, 5), (4, 3), (5, 1)):
            c.hline(32 - w // 2, 32 + w // 2, yy, "brass")
        c.px(31, 2, "pale_gold")
        for tx in (12, 20, 44, 52):                             # marginalia tick marks
            c.vline(tx, 1, 2, "ink")
            c.vline(tx, 5, 6, "ink")
        c.despeckle()
        return c
    if kind == "divider_chronicle":                              # nodes + causal arrows: for dark panels
        c = Canvas(64, 8)
        c.hline(7, 56, 3, "dust")
        c.hline(7, 56, 4, "warm_charcoal")
        for nx in (4, 32, 59):
            c.rect(nx - 2, 1, nx + 2, 6, "muted_blue")
            c.rect(nx - 1, 0, nx + 1, 7, "muted_blue")
            c.rect(nx - 1, 3, nx, 4, "pale_gold")
        for ax in (18, 46):                                      # arrowheads point right (cause -> effect)
            for dy, off in ((0, 0), (1, 1), (2, 2), (3, 3), (4, 2), (5, 1), (6, 0)):
                c.hline(ax, ax + off, 1 + dy, "pale_gold")
        c.despeckle()
        return c
    raise ValueError(kind)
