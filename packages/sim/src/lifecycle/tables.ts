import { CAL } from '../kernel/clock/calendar';
import { STAGE_IDS, stageOf } from './dataSchemas';
import type { LifeData } from './lifeData';
import { PPM, applyEfficacy } from './hazard';

/** Ages are whole years 0..MAX_AGE; every per-age table has MAX_AGE + 1 entries (index = age, clamped). */
export const MAX_AGE = 130;
const AGES = MAX_AGE + 1;

/**
 * Exact per-day hazard (ppm) whose compounding over a 336-day year gives the yearly risk:
 * the largest d with (1 - d/1e6)^336 >= 1 - perYear/1000, i.e. 1 - (1 - p)^(1/336) floored.
 *
 * `hazardPpmPerDay` (p / 336) is the small-rate approximation; it under-delivers the yearly rate as p grows
 * (a 550 permille old-age band would only kill ~42% a year). Tables use this compounded value instead so data
 * means what it says. Only `*` and comparisons are used (IEEE-exact, so deterministic across engines);
 * it runs once per table entry at definition time, never per tick.
 */
export function dailyPpmFromYearlyPermille(perYearPermille: number): number {
  return periodPpmFromYearlyPermille(perYearPermille, CAL.daysPerYear);
}

/** Per-period chance (ppm) that compounds to the yearly risk over `periods` rolls a year (336 daily, 48 weekly). */
export function periodPpmFromYearlyPermille(perYearPermille: number, periods: number): number {
  if (perYearPermille <= 0) return 0;
  if (perYearPermille >= 1000) return PPM;
  const target = 1 - perYearPermille / 1000;
  let lo = 0;
  let hi = PPM;
  while (hi - lo > 1) {
    const mid = Math.floor((lo + hi) / 2);
    let acc = 1;
    let p = 1 - mid / PPM;
    for (let e = periods; e > 0; e >>= 1) {
      if (e & 1) acc *= p;
      p *= p;
    }
    if (acc >= target) lo = mid;
    else hi = mid;
  }
  return lo;
}

/**
 * Everything the daily life systems look up, precomputed once from data (pure, deterministic).
 * Per-tick work becomes table indexing: no band scans, no interpolation, no per-person allocation.
 */
export interface LifeTables {
  /** Cause id -> index into `causeIds` (the value stored in `lineage.cause`, +1 so 0 = alive). */
  readonly causeIds: readonly string[];
  readonly causeIndex: ReadonlyMap<string, number>;
  /** Stage index for each age. */
  readonly stageOfAge: Uint8Array;
  /** Daily death hazard (ppm) by age for the banded causes. */
  readonly oldAgeDaily: Int32Array;
  readonly infantDaily: Int32Array;
  readonly accidentDaily: Int32Array;
  /** Mother's death risk per birth (ppm) by her age; multiply by the parity factor. */
  readonly childbirthPerBirth: Int32Array;
  /** Parity factor (permille) for first, second-third, fourth+ births. */
  readonly parityFactor: readonly [number, number, number];
  /**
   * Daily conception chance (ppm) by the woman's age: the fertility curve is a chance per 28-day month
   * (linear interpolation by age), compounded to the daily chance that gives it over a month.
   */
  readonly conceptionDaily: Int32Array;
  /** Newborn's risk of dying at birth (ppm): normally, and when the mother died in childbirth. */
  readonly infantPerBirth: number;
  readonly infantMotherLost: number;
  /** Illness ids in data order; `condition.illness` stores index + 1. */
  readonly illnessIds: readonly string[];
  /** Daily onset (ppm) per illness, stage and season: [illness][stage * 4 + season]. */
  readonly onsetDaily: readonly Int32Array[];
  /** Efficacy key index for each illness (into `efficacyKeys`). */
  readonly illnessEfficacyKey: Uint8Array;
  readonly efficacyKeys: readonly string[];
  /** efficacy[tier * keys + key], permille, may be negative. */
  readonly efficacy: Int16Array;
  /** Sanitation permille by tier (may be negative). */
  readonly sanitation: Int16Array;
  /** Knowledge needed for each tier (index 0 = T0 = 0). */
  readonly tierKnowledge: Float64Array;
  readonly keyChildbirth: number;
  readonly keyAccident: number;
  readonly keyInfant: number;
}

