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


def render_strip(kind: str, frames: int) -> Canvas:
    """Horizontal strip: `frames` frames of 24x24 side by side."""
    fn = KINDS[kind]
    strip = Canvas(FRAME * frames, FRAME)
    for f in range(frames):
        c = fn(f, frames)
        c.despeckle()
        strip.stamp(c, f * FRAME, 0)
    return strip
