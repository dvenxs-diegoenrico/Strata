import fc from 'fast-check';
import { EntityAllocator, idGen, idIndex } from '@strata/sim';
import type { EntityId } from '@strata/sim';
import { describe, expect, it } from 'vitest';

describe('allocator property test', () => {
  it('ids are unique among the living, dead ids stay dead, generations only grow', () => {
    fc.assert(
      fc.property(fc.array(fc.oneof(fc.constant(-1), fc.nat(30)), { maxLength: 300 }), (ops) => {
        const a = new EntityAllocator(16);
        const all: EntityId[] = [];
        const lastGen = new Map<number, number>();
        for (const o of ops) {
          if (o < 0) {
            if (a.aliveCount < a.capacity) {
              const id = a.allocate();
              all.push(id);
              const prev = lastGen.get(idIndex(id));
              if (prev !== undefined) expect(idGen(id)).toBe(prev + 1);
              lastGen.set(idIndex(id), idGen(id));
            }
          } else if (all.length > 0) {
            const e = all[o % all.length]!;
            if (a.isAlive(e)) a.free(e);
            else expect(() => a.free(e)).toThrow();
          }
          const living = all.filter((e) => a.isAlive(e));
          expect(new Set(living.map(idIndex)).size).toBe(living.length);
          expect(living.length).toBe(a.aliveCount);
        }
      }),
      { numRuns: 300 },
    );
  });
});
