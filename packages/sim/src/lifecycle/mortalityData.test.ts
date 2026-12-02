import { describe, expect, it } from 'vitest';
import { genesFixture, lifecycleFixture, surnamesFixture } from './fixtures';
import { parseLifeData } from './lifeData';
import { medicineFixture, mortalityFixture } from './mortalityFixtures';
import { parseMortalityData } from './mortalityData';

const clone = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T;
const at = <T>(a: readonly T[], i: number): T => {
  const v = a[i];
  if (v === undefined) throw new RangeError(`no element ${i}`);
  return v;
};
const parse = (m: unknown, d: unknown) => parseMortalityData(m, d);

describe('mortality + medicine data schemas', () => {
  it('loads the shipped data (inline fixtures)', () => {
    const d = parse(clone(mortalityFixture), clone(medicineFixture));
    expect(d.mortality.causes.map((c) => c.id)).toEqual([
      'old_age',
      'famine',
      'infant',
      'childbirth',
      'accident',
      'sickness',
    ]);
    expect(d.medicine.tiers).toHaveLength(7);
    expect(d.mortality.illnesses.map((i) => i.id)).toEqual([
      'fever',
      'flux',
      'lung',
      'pox',
      'wound',
    ]);
  });

  it('hunger.stageScalePermille covers every stage id, no more and no less', () => {
    const d = parse(clone(mortalityFixture), clone(medicineFixture));
    expect(d.mortality.modifiers.hunger.stageScalePermille).toEqual({
      infant: 1200,
      child: 1000,
      youth: 1000,
      young: 1000,
      prime: 1000,
      elder: 1000,
      twilight: 1200,
    });
    const m = clone(mortalityFixture);
    delete (m.modifiers.hunger.stageScalePermille as { elder?: number }).elder;
    expect(() => parse(m, clone(medicineFixture))).toThrow();
    const x = clone(mortalityFixture) as unknown as {
      modifiers: { hunger: { stageScalePermille: object } };
    };
    Object.assign(x.modifiers.hunger.stageScalePermille, { toddler: 1000 });
    expect(() => parse(x, clone(medicineFixture))).toThrow();
  });
  it('every illness references a declared cause efficacy key', () => {
    const m = clone(mortalityFixture);
    at(m.illnesses, 0).causeEfficacyKey = 'plague';
    expect(() => parse(m, clone(medicineFixture))).toThrow(/efficacy key/);
  });

  it('tiers are ordered and thresholds ascend', () => {
    const d = clone(medicineFixture);
    const t1 = at(d.tiers, 1);
    d.tiers[1] = at(d.tiers, 2);
    d.tiers[2] = t1;
    expect(() => parse(clone(mortalityFixture), d)).toThrow();
    const e = clone(medicineFixture);
    e.knowledge.thresholds[2] = at(e.knowledge.thresholds, 1);
    expect(() => parse(clone(mortalityFixture), e)).toThrow();
    const f = clone(medicineFixture);
    at(f.tiers, 3).unlockKnowledge += 1;
    expect(() => parse(clone(mortalityFixture), f)).toThrow(/threshold/);
  });

  it('allows negative efficacy but not below -1000 or above 1000', () => {
    const ok = clone(medicineFixture);
    at(ok.tiers, 2).efficacyPermille.childbirth = -1000;
    expect(parse(clone(mortalityFixture), ok).medicine.tiers[2]?.efficacyPermille.childbirth).toBe(
      -1000,
    );
    const low = clone(medicineFixture);
    at(low.tiers, 2).efficacyPermille.childbirth = -1001;
    expect(() => parse(clone(mortalityFixture), low)).toThrow();
    const high = clone(medicineFixture);
    at(high.tiers, 5).efficacyPermille.pox = 1001;
    expect(() => parse(clone(mortalityFixture), high)).toThrow();
  });

  it('rejects a hazard band that skips an age range', () => {
    const m = clone(mortalityFixture);
    const i = m.bands.findIndex((b) => b.cause === 'accident' && b.fromAge === 13);
    at(m.bands, i).fromAge = 14;
    expect(() => parse(m, clone(medicineFixture))).toThrow(/contiguous/);
  });

  describe('efficacy keys are cross-validated against the mortality data', () => {
    const rekey = (from: string, to: string | null) => {
      const d = clone(medicineFixture);
      d.efficacyKeys = d.efficacyKeys.flatMap((k) => (k !== from ? [k] : to === null ? [] : [to]));
      for (const t of d.tiers) {
        const e = Object.entries(t.efficacyPermille).flatMap(([k, v]) =>
          k !== from ? [[k, v] as const] : to === null ? [] : [[to, v] as const],
        );
        t.efficacyPermille = Object.fromEntries(e) as typeof t.efficacyPermille;
      }
      return d;
    };
    it('rejects a medicine file that drops a required key', () => {
      expect(() => parse(clone(mortalityFixture), rekey('childbirth', null))).toThrow(
        /required efficacy key 'childbirth'/,
      );
    });
    it('rejects a misspelled key', () => {
      expect(() => parse(clone(mortalityFixture), rekey('childbirth', 'chidlbirth'))).toThrow(
        /childbirth/,
      );
    });
    it('rejects a key that is neither an illness id nor a required cause', () => {
      const d = clone(medicineFixture);
      d.efficacyKeys.push('plague');
      for (const t of d.tiers) Object.assign(t.efficacyPermille, { plague: 0 });
      expect(() => parse(clone(mortalityFixture), d)).toThrow(/'plague'.*illness id/);
    });
  });

  it('every tier must define every declared efficacy key, and nothing else', () => {
    const missing = clone(medicineFixture);
    delete (at(missing.tiers, 3).efficacyPermille as Record<string, number>)['flux'];
    expect(() => parse(clone(mortalityFixture), missing)).toThrow(/T3.*efficacy keys/);
    const extra = clone(medicineFixture);
    Object.assign(at(extra.tiers, 0).efficacyPermille, { plague: 0 });
    expect(() => parse(clone(mortalityFixture), extra)).toThrow(/T0.*efficacy keys/);
  });

  it('practitioners require minTownPopulation and minPerTown, and reject capacityPerPractitioner', () => {
    const a = clone(medicineFixture);
    delete (a.practitioners as Record<string, unknown>)['minPerTown'];
    expect(() => parse(clone(mortalityFixture), a)).toThrow();
    const b = clone(medicineFixture);
    Object.assign(b.practitioners, { capacityPerPractitioner: 60 });
    expect(() => parse(clone(mortalityFixture), b)).toThrow();
  });

  it('rejects childbirth age bands with a gap, missing cause bands, and bad season weights', () => {
    const c = clone(mortalityFixture);
    at(c.childbirth.ageBands, 1).fromAge = 19;
    expect(() => parse(c, clone(medicineFixture))).toThrow(/contiguous/);
    const b = clone(mortalityFixture);
    b.bands = b.bands.filter((x) => x.cause !== 'infant');
    expect(() => parse(b, clone(medicineFixture))).toThrow(/infant/);
    const s = clone(mortalityFixture);
    at(s.illnesses, 1).seasonWeights = [1000, 1000, 1000, 1001];
    expect(() => parse(s, clone(medicineFixture))).toThrow(/seasonWeights/);
  });

  it('pins the historical ladder: pox ~1000 at T5, childbirth high at T4 and T6, T2 downside', () => {
    const t = parse(clone(mortalityFixture), clone(medicineFixture)).medicine.tiers;
    expect(t[5]?.efficacyPermille.pox).toBe(1000);
    expect(t[4]?.efficacyPermille.childbirth).toBeGreaterThanOrEqual(600);
    expect(t[6]?.efficacyPermille.childbirth).toBeGreaterThanOrEqual(800);
    expect(t[2]?.efficacyPermille.childbirth).toBeLessThan(0);
    expect(t[2]?.sanitation).toBeLessThan(0);
    expect(t[0]?.efficacyPermille.pox).toBe(0);
  });

  it('composes everything with parseLifeData', () => {
    const d = parseLifeData({
      lifecycle: clone(lifecycleFixture),
      genes: clone(genesFixture),
      surnames: clone(surnamesFixture),
      mortality: clone(mortalityFixture),
      medicine: clone(medicineFixture),
    });
    expect(Object.keys(d).sort((a, b) => (a < b ? -1 : 1))).toEqual([
      'genes',
      'lifecycle',
      'medicine',
      'mortality',
      'surnames',
    ]);
    expect(d.lifecycle.gestationDays).toBe(252);
    expect(d.medicine.tiers[6]?.id).toBe('T6');
  });

  it('carries the stress modifier and the condition constants as data', () => {
    const d = parse(clone(mortalityFixture), clone(medicineFixture));
    expect(d.mortality.modifiers.stress).toEqual({
      belowMood: 128,
      perMoodPermille: 6,
      maxPermille: 600,
    });
    expect(d.mortality.conditions).toEqual({
      severityUnit: 4,
      severeAtPermille: 750,
      impairmentLevel: 64,
    });
  });
  it('rejects missing or out-of-range stress and condition constants', () => {
    const noStress = clone(mortalityFixture) as unknown as { modifiers: { stress?: object } };
    delete noStress.modifiers.stress;
    expect(() => parse(noStress, clone(medicineFixture))).toThrow();
    const noCond = clone(mortalityFixture) as unknown as { conditions?: object };
    delete noCond.conditions;
    expect(() => parse(noCond, clone(medicineFixture))).toThrow();
    for (const bad of [
      { severityUnit: 3, severeAtPermille: 750, impairmentLevel: 64 },
      { severityUnit: 4, severeAtPermille: 1001, impairmentLevel: 64 },
      { severityUnit: 4, severeAtPermille: 750, impairmentLevel: 0 },
    ]) {
      const m = { ...clone(mortalityFixture), conditions: bad };
      expect(() => parse(m, clone(medicineFixture))).toThrow();
    }
  });
});
