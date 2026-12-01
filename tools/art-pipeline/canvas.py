"""Tiny palette-name canvas.

Pixels are stored as *palette colour names* (or None for transparent), never as raw RGB.
A name that is not in strata_core_v1.json cannot be resolved, so generated art is
palette-compliant by construction; pipeline.validate_* re-checks the written PNGs anyway.
"""
from __future__ import annotations

import hashlib
import random


def seeded_rng(*parts) -> random.Random:
    h = hashlib.sha256("|".join(str(p) for p in parts).encode()).hexdigest()
    return random.Random(int(h[:12], 16))


class Canvas:
    def __init__(self, w: int, h: int):
        self.w, self.h = w, h
        self.g = [[None] * w for _ in range(h)]

    # ---- basic drawing -------------------------------------------------
    def inside(self, x, y):
        return 0 <= x < self.w and 0 <= y < self.h

    def get(self, x, y):
        return self.g[y][x] if self.inside(x, y) else None

    def px(self, x, y, c):
        if self.inside(x, y):
            self.g[y][x] = c

    def rect(self, x0, y0, x1, y1, c):
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                self.px(x, y, c)

    def hline(self, x0, x1, y, c):
        self.rect(x0, y, x1, y, c)

    def vline(self, x, y0, y1, c):
        self.rect(x, y0, x, y1, c)

    def fill(self, c):
        self.rect(0, 0, self.w - 1, self.h - 1, c)

    def disc(self, cx, cy, r, c):
        for y in range(self.h):
            for x in range(self.w):
                if (x - cx) ** 2 + (y - cy) ** 2 <= r * r:
                    self.g[y][x] = c

    def ellipse(self, cx, cy, rx, ry, c):
        for y in range(self.h):
            for x in range(self.w):
                if ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 <= 1.0:
                    self.g[y][x] = c

    def stamp(self, other: "Canvas", ox=0, oy=0):
        for y in range(other.h):
            for x in range(other.w):
                if other.g[y][x] is not None:
                    self.px(ox + x, oy + y, other.g[y][x])

    # ---- pixel-art hygiene ---------------------------------------------
    def outline(self, c, skip_bottom_edge=False):
        """Selective silhouette outline: only transparent pixels touching the art."""
        add = []
        for y in range(self.h):
            for x in range(self.w):
                if self.g[y][x] is not None:
                    continue
                for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    nx, ny = x + dx, y + dy
                    if self.inside(nx, ny) and self.g[ny][nx] is not None and self.g[ny][nx] != c:
                        add.append((x, y))
                        break
        for x, y in add:
            self.g[y][x] = c

    def outline_sel(self, partner):
        """Selective outline (sel-out). `partner(name)` returns the darker partner colour of a material.

        Outline pixels on the lit side (top/left of the art) take a dark tint of the material they hug;
        pixels on the shadow side (bottom/right) stay ink. This keeps silhouettes crisp without a
        heavy uniform black ring.
        """
        add = []
        for y in range(self.h):
            for x in range(self.w):
                if self.g[y][x] is not None:
                    continue
                lit, shade = [], False
                for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    nx, ny = x + dx, y + dy
                    if not self.inside(nx, ny) or self.g[ny][nx] is None:
                        continue
                    if dx == 1 or dy == 1:       # art lies east/south of us -> we are on the lit edge
                        lit.append(self.g[ny][nx])
                    else:
                        shade = True
                if shade:
                    add.append((x, y, "ink"))
                elif lit:
                    add.append((x, y, partner(lit[0])))
        for x, y, c in add:
            self.g[y][x] = c

    def despeckle(self, max_iter=6):
        """Remove opaque 2x2 checkerboards (a b / b a), i.e. noisy dithering.

        The bottom-right pixel is recoloured to its right neighbour's colour. Repeated
        until stable, so the result is guaranteed checkerboard-free.
        """
        for _ in range(max_iter):
            changed = False
            for y in range(self.h - 1):
                for x in range(self.w - 1):
                    a, b = self.g[y][x], self.g[y][x + 1]
                    c, d = self.g[y + 1][x], self.g[y + 1][x + 1]
                    if None in (a, b, c, d):
                        continue
                    if a == d and b == c and a != b:
                        self.g[y + 1][x + 1] = c
                        changed = True
            if not changed:
                return

    def merge_isolated(self):
        """Absorb single stray pixels (all 4 neighbours opaque and different) into the left neighbour."""
        for y in range(1, self.h - 1):
            for x in range(1, self.w - 1):
                v = self.g[y][x]
                nb = (self.g[y][x - 1], self.g[y][x + 1], self.g[y - 1][x], self.g[y + 1][x])
                if v is not None and None not in nb and all(o != v for o in nb):
                    self.g[y][x] = nb[0]

    def used(self):
        return sorted({n for row in self.g for n in row if n is not None})


def checkerboard_count(rows) -> int:
    """rows: 2D list of hashable colours (None = transparent). Opaque 2x2 a/b/b/a blocks."""
    h, w = len(rows), len(rows[0])
    n = 0
    for y in range(h - 1):
        for x in range(w - 1):
            a, b, c, d = rows[y][x], rows[y][x + 1], rows[y + 1][x], rows[y + 1][x + 1]
            if None in (a, b, c, d):
                continue
            if a == d and b == c and a != b:
                n += 1
    return n


def isolated_count(rows) -> int:
    """Opaque pixels whose four orthogonal neighbours are all opaque and all different."""
    h, w = len(rows), len(rows[0])
    n = 0
    for y in range(1, h - 1):
        for x in range(1, w - 1):
            v = rows[y][x]
            if v is None:
                continue
            nb = (rows[y][x - 1], rows[y][x + 1], rows[y - 1][x], rows[y + 1][x])
            if None not in nb and all(o != v for o in nb):
                n += 1
    return n
