import { describe, expect, it } from 'vitest';
import type { Builder } from '../testWorld';
import { deathsByCause, runDays, testLifeData, testTokens } from '../testWorld';
import { RngStreams } from '../../kernel/rng/streams';
import { geneReduction, scaleHazard } from '../modifiers';
import { atAge, treated } from '../tables';
import { MORTALITY_STREAM, mortalitySystem } from './mortality';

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

  it('accident hazard is higher in a work week: exact scaled hazard, one draw tells them apart', () => {
    const base = testLifeData();
    const x = testTokens(
      testLifeData({
        mortality: {
          ...base.mortality,
          bands: base.mortality.bands.map((b) =>
            b.cause === 'accident' ? { ...b, perYearPermille: 300 } : b,
          ),
        },
      }),
    );
    const raw = atAge(x.tables.accidentDaily, 30);
    const f = x.life.mortality.modifiers.workWeekFactorPermille;
    const at = (factor: number) =>
      treated(
        scaleHazard(
          raw,
          factor,
          geneReduction(128, x.life.genes.effects.athleticismAccidentPermille),
        ),
        x.tables,
        0,
        x.tables.keyAccident,
        0,
      );
    const idle = at(1000);
    const work = at(f);
    expect(idle).toBe(raw);
    expect(work).toBe(Math.floor((raw * f) / 1000));
    expect(work).toBeGreaterThan(idle);
    let seed = -1;
    for (let s = 1; s < 200_000 && seed < 0; s++) {
      const r = new RngStreams(s).stream(MORTALITY_STREAM).nextRange(0, 999_999);
      if (r >= idle && r < work) seed = s;
    }
    expect(seed).toBeGreaterThan(0);
    const accidents = (employed: number) =>
      deathsByCause(
        runDays(
          x,
          cohort(1, 30, (b, p) => b.world.store(x.person).set(p, 'employed', employed)),
          [mortalitySystem(x)],
          1,
          { seed, verify: true },
        ),
      ).accident!;
    expect(accidents(0)).toBe(0);
    expect(accidents(1)).toBe(1);
  });

  it('old age: nobody dies before the first band, whatever the constitution; boundary at 49/50', () => {
    const base = testLifeData();
    const x = testTokens(
      testLifeData({
        mortality: {
          ...base.mortality,
          bands: base.mortality.bands.map((b) =>
            b.cause !== 'old_age' ? b : { ...b, perYearPermille: b.fromAge >= 50 ? 1000 : 0 },
          ),
        },
      }),
    );
    const g = (con: number) => ({ ...genes(128), constitution: con });
    const dies = (age: number, con: number) =>
      deathsByCause(
        runDays(
          x,
          (b) => b.person(b.household(100), age, { genes: g(con) }),
          [mortalitySystem(x)],
          3,
          { verify: true },
        ),
      ).old_age!;
    expect(dies(49, 128)).toBe(0);
    expect(dies(50, 128)).toBe(1);
    // Constitution 0 shifts the band six years earlier for the old, but never before the first band's start.
    expect(dies(44, 0)).toBe(0);
    expect(dies(49, 0)).toBe(0);
    expect(dies(50, 0)).toBe(1);
    // Constitution 255 pushes the band six years later: a 55-year-old counts as 49.
    expect(dies(55, 255)).toBe(0);
    expect(dies(56, 255)).toBe(1);
  });
});
