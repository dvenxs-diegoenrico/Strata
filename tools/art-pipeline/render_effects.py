"""T7 flipbook effects: palette-locked, opaque-cluster loops for billboards in the 3D viewer.

Each effect is ONE asset: a horizontal strip of N frames (4-6), every frame 24x24, anchored bottom-centre. No alpha
blending anywhere: "thin" or "faint" is made by hollowing and breaking up clusters, never by transparency. Every loop is
seamless (last frame -> first frame), so the viewer can step through it forever on its stepped clock.

    chimney-smoke   6 frames   puffs are born at the bottom, rise, grow, lighten and hollow out at the top
    lantern-flicker 4 frames   flame tall / lean / wide / tall-and-thin
    splash          5 frames   a ring spreads and breaks up, droplets arc
    ashfall         6 frames   ash flecks fall 4px per frame (24px / 6 = exact wrap) and sway
"""
from __future__ import annotations

import math

from canvas import Canvas
from render_tiles import _lit_disc

FRAME = 24


def _smoke(f, n):
    c = Canvas(FRAME, FRAME)
    ages = sorted([((f + 2 * k) % n, k) for k in range(3)], reverse=True)       # oldest (highest) first, youngest on top
    for age, k in ages:
        y = 20 - 3.2 * age
        x = 12 + (1.6 if k % 2 else -1.2) * (age / (n - 1)) * 2
        r = 1.9 + 0.5 * age
        mid, lo, hi = (("dust", "rock_mid", "aged_paper"), ("aged_paper", "dust", "parchment"),
                       ("parchment", "aged_paper", "bone"))[min(2, age // 2)]
        _lit_disc(c, x, y, r, mid, lo, hi)
        if age == n - 1:                                     # the oldest puff thins out: hollow, never transparent-blended
            for yy in range(FRAME):
                for xx in range(FRAME):
                    if (xx - x) ** 2 + (yy - y) ** 2 <= (r - 1.9) ** 2:
                        c.g[yy][xx] = None
    return c


def _flicker(f, n):
    c = Canvas(FRAME, FRAME)
    w, h, lean = [(3, 6, 0), (3, 5, 1), (4, 5, 0), (2, 7, -1)][f % 4]
    x0, base = 12 - w // 2 + lean, 21
    c.rect(x0, base - h + 1, x0 + w - 1, base, "lava_hot")
    c.rect(x0 + 1, base - h + 2, x0 + w - 2, base, "pale_gold")
    c.rect(x0 + w // 2, base - h, x0 + w // 2, base - h, "lava_hot")
    c.hline(x0 - 1, x0 + w, base, "lava_hot")
    c.hline(x0 - 2, x0 + w + 1, base + 1, "brass")             # the glow pooling on the lamp cap
    return c


def _splash(f, n):
    c = Canvas(FRAME, FRAME)
    rx, ry = [(2, 1), (4, 2), (6, 3), (8, 3.4), (9, 3.6)][f % 5]
    up = [0, 2, 4, 3, 1][f % 5]
    cy = 19
    gaps = {3: [(0.5, 1.0), (3.6, 4.2)], 4: [(0.2, 1.2), (2.0, 2.6), (3.4, 4.4), (5.3, 5.9)]}.get(f, [])
    for y in range(FRAME):
        for x in range(FRAME):
            v = ((x - 12) / rx) ** 2 + ((y - cy) / ry) ** 2
            if 0.55 <= v <= 1.2:
                a = math.atan2(y - cy, x - 12) % (2 * math.pi)
                if any(lo <= a <= hi for lo, hi in gaps):
                    continue
                c.px(x, y, "bone" if y <= cy else "water_foam")
    if f in (1, 2, 3):
        for dx in (-1, 1):
            xx = 12 + dx * max(1, int(rx) - 1)
            c.vline(xx, cy - up - 1, cy - up, "bone")
    return c


FLECKS = [  # x0, y0, w, h, colour
    (2, 1, 2, 2, "ash_mid"), (7, 9, 3, 2, "dust"), (11, 4, 2, 2, "ash_dark"), (15, 14, 2, 2, "ash_mid"),
    (19, 7, 3, 2, "rock_mid"), (4, 17, 2, 2, "ash_dark"), (9, 21, 2, 2, "dust"), (17, 20, 3, 2, "ash_mid"),
    (21, 12, 2, 2, "ash_dark"),
]


def _ashfall(f, n):
    c = Canvas(FRAME, FRAME)
    for i, (x0, y0, w, h, col) in enumerate(FLECKS):
        y = (y0 + 4 * f) % FRAME
        x = x0 + int(round(1.5 * math.sin(2 * math.pi * (f / n + i * 0.37))))
        c.rect(x, y, x + w - 1, y + h - 1, col)
        if w == 3:
            c.px(x, y, "rock_light")                           # catch-light on the lit corner
    ey = (6 + 4 * f) % FRAME                                  # one glowing ember that falls with the ash
    c.rect(13, ey, 14, ey, "lava_hot")
    return c


KINDS = {"chimney-smoke": _smoke, "lantern-flicker": _flicker, "splash": _splash, "ashfall": _ashfall}


# ------------------------------------------------------------------ Strata Expansion FX (water, weather, status)
def _wrap_px(c, x, y, col):
    c.px(x % FRAME, y % FRAME, col)


def _ripple(f, n):
    """Two turquoise rings spread and break up. Pure function of f % n, so the loop closes."""
    f %= n
    c = Canvas(FRAME, FRAME)
    for off in (0, 3):
        age = (f + off) % n
        rx, ry = 2.5 + 2.1 * age, 1.0 + 0.8 * age
        gaps = [(0.4, 1.3), (3.3, 4.2)] if age >= n - 2 else []
        for y in range(FRAME):
            for x in range(FRAME):
                v = ((x - 12) / rx) ** 2 + ((y - 15) / ry) ** 2
                if 0.62 <= v <= 1.15:
                    a = math.atan2(y - 15, x - 12) % (2 * math.pi)
                    if any(lo <= a <= hi for lo, hi in gaps):
                        continue
                    c.px(x, y, "water_foam" if y <= 15 else "water_shallow")
    return c


CAUSTIC_DASHES = [(1, 3, 3), (9, 2, 2), (15, 5, 3), (5, 8, 2), (12, 10, 3), (19, 9, 2), (2, 14, 3), (9, 16, 3),
                  (17, 15, 2), (21, 19, 3), (6, 21, 2), (13, 22, 3)]


def _caustics(f, n):
    """Light-net shimmer on shallow water: short dashes slide 6px/frame (24/4 = exact wrap), brightest at the core."""
    f %= n
    c = Canvas(FRAME, FRAME)
    for i, (x0, y0, w) in enumerate(CAUSTIC_DASHES):
        dx = 6 * f if i % 2 == 0 else -6 * f
        for k in range(w):
            _wrap_px(c, x0 + dx + k, y0, "water_foam" if k == w // 2 else "water_shallow")
        _wrap_px(c, x0 + dx + 1, y0 + 1, "water_shallow")
    return c


FOG_WISPS = [(2, 7, 9), (11, 15, 8)]          # x0, y, length


def _fog(f, n):
    """Low horizontal wisps drift 4px/frame (24/6 = exact wrap). Three rows each: bone crest, parchment, dust belly."""
    f %= n
    c = Canvas(FRAME, FRAME)
    for i, (x0, y, ln) in enumerate(FOG_WISPS):
        dx = 4 * f * (1 if i == 0 else 1)
        for row, (inset, col) in enumerate(((3, "bone"), (1, "parchment"), (2, "dust"))):
            for k in range(inset, ln - inset):
                _wrap_px(c, x0 + dx + k, y + row, col)
    return c


RAIN = [(2, 1), (6, 12), (10, 5), (14, 17), (18, 9), (21, 20), (4, 19), (16, 2)]   # x, y0


def _rain(f, n):
    """Vertical streaks fall 6px/frame (24/4 = exact wrap). Streak = 3px, bright head."""
    f %= n
    c = Canvas(FRAME, FRAME)
    for x, y0 in RAIN:
        y = y0 + 6 * f
        _wrap_px(c, x, y, "bone")
        _wrap_px(c, x, y - 1, "water_shallow")
        _wrap_px(c, x, y - 2, "water_shallow")
    return c


Z_GLYPH = ("xxx", "..x", ".x.", "x..", "xxx")


def _z(c, x0, y0, col, size):
    rows = Z_GLYPH if size == 5 else ("xx", ".x", "xx") if size == 3 else ("x",)
    for dy, row in enumerate(rows):
        for dx, ch in enumerate(row):
            if ch == "x":
                c.px(x0 + dx, y0 + dy, col)


def _sleep(f, n):
    """Status: 'z z' rises above a sleeper, the big z fading to a small one as it climbs."""
    f %= n
    c = Canvas(FRAME, FRAME)
    for k, (size, x0) in enumerate(((3, 9), (5, 13))):
        age = (f + 2 * k) % n
        y = 20 - 4 * age
        sz = (3, 3, 5, 5)[age] if size == 5 else 3
        _z(c, x0 + (age % 2), y - 4 if sz == 5 else y - 2, "bone" if age < 3 else "water_foam", sz)
        if sz == 5:                                         # one-pixel shade on the lower-left stroke
            c.px(x0 + (age % 2), y, "muted_blue")
    return c


def _sick(f, n):
    """Status: three sour-green droplets orbit the head, the whole cluster bobbing one pixel."""
    f %= n
    c = Canvas(FRAME, FRAME)
    for k in range(3):
        a = 2 * math.pi * (f / n + k / 3)
        x, y = 12 + 7 * math.cos(a), 12 + 3 * math.sin(a) + (1 if f % 2 else 0)
        c.rect(int(round(x)) - 1, int(round(y)) - 1, int(round(x)), int(round(y)), "grass_light")
        c.px(int(round(x)) - 1, int(round(y)) - 1, "grass_hi")
        c.px(int(round(x)), int(round(y)), "leaf_mid")
    return c


SPARKS = [(6, 14, 0), (17, 9, 1), (12, 18, 2)]            # x, y, phase


def _spark(f, n):
    """Status: three pale-gold sparkles pulse out of sync (arm length 0-2)."""
    f %= n
    c = Canvas(FRAME, FRAME)
    for x, y, ph in SPARKS:
        arm = (0, 1, 2, 1)[(f + ph) % 4]
        c.px(x, y, "pale_gold")
        for d in range(1, arm + 1):
            col = "pale_gold" if d == 1 else "brass"
            c.px(x - d, y, col); c.px(x + d, y, col); c.px(x, y - d, col); c.px(x, y + d, col)
    return c


def _anger(f, n):
    """Status: the four-armed anger vein pulses (arms 2-4 px) in hot lava over a dark core."""
    f %= n
    c = Canvas(FRAME, FRAME)
    a = (2, 3, 4, 3)[f]
    cx, cy = 12, 12
    for sx, sy in ((-1, -1), (1, -1), (-1, 1), (1, 1)):
        for d in range(1, a + 1):
            c.px(cx + sx * d * 2 - (1 if sx < 0 else 0), cy + sy * d, "lava_hot" if d < a else "lava_dark")
            c.px(cx + sx * d * 2 - (1 if sx < 0 else 0) + sx, cy + sy * d, "lava_hot" if d < a else "lava_dark")
    c.rect(11, 11, 12, 12, "lava_dark")
    return c


KINDS.update({"water-ripple": _ripple, "caustics": _caustics, "fog-wisp": _fog, "rain-streak": _rain,
              "status-sleep": _sleep, "status-sick": _sick, "status-spark": _spark, "status-anger": _anger})


def render_strip(kind: str, frames: int) -> Canvas:
    """Horizontal strip: `frames` frames of 24x24 side by side."""
    fn = KINDS[kind]
    strip = Canvas(FRAME * frames, FRAME)
    for f in range(frames):
        c = fn(f, frames)
        c.despeckle()
        strip.stamp(c, f * FRAME, 0)
    return strip
