/**
 * Pure hazard modifiers shared by mortality, conditions and births. All return a factor in permille
 * (1000 = no change), integer, never negative, and are total for any u8 gene / hunger input.
 */

/** Linear ramp from 1000 at `above` to `atMax` at 255; flat below `above`. */
export function hungerFactor(hunger: number, above: number, atMaxPermille: number): number {
  if (hunger <= above || above >= 255) return 1000;
  const h = Math.min(255, hunger);
  return Math.max(0, 1000 + Math.floor(((atMaxPermille - 1000) * (h - above)) / (255 - above)));
}

/**
 * Gene effect centred on 128: at 255 the factor is 1000 - maxPermille, at 0 it is 1000 + maxPermille.
 * Use for "reduction at gene 255" data (constitution vs sickness, athleticism vs accidents).
 */
export function geneReduction(gene: number, maxPermille: number): number {
  const g = Math.max(1, Math.min(255, gene)); // 1..255 is symmetric about 128: gene 0 must not overshoot
  return Math.max(0, 1000 - Math.trunc((maxPermille * (g - 128)) / 127));
}

/** Gene bonus centred on 128: +maxPermille at 255, -maxPermille at 0 (labour yield, recovery). */
export function geneBonus(gene: number, maxPermille: number): number {
  const g = Math.max(1, Math.min(255, gene));
  return Math.max(0, 1000 + Math.trunc((maxPermille * (g - 128)) / 127));
}

/**
 * Stress from low mood: 1000 at or above `belowMood`, then `perMoodPermille` more per mood point below it,
 * capped at `maxPermille` extra. Raises sickness onset (spec 5.10); bereavement lowers mood.
 */
export function stressFactor(
  mood: number,
  belowMood: number,
  perMoodPermille: number,
  maxPermille: number,
): number {
  if (mood >= belowMood) return 1000;
  return 1000 + Math.min(maxPermille, (belowMood - Math.max(0, mood)) * perMoodPermille);
}

/**
 * Crowding: 1000 up to `abovePermille` of capacity, rising linearly to `atDoublePermille` at twice that,
 * and continuing on the same slope beyond (capped at 10x so a collapsed-capacity town stays finite).
 */
export function crowdingFactor(
  population: number,
  capacity: number,
  abovePermille: number,
  atDoublePermille: number,
): number {
  if (capacity <= 0 || abovePermille <= 0) return Math.min(10_000, atDoublePermille);
  const load = Math.floor((population * 1000) / capacity);
  if (load <= abovePermille) return 1000;
  const over = Math.min(load - abovePermille, abovePermille * 20);
  return Math.max(
    0,
    Math.min(10_000, 1000 + Math.floor(((atDoublePermille - 1000) * over) / abovePermille)),
  );
}

/** Wealth rank 0..1000 (0 poorest, 1000 richest) -> 1000 - reduction * rank / 1000. */
export const wealthFactor = (rankPermille: number, reductionPermille: number): number =>
  1000 - Math.floor((reductionPermille * Math.max(0, Math.min(1000, rankPermille))) / 1000);

/** Multiply permille factors onto a ppm hazard with one floor per step; clamps to [0, 1e6]. */
export function scaleHazard(ppm: number, ...factors: number[]): number {
  let v = ppm;
  for (const f of factors) v = Math.floor((v * f) / 1000);
  return Math.max(0, Math.min(1_000_000, v));
}
