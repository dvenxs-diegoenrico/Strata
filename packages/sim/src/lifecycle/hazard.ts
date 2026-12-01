import type { Rng } from '../kernel/rng/rng';

/** Parts per million: the integer probability unit for every lifecycle hazard. */
export const PPM = 1_000_000;

/** Per-year permille risk -> integer ppm per day (336-day year), floored. */
export function hazardPpmPerDay(perYearPermille: number): number {
  return Math.floor((perYearPermille * 1000) / 336);
}

/** Scale a ppm hazard by a permille factor; integer, never negative. */
export function modify(ppm: number, factorPermille: number): number {
  return Math.max(0, Math.floor((ppm * factorPermille) / 1000));
}

/**
 * Reduce a hazard by treatment: ppm * (1000 - efficacy*care/1000) / 1000, floored.
 * Negative efficacy raises the hazard; the result is never negative.
 */
export function applyEfficacy(ppm: number, efficacyPermille: number, carePermille: number): number {
  const reduction = Math.trunc((efficacyPermille * carePermille) / 1000);
  return Math.max(0, Math.floor((ppm * (1000 - reduction)) / 1000));
}

/** True with probability ppm / 1_000_000. Always consumes exactly one draw. */
export function roll(rng: Rng, ppm: number): boolean {
  return rng.nextRange(0, PPM - 1) < ppm;
}
