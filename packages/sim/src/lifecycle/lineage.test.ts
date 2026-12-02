import { describe, expect, it } from 'vitest';
import { EntityAllocator } from '../kernel/entity/allocator';
import { ComponentStore } from '../kernel/store/componentStore';
import { GENE_IDS } from './dataSchemas';
import type { GeneRow } from './genes';
import {
  EPOCH_TICKS,
  addLineage,
  ageYears,
  ancestorsOf,
  childrenOf,
  generationDepth,
  longestDescent,
} from './lineage';
import { createLifeTokens } from './schema';

const genes = Object.fromEntries(GENE_IDS.map((g) => [g, 100])) as GeneRow;

function build(capacity = 64) {
  const alloc = new EntityAllocator(capacity);
  alloc.allocate(); // id 0 is the founder sentinel, never a lineage record
  const store = new ComponentStore('lineage', createLifeTokens(['x'], []).lineage.spec, alloc);
  const add = (mother: number, father: number, sex = 0) =>
    addLineage(() => alloc.allocate(), store, {
      mother,
      father,
      birthTick: EPOCH_TICKS,
      sex,
      house: 0,
      genes,
    });
  return { alloc, store, add };
}

describe('lineage queries', () => {
  it('four generations: depth, longest descent, children sorted', () => {
    const { store, add } = build();
    const g1 = add(0, 0);
    const g1b = add(0, 0);
    const g2 = add(g1, g1b);
    const g2b = add(g1, 0);
    const g3 = add(g2, 0);
    const g4 = add(g3, g2b);
    expect(generationDepth(store, g1)).toBe(1);
    expect(generationDepth(store, g4)).toBe(4);
    const g3x = add(g2, 0);
    expect(generationDepth(store, g3x)).toBe(3);
    expect(longestDescent(store)).toEqual({ root: g1, generations: 4 });
    expect(childrenOf(store, g1)).toEqual([g2, g2b].sort((a, b) => a - b));
    expect(childrenOf(store, g4)).toEqual([]);
    expect(ancestorsOf(store, g4, 1)).toEqual([g2b, g3].sort((a, b) => a - b));
    expect(ancestorsOf(store, g4, 10)).toHaveLength(5);
  });
  it('twelve generations iterate without recursion', () => {
    const { store, add } = build(256);
    let prev: number = 0;
    for (let i = 0; i < 200; i++) prev = add(prev, 0);
    expect(generationDepth(store, prev)).toBe(200);
    expect(longestDescent(store).generations).toBe(200);
  });
  it('ageYears uses the epoch offset', () => {
    expect(ageYears(EPOCH_TICKS, 8064 * 3 + 10)).toBe(3);
    expect(ageYears(EPOCH_TICKS - 8064 * 40, 0)).toBe(40);
  });
  it('archive records survive the despawn of the person they describe', () => {
    const { alloc, store, add } = build();
    const rec = add(0, 0, 1);
    const person = alloc.allocate();
    const vita = new ComponentStore('vita', createLifeTokens(['x'], []).vita.spec, alloc);
    vita.add(person, { lineage: rec });
    expect(vita.get(person, 'lineage')).toBe(rec);
    vita.remove(person);
    alloc.free(person);
    const next = alloc.allocate();
    expect(next).not.toBe(rec);
    expect(store.has(rec)).toBe(true);
    expect(store.count).toBe(1);
    expect(store.get(rec, 'sex')).toBe(1);
    expect(store.get(rec, 'birthTick')).toBe(EPOCH_TICKS);
    expect(store.get(rec, GENE_IDS[0])).toBe(100);
    expect(alloc.isAlive(rec)).toBe(true);
  });
  it('refuses entity id 0, which means no parent', () => {
    const alloc = new EntityAllocator(8);
    const store = new ComponentStore('lineage', createLifeTokens(['x'], []).lineage.spec, alloc);
    expect(() =>
      addLineage(() => alloc.allocate(), store, {
        mother: 0,
        father: 0,
        birthTick: EPOCH_TICKS,
        sex: 0,
        house: 0,
        genes,
      }),
    ).toThrow(RangeError);
  });
});
