import fc from 'fast-check';
import { describe, expect, it } from 'vitest';
import { Rng } from './rng';
import { Xoshiro128 } from './xoshiro128';

const mk = (): Rng => new Rng(new Xoshiro128(11, 22, 33, 44));

describe('Rng', () => {
  it('nextFloat is in [0,1)', () => {
    const r = mk();
    for (let i = 0; i < 10_000; i++) {
      const f = r.nextFloat();
      expect(f >= 0 && f < 1).toBe(true);
    }
  });
  it('nextInt stays in [0,bound) for any bound', () => {
    fc.assert(
      fc.property(fc.integer({ min: 1, max: 2 ** 32 }), (bound) => {
        const v = mk().nextInt(bound);
        expect(Number.isInteger(v) && v >= 0 && v < bound).toBe(true);
      }),
    );
    expect(mk().nextInt(1)).toBe(0);
    expect(() => mk().nextInt(0)).toThrow();
    expect(() => mk().nextInt(1.5)).toThrow();
    expect(() => mk().nextInt(2 ** 32 + 1)).toThrow();
  });
  it('nextInt is unbiased for bound 3 (coarse)', () => {
    const r = mk();
    const c = [0, 0, 0];
    for (let i = 0; i < 30_000; i++) c[r.nextInt(3)]!++;
    for (const n of c) expect(Math.abs(n - 10_000)).toBeLessThan(500);
  });
  it('nextRange is inclusive', () => {
    const r = mk();
    const seen = new Set<number>();
    for (let i = 0; i < 500; i++) seen.add(r.nextRange(-2, 2));
    expect([...seen].sort((a, b) => a - b)).toEqual([-2, -1, 0, 1, 2]);
  });
  it('chance(0) never, chance(1) always', () => {
    const r = mk();
    for (let i = 0; i < 1000; i++) {
      expect(r.chance(0)).toBe(false);
      expect(r.chance(1)).toBe(true);
    }
  });
});
