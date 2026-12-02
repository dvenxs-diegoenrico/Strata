import fc from 'fast-check';
import { describe, expect, it } from 'vitest';
import {
  crowdingFactor,
  geneBonus,
  geneReduction,
  hungerFactor,
  scaleHazard,
  stressFactor,
  wealthFactor,
} from './modifiers';

const u8 = fc.integer({ min: 0, max: 255 });
const pm = fc.integer({ min: 0, max: 1000 });

describe('modifiers', () => {
  it('hungerFactor is 1000 at or below the threshold and reaches the max at 255', () => {
    expect(hungerFactor(10, 64, 2500)).toBe(1000);
    expect(hungerFactor(64, 64, 2500)).toBe(1000);
    expect(hungerFactor(255, 64, 2500)).toBe(2500);
    expect(hungerFactor(255, 255, 2500)).toBe(1000);
  });
  it('gene effects are centred on 128 and symmetric', () => {
    expect(geneReduction(128, 300)).toBe(1000);
    expect(geneReduction(255, 300)).toBe(700);
    expect(geneReduction(1, 300)).toBe(1300);
    expect(geneBonus(255, 150)).toBe(1150);
    expect(geneBonus(1, 150)).toBe(850);
  });
  it('gene 0 is clamped to the gene 1 effect (no overshoot past the stated maximum)', () => {
    expect(geneReduction(0, 300)).toBe(1300);
    expect(geneBonus(0, 150)).toBe(850);
  });
  it('stressFactor is 1000 at or above the mood threshold, ramps per mood point and caps', () => {
    expect(stressFactor(200, 128, 6, 600)).toBe(1000);
    expect(stressFactor(128, 128, 6, 600)).toBe(1000);
    expect(stressFactor(100, 128, 6, 600)).toBe(1168);
    expect(stressFactor(40, 128, 6, 600)).toBe(1528);
    expect(stressFactor(0, 128, 6, 600)).toBe(1600);
  });
  it('crowding is flat below capacity and finite for empty capacity', () => {
    expect(crowdingFactor(50, 100, 1000, 1600)).toBe(1000);
    expect(crowdingFactor(200, 100, 1000, 1600)).toBe(1600);
    expect(crowdingFactor(10, 0, 1000, 1600)).toBe(1600);
    expect(crowdingFactor(1e9, 1, 1000, 1600)).toBeLessThanOrEqual(10_000);
  });
  it('wealth factor', () => {
    expect(wealthFactor(0, 250)).toBe(1000);
    expect(wealthFactor(1000, 250)).toBe(750);
  });
  it('all factors are non-negative safe integers (property)', () => {
    fc.assert(
      fc.property(u8, u8, pm, fc.integer({ min: 0, max: 10_000 }), (g, h, p, f) => {
        for (const v of [
          hungerFactor(h, g, f),
          geneReduction(g, p),
          geneBonus(g, p),
          wealthFactor(p, p),
          crowdingFactor(h, g, p, f),
          stressFactor(h, g, p, f),
        ]) {
          expect(Number.isSafeInteger(v)).toBe(true);
          expect(v).toBeGreaterThanOrEqual(0);
        }
        const s = scaleHazard(1_000_000, f, f, f);
        expect(s).toBeGreaterThanOrEqual(0);
        expect(s).toBeLessThanOrEqual(1_000_000);
      }),
    );
  });
});
