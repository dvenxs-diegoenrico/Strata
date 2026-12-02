"""Layered surface maps (DATA, not art - exempt from the palette, like the normal maps).

`surface_sheet(sheet, cell)` returns an RGBA sheet with the exact UV layout of `sheet`, one cell at a time so nothing leaks
between sprites. The viewer multiplies/offsets the already-palette-locked colour with these before the 3D-LUT snap, which
gives painted detail without ever leaving the palette:

    R  brush / strata detail   128 = neutral. Horizontal strata bands + short directional brush strokes (seeded per cell,
                               so a rebuild is byte-identical). Apply as  lum += (R-128)/128 * uBrush.
    G  edge wear               255 on convex highlights and silhouette rims, 0 elsewhere. Chipped/dry-brushed edges.
    B  contact shadow / AO     255 = open. Darkens concave pixels and the last rows above a sprite's base (contact shadow).
    A  sprite alpha (so the map follows cut-outs)
"""
from __future__ import annotations

import math

from PIL import Image

from canvas import seeded_rng

NEUTRAL = 128


def _lum(p):
    return 0.299 * p[0] + 0.587 * p[1] + 0.114 * p[2]


def surface_cell(cell: Image.Image, key: str) -> Image.Image:
    w, h = cell.size
    px = cell.load()
    rng = seeded_rng("surface", key)
    phase, tilt = rng.random() * 6.283, rng.uniform(-0.25, 0.25)
    # directional brush strokes: short horizontal runs of +/- offset
    stroke = [[0] * w for _ in range(h)]
    for _ in range(max(6, w * h // 40)):
        x0, y0, ln, v = rng.randrange(w), rng.randrange(h), rng.randint(2, 5), rng.choice((-14, -8, 8, 14))
        for k in range(ln):
            xx, yy = x0 + k, y0 + int(round(tilt * k))
            if 0 <= xx < w and 0 <= yy < h:
                stroke[yy][xx] = v
    lums = [[_lum(px[x, y]) if px[x, y][3] else 0.0 for x in range(w)] for y in range(h)]
    opaque = [[px[x, y][3] > 0 for x in range(w)] for y in range(h)]
    rows = [y for y in range(h) if any(opaque[y])]
    base_y = max(rows) if rows else h - 1
    out = Image.new("RGBA", (w, h), (NEUTRAL, 0, 255, 0))
    o = out.load()
    for y in range(h):
        for x in range(w):
            if not opaque[y][x]:
                continue
            nb = [lums[yy][xx] for yy in range(max(0, y - 1), min(h, y + 2)) for xx in range(max(0, x - 1), min(w, x + 2))
                  if opaque[yy][xx] and (xx, yy) != (x, y)]
            avg = sum(nb) / len(nb) if nb else lums[y][x]
            rim = any(not (0 <= xx < w and 0 <= yy < h and opaque[yy][xx])
                      for xx, yy in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)))
            strata = 18 * math.sin(y * 0.95 + phase + 0.35 * math.sin(x * 0.4 + phase))
            r = max(0, min(255, int(NEUTRAL + strata + stroke[y][x])))
            g = 255 if (rim and len(nb) < 8) or lums[y][x] > avg + 12 else 0
            b = 255
            if lums[y][x] < avg - 12:
                b -= 70                                               # concave crease
            d = base_y - y
            if 0 <= d < 3 and len(rows) > 6:
                b -= (3 - d) * 30                                     # contact shadow above the base
            o[x, y] = (r, g, max(0, b), 255)
    return out


def surface_sheet(sheet: Image.Image, cell=24) -> Image.Image:
    cw, ch = (cell, cell) if isinstance(cell, int) else tuple(cell)
    out = Image.new("RGBA", sheet.size, (NEUTRAL, 0, 255, 0))
    cols = sheet.width // cw
    for cy in range(0, sheet.height, ch):
        for cx in range(0, sheet.width, cw):
            n = (cy // ch) * cols + cx // cw
            out.paste(surface_cell(sheet.crop((cx, cy, cx + cw, cy + ch)), f"{cw}x{ch}:{n}"), (cx, cy))
    return out
