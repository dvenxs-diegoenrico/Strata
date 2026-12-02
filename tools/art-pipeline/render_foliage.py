"""T5 foliage: leaf-clump cutouts for painterly 3D canopies.

The viewer builds each tree from 20-60 camera-facing cards that carry one of these clumps. They are 24x24, fully
transparent outside the leaves (alpha cutout, no blending), palette colours only, no dithering. Inside a clump the
leaves are lit from the top-left in SEVEN stepped greens so a canopy of clumps reads as painted light:

    leaf_dark < leaf_mid < grass_dark < leaf_light < forest < grass_light < grass_hi        (+ rare BRASS glints)

The cards are lit by the canopy's sphere normal in the viewer; this texture only supplies the clump's own leafy
structure, so it is deliberately mid-toned with its shading *relative* to the clump.
"""
from __future__ import annotations

import math

from canvas import Canvas, seeded_rng

T = 24
RAMP = ["leaf_dark", "leaf_mid", "grass_dark", "leaf_light", "forest", "grass_light", "grass_hi"]   # dark -> light
GLINT = "brass"

# (centre x, centre y, radius) of the leaf blobs that make up each clump silhouette
CLUMPS = {
    "a": [(12, 12, 7.5), (7, 10, 5.0), (17, 10, 5.0), (9, 17, 5.2), (15, 17, 5.2), (12, 6, 4.2)],              # round
    "b": [(12, 13, 6.0), (6, 12, 5.0), (18, 12, 5.0), (3, 14, 3.0), (21, 14, 3.0), (9, 8, 4.0), (15, 8, 4.0)],  # wide, flat
    "c": [(10, 9, 6.0), (15, 12, 5.6), (8, 15, 5.0), (14, 18, 4.8), (19, 16, 3.8), (5, 11, 3.6)],              # drooping
}


def _tone(g, spread):
    """Ramp index from a light value g in [-1, 1] (1 = facing the top-left light)."""
    return max(0, min(len(RAMP) - 1, 3 + int(round(g * spread))))


def render_leaf_clump(variant: str) -> Canvas:
    rng = seeded_rng("leaf-clump", variant)
    blobs = [(x, y, r * 1.2) for (x, y, r) in CLUMPS[variant]]      # fat blobs: a canopy card should be mostly leaf
    c = Canvas(T, T)
    xs = [b[0] for b in blobs]
    ys = [b[1] for b in blobs]
    mx, my = sum(xs) / len(xs), sum(ys) / len(ys)
    span = max(max(xs) - min(xs), max(ys) - min(ys)) / 2 + 4
    # back to front: bottom-right blobs first, so top-left blobs overlap them and each blob's own shadow crescent
    # separates it from the leaves behind (the "painted clump" look)
    for (cx, cy, r) in sorted(blobs, key=lambda b: -(b[0] + b[1])):
        g = max(-1.0, min(1.0, ((mx - cx) + (my - cy)) / span))              # this blob's place in the clump's light
        mid = _tone(g, 1.6)
        lo, hi = max(0, mid - 2), min(len(RAMP) - 1, mid + 2)
        c.disc(cx, cy, r, RAMP[mid])
        c.disc(cx - r * 0.30, cy - r * 0.30, r * 0.62, RAMP[min(len(RAMP) - 1, mid + 1)])
        c.disc(cx - r * 0.38, cy - r * 0.38, r * 0.34, RAMP[hi])
        for y in range(T):
            for x in range(T):
                if (x - cx) ** 2 + (y - cy) ** 2 <= r * r and (x - cx) + (y - cy) >= r * 0.80:
                    c.px(x, y, RAMP[lo])                                      # shadow crescent, bottom-right
    # leaf-edge notches and inner gaps: 2x2 transparent bites (never single pixels), so the silhouette is leafy
    pts = [(x, y) for y in range(T) for x in range(T) if c.g[y][x] is not None]
    edge = [(x, y) for (x, y) in pts if any(not c.inside(x + dx, y + dy) or c.g[y + dy][x + dx] is None
                                              for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)))]
    rng.shuffle(edge)
    bites = 0
    taken = set()
    for (x, y) in edge:
        if bites >= 9:
            break
        if any((x + i, y + j) in taken for i in range(-3, 4) for j in range(-3, 4)):
            continue
        c.rect(x, y, x + 1, y + 1, None)
        taken |= {(x + i, y + j) for i in range(2) for j in range(2)}
        bites += 1
    inner = [(x, y) for (x, y) in pts if all(0 <= x + dx < T and 0 <= y + dy < T and c.g[y + dy][x + dx] is not None
                                             for dx in (-3, 3) for dy in (-3, 3))]
    rng.shuffle(inner)
    holes = 0
    for (x, y) in inner:
        if holes >= 3:
            break
        if any((x + i, y + j) in taken for i in range(-4, 5) for j in range(-4, 5)):
            continue
        c.rect(x, y, x + 1, y + 1, None)
        taken |= {(x + i, y + j) for i in range(2) for j in range(2)}
        holes += 1
    # a couple of BRASS glints (2px) on the lit cap, as in the sunlit canopy of the target
    top = sorted([p for p in pts if c.g[p[1]][p[0]] is not None], key=lambda p: p[0] + p[1])[:14]
    rng.shuffle(top)
    for (x, y) in top[:2]:
        if c.inside(x + 1, y) and c.g[y][x + 1] is not None and c.g[y][x] is not None:
            c.hline(x, x + 1, y, GLINT)
    c.merge_isolated()
    c.despeckle()
    return c
