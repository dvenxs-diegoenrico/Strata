import { describe, expect, it } from 'vitest';
import type { Builder } from '../testWorld';
import { deathsByCause, runDays, testLifeData, testTokens } from '../testWorld';
import { mortalitySystem } from './mortality';

const t = testTokens();

/** n people of one age, 8 per household, optional per-person setup. */
function cohort(
  n: number,
  age: number,
  each: (b: Builder, p: ReturnType<Builder['person']>) => void = () => {},
) {
  return (b: Builder) => {
    let hh = b.household(100);
    for (let k = 0; k < n; k++) {
      if (k % 8 === 0) hh = b.household(100);
      each(b, b.person(hh, age));
    }
  };
}
const genes = (v: number) => ({
  intelligence: 128,
  athleticism: v,
  constitution: 128,
  build: 128,
  complexion: 128,
  hair: 128,
  eyes: 128,
});

describe('mortalitySystem', () => {
  it('nobody dies of old age before the first old-age band', () => {
    const sim = runDays(t, cohort(500, 30), [mortalitySystem(t)], 336);
    expect(deathsByCause(sim).old_age).toBe(0);
  });

  it('70-year-olds die more than 40-year-olds, at about the yearly band rate', () => {
    const old = deathsByCause(runDays(t, cohort(1000, 70), [mortalitySystem(t)], 336)).old_age!;
    const mid = deathsByCause(runDays(t, cohort(1000, 40), [mortalitySystem(t)], 336)).old_age!;
    expect(mid).toBe(0);
    // Band 70-75 is 90 permille a year (exactly compounded); 1000 people -> ~90 +- 3 sd.
    expect(old).toBeGreaterThan(60);
    expect(old).toBeLessThan(120);
  });

  it('athleticism lowers accident deaths', () => {
    const run = (athl: number) =>
      deathsByCause(
        runDays(
          t,
          (b) => {
            let hh = b.household(0);
            for (let k = 0; k < 2000; k++) {
              if (k % 8 === 0) hh = b.household(0);
              b.person(hh, 30, { genes: genes(athl) });
            }
          },
          [mortalitySystem(t)],
          336 * 2,
          { seed: 3 },
        ),
      ).accident!;
    expect(run(250)).toBeLessThan(run(10));
  });

  it('hungry infants die more than fed infants', () => {
    const run = (hunger: number) =>
      deathsByCause(
        runDays(
          t,
          cohort(1500, 0, (b, p) => b.world.store(t.person).set(p, 'hunger', hunger)),
          [mortalitySystem(t)],
          120,
        ),
      ).infant!;
    expect(run(250)).toBeGreaterThan(run(0));
  });

  it('zero hazards mean zero deaths over a simulated year', () => {
    const base = testLifeData();
    const zero = testTokens(
      testLifeData({
        mortality: {
          ...base.mortality,
          bands: base.mortality.bands.map((b) => ({ ...b, perYearPermille: 0 })),
        },
      }),
    );
    const sim = runDays(zero, cohort(400, 80), [mortalitySystem(zero)], 336);
    expect(sim.world.resource(zero.lifeTally).get('deaths')).toBe(0);
  });

  it('all-max hazards kill everyone without NaN or a throw', () => {
    const base = testLifeData();
    const max = testTokens(
      testLifeData({
        mortality: {
          ...base.mortality,
          bands: base.mortality.bands.map((b) => ({ ...b, perYearPermille: 1000 })),
        },
      }),
    );
    const sim = runDays(max, cohort(50, 20), [mortalitySystem(max)], 3, { verify: true });
    expect(sim.world.store(max.person).count).toBe(0);
    sim.world.assertConsistent();
  });
});