export function compileLifeTables(life: LifeData): LifeTables {
  const { mortality: m, medicine: med, lifecycle } = life;
  const causeIds = m.causes.map((c) => c.id);
  const causeIndex = new Map(causeIds.map((id, i) => [id, i] as const));

  const stageOfAge = new Uint8Array(AGES);
  for (let a = 0; a < AGES; a++) stageOfAge[a] = stageOf(a, lifecycle);

  const banded = (cause: string): Int32Array => {
    const out = new Int32Array(AGES);
    const memo = new Map<number, number>();
    for (const b of m.bands) {
      if (b.cause !== cause) continue;
      let ppm = memo.get(b.perYearPermille);
      if (ppm === undefined) {
        ppm = dailyPpmFromYearlyPermille(b.perYearPermille);
        memo.set(b.perYearPermille, ppm);
      }
      for (let a = b.fromAge; a < Math.min(b.toAge, AGES); a++) out[a] = ppm;
    }
    return out;
  };

  const childbirthPerBirth = new Int32Array(AGES);
  for (const b of m.childbirth.ageBands)
    for (let a = b.fromAge; a < Math.min(b.toAge, AGES); a++)
      childbirthPerBirth[a] = b.perBirthPermille * 1000;

  const conceptionDaily = new Int32Array(AGES);
  const curve = lifecycle.fertility.map((p) => ({
    age: p.age,
    perYearPermille: p.perMonthPermille,
  }));
  const monthlyMemo = new Map<number, number>();
  for (let a = 0; a < AGES; a++) {
    const monthly = interpolate(curve, a);
    let ppm = monthlyMemo.get(monthly);
    if (ppm === undefined) {
      ppm = periodPpmFromYearlyPermille(monthly, CAL.daysPerMonth);
      monthlyMemo.set(monthly, ppm);
    }
    conceptionDaily[a] = ppm;
  }

  const efficacyKeys = med.efficacyKeys;
  const keyIdx = new Map(efficacyKeys.map((k, i) => [k, i] as const));
  const onsetDaily = m.illnesses.map((il) => {
    const out = new Int32Array(STAGE_IDS.length * 4);
    for (let s = 0; s < STAGE_IDS.length; s++) {
      const base = dailyPpmFromYearlyPermille(il.onsetPerYearPermille[s]!);
      for (let season = 0; season < 4; season++)
        out[s * 4 + season] = Math.floor((base * il.seasonWeights[season]!) / 1000);
    }
    return out;
  });
  const illnessEfficacyKey = Uint8Array.from(
    m.illnesses.map((il) => keyIdx.get(il.causeEfficacyKey)!),
  );

  const tiers = med.tiers.length;
  const efficacy = new Int16Array(tiers * efficacyKeys.length);
  const sanitation = new Int16Array(tiers);
  const tierKnowledge = new Float64Array(tiers);
  med.tiers.forEach((t, ti) => {
    sanitation[ti] = t.sanitation;
    tierKnowledge[ti] = t.unlockKnowledge;
    efficacyKeys.forEach((k, ki) => {
      efficacy[ti * efficacyKeys.length + ki] = t.efficacyPermille[k]!;
    });
  });

  return {
    causeIds,
    causeIndex,
    stageOfAge,
    oldAgeDaily: banded('old_age'),
    infantDaily: banded('infant'),
    accidentDaily: banded('accident'),
    childbirthPerBirth,
    parityFactor: m.childbirth.parityFactorPermille,
    conceptionDaily,
    infantPerBirth: m.childbirth.infantPerBirthPermille * 1000,
    infantMotherLost: m.childbirth.infantMotherLostPermille * 1000,
    illnessIds: m.illnesses.map((il) => il.id),
    onsetDaily,
    illnessEfficacyKey,
    efficacyKeys,
    efficacy,
    sanitation,
    tierKnowledge,
    keyChildbirth: keyIdx.get('childbirth')!,
    keyAccident: keyIdx.get('accident')!,
    keyInfant: keyIdx.get('infant')!,
  };
}

/** Integer linear interpolation of a strictly ascending {age, permille} curve; flat outside its ends. */
export function interpolate(
  curve: readonly { age: number; perYearPermille: number }[],
  age: number,
): number {
  const first = curve[0]!;
  const last = curve[curve.length - 1]!;
  if (age <= first.age) return first.perYearPermille;
  if (age >= last.age) return last.perYearPermille;
  for (let i = 1; i < curve.length; i++) {
    const b = curve[i]!;
    if (age > b.age) continue;
    const a = curve[i - 1]!;
    return (
      a.perYearPermille +
      Math.floor(((b.perYearPermille - a.perYearPermille) * (age - a.age)) / (b.age - a.age))
    );
  }
  return last.perYearPermille;
}

/** Table lookup with the age clamped to 0..MAX_AGE. */
export const atAge = (table: Int32Array | Uint8Array, ageYears: number): number =>
  table[ageYears < 0 ? 0 : ageYears > MAX_AGE ? MAX_AGE : ageYears]!;

/** Efficacy (permille) of care at a tier for an efficacy key index. */
export const efficacyAt = (t: LifeTables, tier: number, key: number): number =>
  t.efficacy[tier * t.efficacyKeys.length + key]!;

/** A hazard after a town's care at a tier for an efficacy key (negative efficacy raises it). */
export const treated = (
  ppm: number,
  t: LifeTables,
  tier: number,
  key: number,
  carePermille: number,
): number => applyEfficacy(ppm, efficacyAt(t, tier, key), carePermille);
