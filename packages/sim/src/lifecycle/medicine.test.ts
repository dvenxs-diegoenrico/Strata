import { describe, expect, it } from 'vitest';
import { applyEfficacy } from './hazard';
import { efficacyPermille, staffedPermille, tierForKnowledge, townCarePermille } from './medicine';
import type { MedicineData } from './medicineData';
import { medicineFixture } from './mortalityFixtures';
import { parseMortalityData } from './mortalityData';
import { mortalityFixture } from './mortalityFixtures';

const m: MedicineData = parseMortalityData(mortalityFixture, medicineFixture).medicine;
const target = m.practitioners.perTownPermille;
const folk = m.practitioners.folkCarePermille;

describe('efficacyPermille', () => {
  it('reads the tier row, including negative entries', () => {
    expect(efficacyPermille(0, 'wound', m)).toBe(20);
    expect(efficacyPermille(2, 'childbirth', m)).toBe(-120);
    expect(efficacyPermille(5, 'pox', m)).toBe(1000);
  });
  it('throws for an unknown tier or key', () => {
    expect(() => efficacyPermille(7, 'wound', m)).toThrow(RangeError);
    expect(() => efficacyPermille(0, 'plague', m)).toThrow(RangeError);
  });
  it('negative efficacy raises the hazard (applyEfficacy integration)', () => {
    const e = efficacyPermille(2, 'childbirth', m);
    expect(applyEfficacy(10_000, e, 1000)).toBeGreaterThan(10_000);
    expect(applyEfficacy(10_000, e, 0)).toBe(10_000);
    expect(applyEfficacy(10_000, efficacyPermille(4, 'childbirth', m), 1000)).toBeLessThan(10_000);
  });
});

describe('tierForKnowledge', () => {
  it('is the highest tier whose threshold is met', () => {
    expect(tierForKnowledge(0, m)).toBe(0);
    expect(tierForKnowledge(199, m)).toBe(0);
    expect(tierForKnowledge(200, m)).toBe(1);
    expect(tierForKnowledge(2499, m)).toBe(2);
    expect(tierForKnowledge(1_000_000, m)).toBe(6);
  });
});

describe('townCarePermille', () => {
  it('a town without practitioners gets only folk care, at every tier', () => {
    for (let tier = 0; tier <= 6; tier++) expect(townCarePermille(0, 500, tier, m)).toBe(folk);
  });
  it('a town with nobody in it gets folk care', () => {
    expect(townCarePermille(3, 0, 3, m)).toBe(folk);
  });
  it('rises with practitioners per head and stays within folk..1000', () => {
    const pop = 1000;
    const half = townCarePermille((pop * target) / 2000, pop, 3, m);
    const full = townCarePermille((pop * target) / 1000, pop, 3, m);
    expect(half).toBeGreaterThan(folk);
    expect(full).toBeGreaterThan(half);
    expect(townCarePermille(10_000, pop, 3, m)).toBeLessThanOrEqual(1000);
    expect(townCarePermille(10_000, pop, 3, m)).toBe(1000);
  });
  it('is capped lower while the physician role is not yet staffed', () => {
    const pop = 1000;
    const big = pop; // far above target
    expect(staffedPermille(0, m)).toBe(900);
    expect(staffedPermille(2, m)).toBe(1000);
    expect(townCarePermille(big, pop, 0, m)).toBeLessThan(townCarePermille(big, pop, 2, m));
  });
});

describe('practitioner data fields', () => {
  it('has the town minimum and no unused capacity field', () => {
    expect(m.practitioners.minTownPopulation).toBe(50);
    expect(m.practitioners.minPerTown).toBe(1);
    expect('capacityPerPractitioner' in m.practitioners).toBe(false);
  });
});
