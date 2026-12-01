import fc from 'fast-check';
import { describe, expect, it } from 'vitest';
import { createMindTokens, OPINION_SLOTS } from './schema';
import { ComponentStore } from '../kernel/store/componentStore';
import { EntityAllocator } from '../kernel/entity/allocator';
import { adjustOpinion, fadeOpinions, listOpinions, opinionOf } from './opinions';

function table() {
  const alloc = new EntityAllocator(64);
  const t = createMindTokens(['work']);
  const store = new ComponentStore('psyche', t.psyche.spec, alloc);
  const id = alloc.allocate();
  store.add(id);
  return { cols: store.columns, i: 0 };
}

describe('opinions: a sparse, capped, deterministic table', () => {
  it('accumulates, clamps and clears at zero', () => {
    const { cols, i } = table();
    expect(adjustOpinion(cols, i, 7, 30)).toEqual([0, 30]);
    expect(adjustOpinion(cols, i, 7, 90)).toEqual([30, 100]);
    expect(opinionOf(cols, i, 7)).toBe(100);
    expect(adjustOpinion(cols, i, 7, -200)).toEqual([100, -100]);
    expect(adjustOpinion(cols, i, 7, 100)).toEqual([-100, 0]);
    expect(listOpinions(cols, i)).toEqual([]);
    expect(opinionOf(cols, i, 7)).toBe(0);
  });
  it('a full table evicts the weakest feeling, lowest slot on ties', () => {
    const { cols, i } = table();
    for (let k = 1; k <= OPINION_SLOTS; k++) adjustOpinion(cols, i, k, k === 3 ? 2 : 10 + k);
    adjustOpinion(cols, i, 99, 5);
    expect(opinionOf(cols, i, 3)).toBe(0); // the 2-point acquaintance was forgotten
    expect(opinionOf(cols, i, 99)).toBe(5);
    expect(listOpinions(cols, i)).toHaveLength(OPINION_SLOTS);
  });
  it('lists sorted by id regardless of insertion order', () => {
    const { cols, i } = table();
    for (const who of [9, 3, 5]) adjustOpinion(cols, i, who, who);
    expect(listOpinions(cols, i).map((o) => o.who)).toEqual([3, 5, 9]);
  });
  it('fades toward zero and forgets the dead', () => {
    const { cols, i } = table();
    adjustOpinion(cols, i, 4, 3);
    adjustOpinion(cols, i, 5, -40);
    adjustOpinion(cols, i, 6, 40);
    fadeOpinions(cols, i, 1, (id) => id !== 6);
    expect(opinionOf(cols, i, 4)).toBe(2);
    expect(opinionOf(cols, i, 5)).toBe(-39);
    expect(opinionOf(cols, i, 6)).toBe(0);
  });
  it('invariants hold under random operations; the same script gives the same table (property)', () => {
    const op = fc.record({
      who: fc.integer({ min: 1, max: 20 }),
      d: fc.integer({ min: -60, max: 60 }),
    });
    fc.assert(
      fc.property(fc.array(op, { maxLength: 80 }), (ops) => {
        const a = table();
        const b = table();
        for (const o of ops) {
          adjustOpinion(a.cols, 0, o.who, o.d);
          adjustOpinion(b.cols, 0, o.who, o.d);
        }
        const la = listOpinions(a.cols, 0);
        expect(la).toEqual(listOpinions(b.cols, 0));
        expect(la.length).toBeLessThanOrEqual(OPINION_SLOTS);
        expect(new Set(la.map((o) => o.who)).size).toBe(la.length);
        for (const o of la) expect(Math.abs(o.value)).toBeLessThanOrEqual(100);
        for (const o of la) expect(o.value).not.toBe(0);
      }),
      { numRuns: 200 },
    );
  });
});
