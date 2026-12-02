import fc from 'fast-check';
import { EntityAllocator, ComponentStore, BinaryWriter, Hasher, idIndex } from '@strata/sim';
import type { EntityId } from '@strata/sim';
import { describe, expect, it } from 'vitest';

const spec = { a: 'i32', b: 'f64' } as const;
type Op =
  | { k: 'spawn' }
  | { k: 'despawn'; i: number }
  | { k: 'add'; i: number; a: number }
  | { k: 'remove'; i: number }
  | { k: 'set'; i: number; a: number };
const op: fc.Arbitrary<Op> = fc.oneof(
  fc.constant<Op>({ k: 'spawn' }),
  fc.record({ k: fc.constant('despawn' as const), i: fc.nat(40) }),
  fc.record({
    k: fc.constant('add' as const),
    i: fc.nat(40),
    a: fc.integer({ min: -1000, max: 1000 }),
  }),
  fc.record({ k: fc.constant('remove' as const), i: fc.nat(40) }),
  fc.record({
    k: fc.constant('set' as const),
    i: fc.nat(40),
    a: fc.integer({ min: -1000, max: 1000 }),
  }),
);

const storeBytes = (s: ComponentStore<typeof spec>): string => {
  const w = new BinaryWriter();
  s.write(w);
  return new Hasher().bytes(w.finish()).digest();
};

describe('component store model-based property test', () => {
  it('random spawn/despawn/add/remove/set never corrupt stores', () => {
    fc.assert(
      fc.property(fc.array(op, { maxLength: 200 }), (ops) => {
        const alloc = new EntityAllocator(32);
        const store = new ComponentStore('p', spec, alloc);
        const everSpawned: EntityId[] = []; // includes dead/stale ids on purpose
        const model = new Map<EntityId, number>();
        for (const o of ops) {
          const pick = (i: number): EntityId | undefined =>
            everSpawned[i % Math.max(1, everSpawned.length)];
          if (o.k === 'spawn') {
            if (alloc.aliveCount < alloc.capacity) everSpawned.push(alloc.allocate());
          } else {
            const e = pick(o.i);
            if (e === undefined) continue;
            const live = alloc.isAlive(e);
            if (o.k === 'despawn') {
              if (live) {
                store.remove(e);
                model.delete(e);
                alloc.free(e);
              }
            } else if (o.k === 'add') {
              if (live && !model.has(e)) {
                store.add(e, { a: o.a });
                model.set(e, o.a);
              } else expect(() => store.add(e, { a: o.a })).toThrow();
            } else if (o.k === 'remove') {
              expect(store.remove(e)).toBe(model.delete(e));
            } else if (model.has(e)) {
              store.set(e, 'a', o.a);
              model.set(e, o.a);
            }
          }
          // ---- invariants after every operation ----
          expect(store.count).toBe(model.size);
          const iter: number[] = [];
          store.forEachIndex((i) => iter.push(i));
          expect(iter).toEqual([...model.keys()].map(idIndex).sort((x, y) => x - y));
          for (const e of everSpawned) {
            const expected = alloc.isAlive(e) && model.has(e);
            expect(store.has(e)).toBe(expected);
            if (expected) expect(store.get(e, 'a')).toBe(model.get(e));
          }
          for (const i of iter) expect(alloc.isIndexAlive(i)).toBe(true);
          store.assertConsistent();
        }
        // canonical: rebuilding the same logical content in another order gives identical bytes
        const rebuilt = new ComponentStore('p', spec, alloc);
        for (const [e, v] of [...model.entries()].reverse()) rebuilt.add(e, { a: v });
        expect(storeBytes(rebuilt)).toBe(storeBytes(store));
      }),
      { numRuns: 300 },
    );
  });
});
