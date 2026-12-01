import { describe, expect, it } from 'vitest';
import { genesFixture, lifecycleFixture, surnamesFixture } from './fixtures';
import { parseLifeData } from './lifeData';
import {
  advanceKnowledge,
  practitionerTarget,
  roleSplit,
  tierForKnowledge,
  townCarePermille,
  treated,
} from './medicine';
import { medicineFixture, mortalityFixture } from './mortalityFixtures';
import { compileLifeTables } from './tables';

const life = parseLifeData({
  lifecycle: lifecycleFixture,
  genes: genesFixture,
  surnames: surnamesFixture,
  mortality: mortalityFixture,
  medicine: medicineFixture,
});
const m = life.medicine;
const t = compileLifeTables(life);

describe('tierForKnowledge', () => {
  it('rises exactly at each threshold and never skips', () => {
    expect(tierForKnowledge(0, t)).toBe(0);
    m.knowledge.thresholds.forEach((k, i) => {
      expect(tierForKnowledge(k - 1, t)).toBe(i);
      expect(tierForKnowledge(k, t)).toBe(i + 1);
    });
    expect(tierForKnowledge(1e12, t)).toBe(m.tiers.length - 1);
  });
});

describe('advanceKnowledge', () => {
  it('decays without scholars, so the tier can slip back', () => {
    const k0 = m.knowledge.thresholds[0]!;
    let k = k0;
    for (let y = 0; y < 5; y++) k = advanceKnowledge(k, 0, m);
    expect(k).toBeLessThan(k0);
    expect(tierForKnowledge(k, t)).toBe(0);
  });
  it('grows with intelligent scholars and is never negative', () => {
    expect(advanceKnowledge(0, 128 * 10, m)).toBe(10 * m.knowledge.perScholarPoints);
    expect(advanceKnowledge(0, 255 * 10, m)).toBeGreaterThan(advanceKnowledge(0, 64 * 10, m));
    expect(advanceKnowledge(0, 0, m)).toBe(0);
  });
});

describe('practitioners', () => {
  it('target is 0 for an empty town and at least 1 otherwise', () => {
    expect(practitionerTarget(0, m)).toBe(0);
    expect(practitionerTarget(5, m)).toBe(1);
    expect(practitionerTarget(10_000, m)).toBe(
      Math.floor((10_000 * m.practitioners.perTownPermille) / 1000),
    );
  });
  it('roleSplit conserves the count and leaves closed roles empty', () => {
    for (let tier = 0; tier < m.tiers.length; tier++)
      for (let n = 0; n < 40; n++) {
        const s = roleSplit(n, tier, m);
        expect(s.reduce((a, b) => a + b, 0)).toBe(n);
        m.practitioners.roles.forEach((r, i) => {
          if (r.minTier > tier) expect(s[i]).toBe(0);
        });
      }
  });
  it('care is folk-only with no practitioners and full when covered', () => {
    expect(townCarePermille(0, 100, m)).toBe(m.practitioners.folkCarePermille);
    expect(townCarePermille(100, 100, m)).toBe(1000);
    expect(townCarePermille(0, 0, m)).toBe(m.practitioners.folkCarePermille);
    expect(townCarePermille(1, 100, m)).toBeGreaterThan(townCarePermille(0, 100, m));
  });
  it('negative efficacy (T2 childbirth) raises the hazard; vaccination removes pox', () => {
    expect(treated(1000, t, 2, t.keyChildbirth, 1000)).toBeGreaterThan(1000);
    expect(treated(1000, t, 5, t.efficacyKeys.indexOf('pox'), 1000)).toBe(0);
    expect(treated(1000, t, 0, t.keyAccident, 1000)).toBe(1000);
  });
});
