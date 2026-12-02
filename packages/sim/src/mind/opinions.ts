import type { Columns, Dtype } from '../kernel/store/columns';
import { OPINION_SLOTS, OPINION_VAL, OPINION_WHO } from './schema';

/** Any psyche column set (opinion columns only are used here). */
type Cols = Columns<Record<string, Dtype>>;

const who = (c: Cols, k: number): Float64Array => c[OPINION_WHO[k]!] as Float64Array;
const val = (c: Cols, k: number): Int8Array => c[OPINION_VAL[k]!] as Int8Array;

/** Opinion of `other` held by person at index `i` (0 if none). */
export function opinionOf(c: Cols, i: number, other: number): number {
  for (let k = 0; k < OPINION_SLOTS; k++) if (who(c, k)[i] === other) return val(c, k)[i]!;
  return 0;
}

/**
 * Moves the opinion of `other` by `delta` (clamped to -100..100). A full table evicts the weakest feeling
 * (smallest |value|, lowest slot on ties), so iteration and eviction never depend on hash order.
 * Returns [before, after].
 */
export function adjustOpinion(
  c: Cols,
  i: number,
  other: number,
  delta: number,
): readonly [number, number] {
  if (!(other > 0)) throw new RangeError('adjustOpinion: other must be a live entity id');
  let slot = -1;
  let empty = -1;
  let weakest = 0;
  let weakestAbs = 1000;
  for (let k = 0; k < OPINION_SLOTS; k++) {
    const w = who(c, k)[i]!;
    if (w === other) {
      slot = k;
      break;
    }
    if (w === 0) {
      if (empty < 0) empty = k;
    } else {
      const a = Math.abs(val(c, k)[i]!);
      if (a < weakestAbs) {
        weakestAbs = a;
        weakest = k;
      }
    }
  }
  if (slot < 0) {
    slot = empty >= 0 ? empty : weakest;
    who(c, slot)[i] = other;
    val(c, slot)[i] = 0;
  }
  const before = val(c, slot)[i]!;
  const after = Math.max(-100, Math.min(100, before + delta));
  val(c, slot)[i] = after;
  if (after === 0) who(c, slot)[i] = 0;
  return [before, after];
}

/**
 * Weekly upkeep: feelings fade toward 0 by `fade`, and entries about people who are gone (`isAlive` false) are dropped.
 */
export function fadeOpinions(
  c: Cols,
  i: number,
  fade: number,
  isAlive: (id: number) => boolean,
): void {
  for (let k = 0; k < OPINION_SLOTS; k++) {
    const w = who(c, k)[i]!;
    if (w === 0) continue;
    const v = val(c, k)[i]!;
    const next = v > 0 ? Math.max(0, v - fade) : Math.min(0, v + fade);
    if (next === 0 || !isAlive(w)) {
      who(c, k)[i] = 0;
      val(c, k)[i] = 0;
    } else val(c, k)[i] = next;
  }
}

/** Opinions sorted by (who ascending) for deterministic display. */
export function listOpinions(
  c: Cols,
  i: number,
): { readonly who: number; readonly value: number }[] {
  const out: { who: number; value: number }[] = [];
  for (let k = 0; k < OPINION_SLOTS; k++) {
    const w = who(c, k)[i]!;
    if (w !== 0) out.push({ who: w, value: val(c, k)[i]! });
  }
  return out.sort((a, b) => a.who - b.who);
}
