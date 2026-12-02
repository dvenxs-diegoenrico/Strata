import { describe, expect, it } from 'vitest';
import { longestDescent } from '@strata/sim';
import { lineageSim } from './helpers';
import { vitalStats } from './stats';
import type { VitalStats } from './stats';

/**
 * Demography acceptance (design spec section 6), three seeds x 100 years: no extinction, population within
 * [0.5x, 4x] of the start, infant mortality 100-300 per mille, completed fertility 3-6, every cause of death
 * present and none above 60%, more young than old, family lines of 5+ generations, and mean life expectancy at
 * birth 30-50 years (a per-seed value is noisy: cohorts are small, so the bound is on the mean).
 */
const SEEDS = [42, 7, 99];
const START = 1112;

describe('lineage demography', () => {
  it('stays inside the spec ranges over 100 years', () => {
    const rows: { seed: number; v: VitalStats; generations: number }[] = [];
    for (const seed of SEEDS) {
      const s = lineageSim(seed);
      s.advanceYears(100);
      s.world.assertConsistent();
      rows.push({
        seed,
        v: vitalStats(s),
        generations: longestDescent(s.world.store(s.def.tokens.lineage)).generations,
      });
    }
    for (const { seed, v, generations } of rows) {
      const tag = `seed ${seed}`;
      expect(v.population, tag).toBeGreaterThanOrEqual(START * 0.5);
      expect(v.population, tag).toBeLessThanOrEqual(START * 4);
      expect(v.infantMortality, tag).toBeGreaterThanOrEqual(100);
      expect(v.infantMortality, tag).toBeLessThanOrEqual(300);
      expect(v.completedFertility, tag).toBeGreaterThanOrEqual(3);
      expect(v.completedFertility, tag).toBeLessThanOrEqual(6);
      for (const [cause, share] of Object.entries(v.causeShare)) {
        expect(share, `${tag} ${cause}`).toBeGreaterThan(0);
        expect(share, `${tag} ${cause}`).toBeLessThanOrEqual(0.6);
      }
      expect(v.youngOverOld, tag).toBeGreaterThan(1);
      expect(generations, tag).toBeGreaterThanOrEqual(5);
    }
    const mean = rows.reduce((a, r) => a + r.v.lifeExpectancy, 0) / rows.length;
    expect(mean).toBeGreaterThanOrEqual(30);
    expect(mean).toBeLessThanOrEqual(50);
  }, 900_000);
});
