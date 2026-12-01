import type { MedicineData } from './medicineData';
import { applyEfficacy } from './hazard';
import { efficacyAt, type LifeTables } from './tables';

/** Highest tier whose unlock knowledge has been reached (T0 always). */
export function tierForKnowledge(knowledge: number, t: LifeTables): number {
  let tier = 0;
  for (let i = 1; i < t.tierKnowledge.length; i++) {
    if (knowledge >= t.tierKnowledge[i]!) tier = i;
    else break;
  }
  return tier;
}

/**
 * One year of knowledge: decay first (a share is forgotten), then this year's scholarship is added.
 * `scholarIntelligence` is the summed intelligence (0-255 each) of everyone who studied this year;
 * an average scholar (128) adds `perScholarPoints`. Integer, never negative.
 */
export function advanceKnowledge(
  knowledge: number,
  scholarIntelligence: number,
  m: MedicineData,
): number {
  const kept = knowledge - Math.floor((knowledge * m.knowledge.decayPermillePerYear) / 1000);
  const gained = Math.floor((scholarIntelligence * m.knowledge.perScholarPoints) / 128);
  return Math.max(0, kept + gained);
}

/** Practitioners a town of this size supports (0 for an empty town, at least 1 otherwise when the share allows any). */
export function practitionerTarget(population: number, m: MedicineData): number {
  if (population <= 0 || m.practitioners.perTownPermille === 0) return 0;
  return Math.max(1, Math.floor((population * m.practitioners.perTownPermille) / 1000));
}

/** How many of `count` practitioners fill each role at this tier (roles below their minTier get none; leftovers go to the first open role). */
export function roleSplit(count: number, tier: number, m: MedicineData): number[] {
  const roles = m.practitioners.roles;
  const open = roles.map((r) => r.minTier <= tier);
  const weight = roles.reduce((a, r, i) => a + (open[i] ? r.weightPermille : 0), 0);
  const out = roles.map(() => 0);
  if (weight === 0 || count <= 0) return out;
  let used = 0;
  roles.forEach((r, i) => {
    if (!open[i]) return;
    out[i] = Math.floor((count * r.weightPermille) / weight);
    used += out[i];
  });
  const first = open.indexOf(true);
  out[first] = out[first]! + (count - used);
  return out;
}

/**
 * Share of tier efficacy a town's sick actually receive, permille.
 * Folk care (`folkCarePermille`) is always there; practitioners cover `capacityPerPractitioner` people each
 * and lift the covered share to full care. 0 population -> folk care.
 */
export function townCarePermille(
  practitioners: number,
  population: number,
  m: MedicineData,
): number {
  const folk = m.practitioners.folkCarePermille;
  if (population <= 0) return folk;
  const covered = Math.min(
    1000,
    Math.floor((practitioners * m.practitioners.capacityPerPractitioner * 1000) / population),
  );
  return folk + Math.floor(((1000 - folk) * covered) / 1000);
}

/** A hazard after the town's care at its tier for an efficacy key (negative efficacy raises it). */
export const treated = (
  ppm: number,
  t: LifeTables,
  tier: number,
  key: number,
  carePermille: number,
): number => applyEfficacy(ppm, efficacyAt(t, tier, key), carePermille);
