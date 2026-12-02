import { describe, expect, it } from 'vitest';
import { EntityAllocator } from '../entity/allocator';
import { idIndex } from '../entity/entityId';
import { BinaryReader, BinaryWriter } from '../snapshot/binary';
import { ComponentStore } from './componentStore';

const spec = { a: 'i32', b: 'f64', c: 'u8' } as const;
const setup = (cap = 16) => {
  const alloc = new EntityAllocator(cap);
  return { alloc, store: new ComponentStore('t', spec, alloc) };
};
const collect = (s: ComponentStore<typeof spec>): number[] => {
  const out: number[] = [];
  s.forEachIndex((i) => out.push(i));
  return out;
};

describe('ComponentStore', () => {
  it('adds, reads, writes and removes', () => {
    const { alloc, store } = setup();
    const e = alloc.allocate();
    store.add(e, { a: -3, b: 1.5 });
    expect(store.has(e)).toBe(true);
    expect(store.get(e, 'a')).toBe(-3);
    expect(store.get(e, 'c')).toBe(0);
    store.set(e, 'c', 7);
    expect(store.columns.c[idIndex(e)]).toBe(7);
    expect(store.count).toBe(1);
    expect(store.remove(e)).toBe(true);
    expect(store.remove(e)).toBe(false);
    expect(store.has(e)).toBe(false);
    expect(store.count).toBe(0);
  });
  it('rejects duplicates, dead entities and unknown reads', () => {
    const { alloc, store } = setup();
    const e = alloc.allocate();
    store.add(e);
    expect(() => store.add(e)).toThrow();
    alloc.free(e);
    expect(() => store.add(e)).toThrow();
    const f = alloc.allocate();
    expect(() => store.get(f, 'a')).toThrow();
  });
  it('iterates ascending index regardless of insertion order', () => {
    const { alloc, store } = setup();
    const ids = [0, 1, 2, 3, 4].map(() => alloc.allocate());
    for (const i of [3, 0, 4, 1]) store.add(ids[i]!);
    expect(collect(store)).toEqual([0, 1, 3, 4]);
  });
  it('structural mutation during iteration throws and iteration recovers', () => {
    const { alloc, store } = setup();
    const e = alloc.allocate();
    store.add(e);
    expect(() => store.forEachIndex(() => store.add(alloc.allocate()))).toThrow();
    expect(() => store.forEachIndex(() => store.remove(e))).toThrow();
    expect(() => store.forEachIndex(() => undefined)).not.toThrow();
  });
  it('stale ids (old generation) never resolve', () => {
    const { alloc, store } = setup();
    const old = alloc.allocate();
    store.add(old, { a: 1 });
    store.removeIndex(idIndex(old));
    alloc.free(old);
    const fresh = alloc.allocate();
    store.add(fresh, { a: 2 });
    expect(store.has(old)).toBe(false);
    expect(store.has(fresh)).toBe(true);
    expect(store.remove(old)).toBe(false);
    expect(store.get(fresh, 'a')).toBe(2);
  });
  it('zeroes removed slots', () => {
    const { alloc, store } = setup();
    const e = alloc.allocate();
    store.add(e, { a: 9, b: 9, c: 9 });
    store.remove(e);
    expect([store.columns.a[0], store.columns.b[0], store.columns.c[0]]).toEqual([0, 0, 0]);
  });
  it('serialisation is canonical: independent of insertion order, and round-trips', () => {
    const build = (order: number[]) => {
      const { alloc, store } = setup();
      const ids = [0, 1, 2, 3].map(() => alloc.allocate());
      for (const i of order) store.add(ids[i]!, { a: i * 10, b: i / 4 });
      const w = new BinaryWriter();
      store.write(w);
      return { alloc, store, bytes: w.finish() };
    };
    const x = build([0, 1, 2, 3]);
    const y = build([3, 2, 0, 1]);
    expect(y.bytes).toEqual(x.bytes);
    const fresh = new ComponentStore('t', spec, x.alloc);
    fresh.read(new BinaryReader(x.bytes));
    expect(fresh.get(x.alloc.idAt(2), 'a')).toBe(20);
  });
  it('refuses to serialise non-finite floats', () => {
    const { alloc, store } = setup();
    const e = alloc.allocate();
    store.add(e, { b: 1 });
    store.columns.b[0] = NaN;
    expect(() => store.write(new BinaryWriter())).toThrow();
  });
});
