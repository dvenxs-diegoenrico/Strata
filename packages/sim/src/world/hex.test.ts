import fc from 'fast-check';
import { describe, expect, it } from 'vitest';
import { hexDistance, hexNeighbors, hexWithin } from './hex';

const W = 20;
const H = 16;
const cell = fc.integer({ min: 0, max: W * H - 1 });

describe('hex grid (odd-r offset)', () => {
  it('distance is a metric', () => {
    fc.assert(
      fc.property(cell, cell, cell, (a, b, c) => {
        expect(hexDistance(a, a, W)).toBe(0);
        expect(hexDistance(a, b, W)).toBe(hexDistance(b, a, W));
        expect(hexDistance(a, c, W)).toBeLessThanOrEqual(
          hexDistance(a, b, W) + hexDistance(b, c, W),
        );
        if (a !== b) expect(hexDistance(a, b, W)).toBeGreaterThan(0);
      }),
    );
  });
  it('interior cells have 6 neighbours at distance 1; edges have fewer; order is stable', () => {
    const interior = 5 * W + 7;
    const n = hexNeighbors(interior, W, H);
    expect(n).toHaveLength(6);
    for (const x of n) expect(hexDistance(interior, x, W)).toBe(1);
    expect(hexNeighbors(0, W, H).length).toBeLessThan(6);
    expect(hexNeighbors(interior, W, H)).toEqual(n);
    fc.assert(
      fc.property(cell, (c) => {
        for (const x of hexNeighbors(c, W, H)) expect(hexDistance(c, x, W)).toBe(1);
      }),
    );
  });
  it('a radius-r disc has 3r(r+1)+1 cells in the interior and is ascending', () => {
    const centre = 8 * W + 10;
    for (const r of [1, 2, 4]) {
      const d = hexWithin(centre, r, W, H);
      expect(d).toHaveLength(3 * r * (r + 1) + 1);
      expect([...d].sort((a, b) => a - b)).toEqual(d);
      for (const c of d) expect(hexDistance(centre, c, W)).toBeLessThanOrEqual(r);
    }
  });
});
