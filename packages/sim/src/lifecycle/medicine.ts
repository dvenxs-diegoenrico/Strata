import type { MedicineData } from './medicineData';

/** Efficacy (permille, may be negative) of care at `tier` for efficacy `key`. The schema guarantees every tier covers every key. */
export function efficacyPermille(tier: number, key: string, m: MedicineData): number {
  const row = m.tiers[tier];
  if (row === undefined) throw new RangeError(`medicine: no tier ${String(tier)}`);
  const v = row.efficacyPermille[key];
  if (v === undefined) throw new RangeError(`medicine: no efficacy key '${key}'`);
  return v;
}

/** Highest tier whose knowledge threshold is met (no hysteresis: the tier follows the knowledge up and down). */
export function tierForKnowledge(knowledge: number, m: MedicineData): number {
  let tier = 0;
  for (const [i, threshold] of m.knowledge.thresholds.entries()) {
    if (knowledge >= threshold) tier = i + 1;
  }
  return tier;
}

/** Share (permille) of practitioner roles that are staffed at `tier` (a physician exists only from its minTier). */
export function staffedPermille(tier: number, m: MedicineData): number {
  let sum = 0;
  for (const r of m.practitioners.roles) if (r.minTier <= tier) sum += r.weightPermille;
  return sum;
}

/**
 * Care a town's households get, permille. No practitioners: only the folk care (spec 5.10 fallback). Otherwise
 * folk care plus the rest scaled by coverage = practitioners per head against the data's target ratio
 * (capped at 1), times the share of roles staffed at this tier. Integer arithmetic, one floor per step.
 */
export function townCarePermille(
  capacity: number,
  population: number,
  tier: number,
  m: MedicineData,
): number {
  const { folkCarePermille: folk, perTownPermille: target } = m.practitioners;
  if (capacity <= 0 || population <= 0 || target <= 0) return folk;
  const coverage = Math.min(1000, Math.floor((capacity * 1_000_000) / (population * target)));
  const staffed = Math.floor((coverage * staffedPermille(tier, m)) / 1000);
  return Math.min(1000, folk + Math.floor(((1000 - folk) * staffed) / 1000));
}
