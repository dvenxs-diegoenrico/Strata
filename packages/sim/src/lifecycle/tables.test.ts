import { describe, expect, it } from 'vitest';
import { CAL } from '../kernel/clock/calendar';
import { genesFixture, lifecycleFixture, surnamesFixture } from './fixtures';
import { parseLifeData } from './lifeData';
import { medicineFixture, mortalityFixture } from './mortalityFixtures';
import {
  MAX_AGE,
  atAge,
  compileLifeTables,
  dailyPpmFromYearlyPermille,
  efficacyAt,
  interpolate,
  periodPpmFromYearlyPermille,
} from './tables';

const life = parseLifeData({
  lifecycle: lifecycleFixture,
  genes: genesFixture,
  surnames: surnamesFixture,
  mortality: mortalityFixture,
  medicine: medicineFixture,
});

/** Yearly death share implied by a daily ppm, computed independently by naive repeated multiplication. */
const yearly = (ppm: number, periods: number = CAL.daysPerYear) => {
  let s = 1;
  for (let i = 0; i < periods; i++) s *= 1 - ppm / 1e6;
  return 1 - s;
};

describe('dailyPpmFromYearlyPermille', () => {
  it('is 0 at 0 and certain at 1000', () => {
    expect(dailyPpmFromYearlyPermille(0)).toBe(0);
    expect(dailyPpmFromYearlyPermille(1000)).toBe(1_000_000);
  });
  it('compounds back to the yearly rate within 0.35 permille (one ppm step of the daily rate) for every permille value', () => {
    for (let p = 1; p < 1000; p++) {
      const d = dailyPpmFromYearlyPermille(p);
      expect(yearly(d)).toBeLessThanOrEqual(p / 1000 + 1e-9);
      expect(yearly(d + 1)).toBeGreaterThan(p / 1000 - 1e-9);
      expect(Math.abs(yearly(d) - p / 1000)).toBeLessThan(3.5e-4);
    }
  });
  it('is monotone', () => {
    let prev = -1;
    for (let p = 0; p <= 1000; p++) {
      const d = dailyPpmFromYearlyPermille(p);
      expect(d).toBeGreaterThanOrEqual(prev);
      prev = d;
    }
  });
  it('corrects the linear approximation for high rates (550 permille band)', () => {
    expect(yearly(dailyPpmFromYearlyPermille(550))).toBeCloseTo(0.55, 3);
    expect(yearly(Math.floor((550 * 1000) / 336))).toBeLessThan(0.43);
  });
  it('works for weekly periods too', () => {
    expect(yearly(periodPpmFromYearlyPermille(300, 48), 48)).toBeCloseTo(0.3, 3);
  });
});

describe('interpolate', () => {
  const curve = [
    { age: 15, perYearPermille: 0 },
    { age: 20, perYearPermille: 350 },
    { age: 25, perYearPermille: 380 },
  ];
  it('is flat outside the ends and exact on points', () => {
    expect(interpolate(curve, 0)).toBe(0);
    expect(interpolate(curve, 20)).toBe(350);
    expect(interpolate(curve, 99)).toBe(380);
  });
  it('interpolates linearly with floor', () => {
    expect(interpolate(curve, 17)).toBe(140);
    expect(interpolate(curve, 22)).toBe(362);
  });
});

describe('compileLifeTables (data fixtures)', () => {
  const t = compileLifeTables(life);
  it('maps ages to stages', () => {
    expect(atAge(t.stageOfAge, 4)).toBe(0);
    expect(atAge(t.stageOfAge, 5)).toBe(1);
    expect(atAge(t.stageOfAge, 65)).toBe(6);
    expect(atAge(t.stageOfAge, 500)).toBe(6);
    expect(atAge(t.stageOfAge, -3)).toBe(0);
  });
  it('has no old-age deaths before 50 and rising hazard after', () => {
    for (let a = 0; a < 50; a++) expect(atAge(t.oldAgeDaily, a)).toBe(0);
    for (let a = 51; a <= MAX_AGE; a++)
      expect(atAge(t.oldAgeDaily, a)).toBeGreaterThanOrEqual(atAge(t.oldAgeDaily, a - 1));
  });
  it('no conception outside the fertile curve', () => {
    expect(atAge(t.conceptionDaily, 14)).toBe(0);
    expect(atAge(t.conceptionDaily, 50)).toBe(0);
    expect(atAge(t.conceptionDaily, 25)).toBeGreaterThan(0);
  });
  it('reads the fertility curve as a chance per 28-day month (fecundability), compounded daily', () => {
    const curve = life.lifecycle.fertility.map((p) => ({
      age: p.age,
      perYearPermille: p.perMonthPermille,
    }));
    for (const a of [18, 22, 25, 33, 41]) {
      const monthly = interpolate(curve, a);
      expect(atAge(t.conceptionDaily, a)).toBe(periodPpmFromYearlyPermille(monthly, 28));
    }
    // the monthly reading: a 150 permille month compounds to about 6 300 ppm a day, not the ~480 of a year
    expect(periodPpmFromYearlyPermille(150, 28)).toBeGreaterThan(5000);
  });
  it('compiles the per-birth newborn risks (ppm) from the childbirth data', () => {
    const cb = life.mortality.childbirth;
    expect(t.infantPerBirth).toBe(cb.infantPerBirthPermille * 1000);
    expect(t.infantMotherLost).toBe(cb.infantMotherLostPermille * 1000);
    expect(t.infantMotherLost).toBeGreaterThan(t.infantPerBirth);
  });
  it('season weights shape onset (flux peaks in summer)', () => {
    const flux = t.illnessIds.indexOf('flux');
    const row = t.onsetDaily[flux]!;
    const stage = 3;
    expect(row[stage * 4 + 1]).toBeGreaterThan(row[stage * 4 + 3]!);
  });
  it('indexes efficacy by tier and key', () => {
    const pox = t.efficacyKeys.indexOf('pox');
    expect(efficacyAt(t, 5, pox)).toBe(1000);
    expect(efficacyAt(t, 2, t.keyChildbirth)).toBeLessThan(0);
    expect(t.causeIds[t.causeIndex.get('famine')!]).toBe('famine');
  });
});
