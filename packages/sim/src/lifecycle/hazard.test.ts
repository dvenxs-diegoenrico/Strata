import fc from 'fast-check';
import { describe, expect, it } from 'vitest';
import { RngStreams } from '../kernel/rng/streams';
import { applyEfficacy, hazardPpmPerDay, modify, roll } from './hazard';

describe('hazardPpmPerDay', () => {
  it('converts per-year permille to integer ppm per 336-day year', () => {
    expect(hazardPpmPerDay(0)).toBe(0);
    expect(hazardPpmPerDay(336)).toBe(1000);
    expect(hazardPpmPerDay(1000)).toBe(2976); // floor(1_000_000 / 336)
  });
});

describe('modify', () => {
  it('is a non-negative safe integer for any bounded inputs', () => {
    fc.assert(
      fc.property(
        fc.integer({ min: 0, max: 1_000_000 }),
        fc.integer({ min: -5000, max: 100_000 }),
        (p, f) => {
          const r = modify(p, f);
          expect(Number.isSafeInteger(r)).toBe(true);
          expect(r).toBeGreaterThanOrEqual(0);
        },
      ),
    );
  });
  it('scales by permille and clamps negative factors to zero', () => {
    expect(modify(1000, 1000)).toBe(1000);
    expect(modify(1000, 1500)).toBe(1500);
    expect(modify(999, 500)).toBe(499);
    expect(modify(1000, -200)).toBe(0);
  });
});

describe('applyEfficacy', () => {
  it('full efficacy and full care removes the hazard', () => {
    expect(applyEfficacy(1000, 1000, 1000)).toBe(0);
  });
  it('negative efficacy raises the hazard', () => {
    expect(applyEfficacy(1000, -500, 1000)).toBe(1500);
  });
  it('applies a single floor at the end (no double rounding)', () => {
    expect(applyEfficacy(1000, 999, 999)).toBe(1); // floor(1.999), not 2
    expect(applyEfficacy(1000, -500, 999)).toBe(1499); // floor(1499.5)
  });
  it('equals the single-floor formula floor(ppm * (1e6 - e*c) / 1e6)', () => {
    fc.assert(
      fc.property(
        fc.integer({ min: 0, max: 1_000_000 }),
        fc.integer({ min: -2000, max: 3000 }),
        fc.integer({ min: 0, max: 1000 }),
        (p, e, c) => {
          const exact = Math.max(0, Math.floor((p * (1_000_000 - e * c)) / 1_000_000));
          expect(applyEfficacy(p, e, c)).toBe(exact);
        },
      ),
    );
  });
  it('no care or no efficacy leaves the hazard unchanged', () => {
    expect(applyEfficacy(1000, 800, 0)).toBe(1000);
    expect(applyEfficacy(1000, 0, 1000)).toBe(1000);
  });
  it('is never negative and always a safe integer', () => {
    fc.assert(
      fc.property(
        fc.integer({ min: 0, max: 1_000_000 }),
        fc.integer({ min: -2000, max: 3000 }),
        fc.integer({ min: 0, max: 1000 }),
        (p, e, c) => {
          const r = applyEfficacy(p, e, c);
          expect(Number.isSafeInteger(r)).toBe(true);
          expect(r).toBeGreaterThanOrEqual(0);
        },
      ),
    );
  });
});

describe('roll', () => {
  it('never hits at ppm 0 and always hits at 1_000_000', () => {
    const rng = new RngStreams(7).stream('t.hazard.edge');
    for (let i = 0; i < 5000; i++) {
      expect(roll(rng, 0)).toBe(false);
      expect(roll(rng, 1_000_000)).toBe(true);
    }
  });
  it('hit rate matches ppm: 200k draws at 10_000 ppm (1%) land in 1% +/- 0.2 points', () => {
    // Fixed seed and stream => deterministic. Expected 2000 hits (sd ~ 44);
    // tolerance 1600..2400 is about 9 sd, so it can only fail on a real bias.
    const rng = new RngStreams(42).stream('t.hazard.rate');
    let hits = 0;
    for (let i = 0; i < 200_000; i++) if (roll(rng, 10_000)) hits++;
    expect(hits).toBeGreaterThanOrEqual(1600);
    expect(hits).toBeLessThanOrEqual(2400);
  });
});
