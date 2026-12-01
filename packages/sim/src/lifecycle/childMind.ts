import type { Rng } from '../kernel/rng/rng';
import type { CompiledMind } from '../mind/compiled';
import { TRAIT_IDS, VALUE_IDS } from '../mind/dataSchemas';
import { drawMind } from '../mind/genesis';
import type { MindSeed } from '../mind/genesis';

type Mind = MindSeed['mind'];

/** floor((a * share + b * (1000 - share)) / 1000): integer blend, share in permille. */
const mix = (a: number, b: number, share: number): number =>
  Math.floor((a * share + b * (1000 - share)) / 1000);

/**
 * A child's mind (spec 5.3/5.7). Starts from a full fresh `drawMind` (so the day offset, quirks and the
 * stream consumption are exactly those of an unrelated person), then pulls the personality traits toward
 * the parents' mean by `heritabilityPermille`, and the values toward it by `valueDriftPermille` (the
 * household culture the child grows up in). Values stay in 0..100 because both inputs do. Quirks stay random.
 */
export function drawChildMind(
  c: CompiledMind,
  rng: Rng,
  mother: Mind,
  father: Mind,
  heritabilityPermille: number,
  valueDriftPermille = 500,
): MindSeed {
  const fresh = drawMind(c, rng);
  const mind: Record<string, number> = { ...fresh.mind };
  for (const id of TRAIT_IDS)
    mind[id] = mix(
      Math.floor(((mother[id] ?? 50) + (father[id] ?? 50)) / 2),
      fresh.mind[id] ?? 50,
      heritabilityPermille,
    );
  for (const id of VALUE_IDS) {
    const k = `v_${id}`;
    mind[k] = mix(
      Math.floor(((mother[k] ?? 50) + (father[k] ?? 50)) / 2),
      fresh.mind[k] ?? 50,
      valueDriftPermille,
    );
  }
  return { mind, psyche: fresh.psyche };
}
