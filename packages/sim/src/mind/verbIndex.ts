import { OWN_NEED_IDS } from './dataSchemas';
import type { CompiledMind } from './compiled';

export const KEY_PLACE = 'place:town';
/** Scratch buffer for the key order (single-threaded, fully rewritten on every call). */
const ORDER = new Int32Array(5);
export const KEY_ROLE = 'role:villager';
export const NEED_KEYS = ['need:hunger', ...OWN_NEED_IDS.map((n) => `need:${n}`)] as const;

/**
 * Gathers decision candidates from the verb index: the union of verbs under the agent's active keys, in key
 * priority order, never more than `cap` (DESIGN §15.9: an agent never scans the whole catalog).
 * `urgency[k]` is 0 when need k (NEED_IDS order) is fine; keys with urgency > 0 are active.
 * Writes verb indices into `out` and returns how many.
 */
export function gatherCandidates(
  c: CompiledMind,
  urgency: ArrayLike<number>,
  cap: number,
  out: Uint16Array,
  seen: Uint8Array,
): number {
  // order need keys by urgency desc, index asc (selection over 5 items; no sort call needed)
  const order = ORDER;
  for (let a = 0; a < 5; a++) order[a] = a;
  for (let a = 0; a < 5; a++) {
    let best = a;
    for (let b = a + 1; b < 5; b++) if (urgency[order[b]!]! > urgency[order[best]!]!) best = b;
    const t = order[a]!;
    order[a] = order[best]!;
    order[best] = t;
  }
  let n = 0;
  const take = (key: string): void => {
    const list = c.index.get(key);
    if (list === undefined) return;
    for (let j = 0; j < list.length && n < cap; j++) {
      const v = list[j]!;
      if (seen[v] === 0) {
        seen[v] = 1;
        out[n++] = v;
      }
    }
  };
  for (const k of order) if (urgency[k]! > 0) take(NEED_KEYS[k]!);
  take(KEY_PLACE);
  take(KEY_ROLE);
  for (let j = 0; j < n; j++) seen[out[j]!] = 0;
  return n;
}
