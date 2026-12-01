import fc from 'fast-check';
import { describe, expect, it } from 'vitest';
import {
  daysUntilHarvest,
  ensoFactor,
  inHarvestWindow,
  isDayAfterHarvest,
  seasonOfMonth,
  weatherFactor,
} from './climate';

const season = { harvestStartMonth: 6, harvestMonths: 3 };

describe('seasons', () => {
  it('four seasons of three months', () => {
    expect([0, 2, 3, 5, 6, 8, 9, 11].map(seasonOfMonth)).toEqual([0, 0, 1, 1, 2, 2, 3, 3]);
  });
  it('harvest window covers exactly the configured months, wrapping around the year end', () => {
    for (let m = 0; m < 12; m++) expect(inHarvestWindow(m, season)).toBe(m >= 6 && m < 9);
    const wrap = { harvestStartMonth: 10, harvestMonths: 4 };
    expect([10, 11, 0, 1].every((m) => inHarvestWindow(m, wrap))).toBe(true);
    expect([2, 5, 9].some((m) => inHarvestWindow(m, wrap))).toBe(false);
  });
  it('days until harvest counts down to 0 inside the window and wraps', () => {
    expect(daysUntilHarvest(6 * 28, season)).toBe(0); // first harvest day
    expect(daysUntilHarvest(7 * 28 + 3, season)).toBe(0); // inside the window
    expect(daysUntilHarvest(9 * 28, season)).toBe(9 * 28); // just after: a whole cycle minus 3 months
    expect(daysUntilHarvest(0, season)).toBe(6 * 28);
    fc.assert(
      fc.property(fc.integer({ min: 0, max: 336 * 3 }), (day) => {
        const d = daysUntilHarvest(day, season);
        expect(d).toBeGreaterThanOrEqual(0);
        expect(d).toBeLessThan(336);
        if (d > 0) expect(inHarvestWindow(Math.floor(((day + d) % 336) / 28), season)).toBe(true);
      }),
    );
  });
  it('detects the first day after the window', () => {
    expect(isDayAfterHarvest(9, 0, season)).toBe(true);
    expect(isDayAfterHarvest(9, 1, season)).toBe(false);
    expect(isDayAfterHarvest(8, 0, season)).toBe(false);
  });
});

describe('weather', () => {
  const p = { spreadPermille: 90, frostChancePermille: 30, frostFactorPermille: 600 };
  it('stays within bounds and is centred near 1000', () => {
    let seed = 1;
    const next = () => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296;
    let sum = 0;
    let frosts = 0;
    const N = 20000;
    for (let i = 0; i < N; i++) {
      const w = weatherFactor(() => Math.floor(next() * 4294967296), p);
      expect(w.permille).toBeGreaterThanOrEqual(Math.floor(((1000 - 3 * 90) * 600) / 1000));
      expect(w.permille).toBeLessThanOrEqual(1000 + 3 * 90);
      sum += w.frost ? 0 : w.permille;
      if (w.frost) frosts++;
    }
    expect(Math.abs(sum / (N - frosts) - 1000)).toBeLessThan(10);
    expect(frosts / N).toBeGreaterThan(0.02);
    expect(frosts / N).toBeLessThan(0.04);
  });
  it('late frost cuts the harvest by the configured factor', () => {
    const w = weatherFactor(() => 0, { ...p, frostChancePermille: 1000 });
    expect(w.frost).toBe(true);
    expect(w.permille).toBeLessThanOrEqual(600 * 1.1);
  });
});

describe('ENSO-like oscillation', () => {
  it('is a triangle wave: peak at mid-cycle, trough at the ends, bounded by the amplitude', () => {
    const period = 336 * 5;
    expect(ensoFactor(0, period, 100)).toBe(900);
    expect(ensoFactor(period / 2, period, 100)).toBe(1100);
    expect(ensoFactor(period, period, 100)).toBe(900);
    for (let d = 0; d <= period; d += 37) {
      const f = ensoFactor(d, period, 100);
      expect(f).toBeGreaterThanOrEqual(900);
      expect(f).toBeLessThanOrEqual(1100);
    }
    expect(ensoFactor(5, 336, 0)).toBe(1000);
  });
});
