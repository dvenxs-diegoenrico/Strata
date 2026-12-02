import type { Rng } from '../kernel/rng/rng';
import { NEED_IDS, TRAIT_IDS, VALUE_IDS } from './dataSchemas';
import type { CompiledMind } from './compiled';

const NN = NEED_IDS.length;
const NV = VALUE_IDS.length;
const NT = TRAIT_IDS.length;
const RISK_APPETITE = TRAIT_IDS.indexOf('riskAppetite');

/** One agent's decision inputs in reusable typed arrays (filled from store columns; no per-agent objects). */
export interface AgentView {
  /** Urgency per NEED_IDS entry: 0 = satisfied .. 255 = desperate. */
  readonly urgency: Int32Array;
  readonly values: Int32Array;
  readonly traits: Int32Array;
  /** Quirk indices, -1 = none. */
  readonly quirks: Int32Array;
  /** Previous verb index, -1 = none. */
  lastVerb: number;
  /** 0 = miserable .. 255 = elated. */
  mood: number;
}
export const newAgentView = (): AgentView => ({
  urgency: new Int32Array(NN),
  values: new Int32Array(NV),
  traits: new Int32Array(NT),
  quirks: new Int32Array(3).fill(-1),
  lastVerb: -1,
  mood: 128,
});

/**
 * Utility of one verb for one agent, all in integers (DESIGN §4.6, rule 9: no float drift):
 * needs relief x urgency + values + trait fit (centred on 50) - risk x (1 - risk appetite) + habit + quirks.
 * Noise is added by the caller so scoring itself is pure.
 */
export function scoreVerb(c: CompiledMind, v: number, a: AgentView): number {
  const p = c.data.params.scoring;
  let s = c.base[v]! + Math.trunc((c.moodW[v]! * (255 - a.mood)) / p.needDivisor);
  for (let k = 0; k < NN; k++)
    s += Math.trunc((c.needW[v * NN + k]! * a.urgency[k]!) / p.needDivisor);
  for (let k = 0; k < NV; k++)
    s += Math.trunc((c.valueW[v * NV + k]! * a.values[k]!) / p.valueDivisor);
  for (let k = 0; k < NT; k++)
    s += Math.trunc((c.traitW[v * NT + k]! * (a.traits[k]! - 50)) / p.traitDivisor);
  const riskAppetite = a.traits[RISK_APPETITE]!;
  s -= Math.trunc((c.risk[v]! * (100 - riskAppetite)) / p.riskDivisor);
  if (a.lastVerb === v) s += p.habit;
  for (let q = 0; q < 3; q++) {
    const qi = a.quirks[q]!;
    if (qi >= 0) s += c.quirkBias[qi * c.verbCount + v]!;
  }
  return s;
}

/**
 * Scores `n` candidates (plus a seeded noise draw each, so twins differ) and returns the best verb, or the
 * second best when a blind-spot quirk applies. Needs n >= 1.
 */
export function chooseVerb(
  c: CompiledMind,
  a: AgentView,
  cands: Uint16Array,
  n: number,
  rng: Rng,
): number {
  const noise = c.data.params.scoring.noise;
  let best = -1;
  let bestScore = -1_000_000_000;
  let second = -1;
  let secondScore = -1_000_000_000;
  for (let j = 0; j < n; j++) {
    const v = cands[j]!;
    const s = scoreVerb(c, v, a) + (noise > 0 ? rng.nextRange(-noise, noise) : 0);
    if (s > bestScore) {
      second = best;
      secondScore = bestScore;
      best = v;
      bestScore = s;
    } else if (s > secondScore) {
      second = v;
      secondScore = s;
    }
  }
  let blind = false;
  for (let q = 0; q < 3; q++)
    if (a.quirks[q]! >= 0 && c.blindSpot[a.quirks[q]!] === 1) blind = true;
  return blind && second >= 0 ? second : best;
}
