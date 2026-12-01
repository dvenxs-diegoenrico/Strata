import fc from 'fast-check';
import { describe, expect, it } from 'vitest';
import { nextPrice, outputPerDay, rotationStart, spoil } from './formulas';

const prod = { maxOutputPerDay: 330, halfSaturationWorkers: 100 };
const pricing = {
  minPrice: 5,
  initialPrice: 10,
  maxPrice: 1000,
  stepPercent: 8,
  lowStockDays: 3,
  highStockDays: 10,
};

describe('outputPerDay', () => {
  it('is zero with no workers or no harvest, and below the maximum', () => {
    expect(outputPerDay(0, prod, 1000)).toBe(0);
    expect(outputPerDay(50, prod, 0)).toBe(0);
    expect(outputPerDay(1_000_000, prod, 1000)).toBeLessThan(prod.maxOutputPerDay);
  });
  it('has diminishing returns: monotone total, falling per-worker output', () => {
    let prevTotal = -1;
    let prevPer = Infinity;
    for (let w = 1; w <= 2000; w += 7) {
      const o = outputPerDay(w, prod, 1000);
      expect(o).toBeGreaterThanOrEqual(prevTotal);
      expect(o / w).toBeLessThanOrEqual(prevPer + 1e-9);
      prevTotal = o;
      prevPer = o / w;
    }
  });
  it('scales with the harvest factor and always returns an integer', () => {
    fc.assert(
      fc.property(fc.nat(100_000), fc.integer({ min: 0, max: 2000 }), (w, h) => {
        const o = outputPerDay(w, prod, h);
        expect(Number.isInteger(o) && o >= 0).toBe(true);
        expect(o).toBeLessThanOrEqual(Math.floor((prod.maxOutputPerDay * h) / 1000));
      }),
    );
    expect(outputPerDay(200, prod, 500)).toBe(Math.floor(outputPerDay(200, prod, 1000) / 2));
  });
});

describe('spoil', () => {
  it('never goes negative, never grows, and handles the extremes', () => {
    fc.assert(
      fc.property(fc.nat(1e9), fc.integer({ min: 0, max: 1_000_000 }), (s, p) => {
        const r = spoil(s, p);
        expect(r).toBeGreaterThanOrEqual(0);
        expect(r).toBeLessThanOrEqual(s);
      }),
    );
    expect(spoil(1234, 0)).toBe(1234);
    expect(spoil(1234, 1_000_000)).toBe(0);
    expect(spoil(10_000, 2000)).toBe(9980); // 0.2% per day
  });
});

describe('nextPrice (sticky quotes)', () => {
  it('rises when scarce, falls in a glut, holds inside the band', () => {
    expect(nextPrice(100, 1, 100, pricing)).toBe(108); // 1 day of stock < 3
    expect(nextPrice(100, 1500, 100, pricing)).toBe(92); // 15 days > 10
    expect(nextPrice(100, 500, 100, pricing)).toBe(100); // 5 days
    expect(nextPrice(100, 1000, 100, pricing)).toBe(92); // exactly at the planting target = saturated supply
  });
  it('stops hiking once the granary is refilling (scarce but rising stock)', () => {
    expect(nextPrice(100, 100, 100, pricing, 50)).toBe(100); // 1 day of stock, but up from 50
    expect(nextPrice(100, 100, 100, pricing, 100)).toBe(108); // flat -> still scarce
    expect(nextPrice(100, 100, 100, pricing, 400)).toBe(108); // falling
  });
  it('moves by at most the sticky step (min 1) and stays within [1, maxPrice]', () => {
    fc.assert(
      fc.property(
        fc.integer({ min: 5, max: 1000 }),
        fc.nat(100_000),
        fc.integer({ min: 1, max: 10_000 }),
        (p, stock, demand) => {
          const n = nextPrice(p, stock, demand, pricing);
          expect(n).toBeGreaterThanOrEqual(pricing.minPrice);
          expect(n).toBeLessThanOrEqual(pricing.maxPrice);
          expect(Math.abs(n - p)).toBeLessThanOrEqual(
            Math.max(1, Math.floor((p * pricing.stepPercent) / 100)),
          );
        },
      ),
    );
    expect(nextPrice(5, 0, 10, pricing)).toBe(6);
    expect(nextPrice(5, 10_000, 10, pricing)).toBe(5); // cost-of-production floor
    expect(nextPrice(2, 100, 10, pricing)).toBe(5); // below-floor quotes are lifted to the floor
    expect(nextPrice(pricing.maxPrice, 0, 10, pricing)).toBe(pricing.maxPrice);
  });
  it('treats zero demand as a glut-free hold', () => {
    expect(nextPrice(50, 0, 0, pricing)).toBe(50);
  });
});

describe('rotationStart (fair rationing)', () => {
  it('cycles through every household so no one is always served last', () => {
    const seen = new Set<number>();
    for (let day = 0; day < 7; day++) seen.add(rotationStart(day, 7));
    expect(seen.size).toBe(7);
    expect(rotationStart(5, 0)).toBe(0);
  });
});
