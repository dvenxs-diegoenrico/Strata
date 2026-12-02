import fc from 'fast-check';
import { describe, expect, it } from 'vitest';
import { fbm, hash2 } from './noise';

describe('integer value noise', () => {
  it('is deterministic and bounded to 0..255', () => {
    fc.assert(
      fc.property(
        fc.integer(),
        fc.integer({ min: 0, max: 500 }),
        fc.integer({ min: 0, max: 500 }),
        (seed, x, y) => {
          const v = fbm(seed, x, y, 12, 3);
          expect(Number.isInteger(v) && v >= 0 && v <= 255).toBe(true);
          expect(fbm(seed, x, y, 12, 3)).toBe(v);
        },
      ),
    );
  });
  it('is continuous: neighbouring cells never jump wildly', () => {
    let worst = 0;
    for (let y = 0; y < 60; y++) {
      for (let x = 0; x < 60; x++) {
        worst = Math.max(
          worst,
          Math.abs(fbm(7, x, y, 16, 3) - fbm(7, x + 1, y, 16, 3)),
          Math.abs(fbm(7, x, y, 16, 3) - fbm(7, x, y + 1, 16, 3)),
        );
      }
    }
    expect(worst).toBeLessThan(40);
  });
  it('different seeds give different fields; field is not constant and roughly centred', () => {
    const field = (seed: number) =>
      Array.from({ length: 400 }, (_, i) => fbm(seed, i % 20, Math.floor(i / 20), 8, 3));
    const a = field(1);
    expect(a).not.toEqual(field(2));
    expect(new Set(a).size).toBeGreaterThan(30);
    const mean = a.reduce((s, v) => s + v, 0) / a.length;
    expect(mean).toBeGreaterThan(80);
    expect(mean).toBeLessThan(180);
  });
  it('lattice hash is stable (pinned vectors: the algorithm must not drift)', () => {
    expect([
      hash2(1, 0, 0, 0),
      hash2(1, 1, 0, 0),
      hash2(1, 0, 1, 0),
      hash2(2, 0, 0, 0),
      hash2(1, 0, 0, 1),
    ]).toEqual(PINNED);
    expect(fbm(42, 10, 20, 12, 3)).toBe(PINNED_FBM);
  });
});
// Recorded from the first reviewed implementation (no external reference for a custom hash).
const PINNED: number[] = [3327323927, 218076396, 4182685505, 1298945163, 1820653848];
const PINNED_FBM = 168;
