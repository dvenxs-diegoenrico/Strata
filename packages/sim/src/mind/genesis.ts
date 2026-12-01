import type { EntityId } from '../kernel/entity/entityId';
import type { Rng } from '../kernel/rng/rng';
import type { World } from '../kernel/world/world';
import type { CompiledMind } from './compiled';
import { MAX_QUIRKS, OWN_NEED_IDS, TRAIT_IDS, VALUE_IDS } from './dataSchemas';
import type { MindTokens } from './schema';

export const GENESIS_STREAM = 'mind.genesis';

/** Row of initial values for one new mind + psyche (plain numbers; the caller writes them to the stores). */
export interface MindSeed {
  readonly mind: Record<string, number>;
  readonly psyche: Record<string, number>;
}

/** Roughly bell-shaped 0..100 from three flat draws (integer math only). */
const bell = (rng: Rng): number =>
  Math.min(100, rng.nextRange(0, 34) + rng.nextRange(0, 34) + rng.nextRange(0, 34));
/** Triangular 0..100: values skew mid-range with the odd strong conviction. */
const tri = (rng: Rng): number => Math.trunc((rng.nextRange(0, 100) + rng.nextRange(0, 100)) / 2);

/**
 * Draws one person. Draw order is fixed (dayOffset, traits, values, quirk count, quirks) so a person's mind is a
 * pure function of the stream position. Heritability and childhood shaping come with the lifecycle (M5).
 */
export function drawMind(c: CompiledMind, rng: Rng): MindSeed {
  const mind: Record<string, number> = { dayOffset: rng.nextRange(0, 6) };
  for (const id of TRAIT_IDS) mind[id] = bell(rng);
  for (const id of VALUE_IDS) mind[`v_${id}`] = tri(rng);
  const cum = c.data.params.genesis.quirkCountCumulativePermille;
  const roll = rng.nextRange(0, 999);
  const count = Math.min(MAX_QUIRKS, roll < cum[0] ? 0 : roll < cum[1] ? 1 : roll < cum[2] ? 2 : 3);
  const taken: number[] = [];
  for (let k = 0; k < count && taken.length < c.quirkCount; k++) {
    let q = rng.nextInt(c.quirkCount);
    while (taken.includes(q)) q = (q + 1) % c.quirkCount;
    taken.push(q);
    mind[`quirk${k}`] = q + 1;
  }
  const needs = c.data.params.needs;
  const psyche: Record<string, number> = { mood: 200, lastVerb: 0 };
  for (const id of OWN_NEED_IDS) psyche[id] = needs[id].start;
  return { mind, psyche };
}

/** Gives every person that has no mind yet one, in ascending entity order. Used by world generation. */
export function seedMinds(
  world: World,
  c: CompiledMind,
  t: MindTokens,
  persons: readonly EntityId[],
): void {
  const rng = world.rng.stream(GENESIS_STREAM);
  const minds = world.store(t.mind);
  const psyches = world.store(t.psyche);
  for (const id of persons) {
    const s = drawMind(c, rng);
    minds.add(id, s.mind);
    psyches.add(id, s.psyche);
  }
}
