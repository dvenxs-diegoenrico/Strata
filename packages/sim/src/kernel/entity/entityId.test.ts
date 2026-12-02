import fc from 'fast-check';
import { describe, expect, it } from 'vitest';
import { MAX_ENTITIES, MAX_GENERATION, idGen, idIndex, makeId } from './entityId';

describe('entity id packing', () => {
  it('round-trips index and generation', () => {
    fc.assert(
      fc.property(
        fc.integer({ min: 0, max: MAX_ENTITIES - 1 }),
        fc.integer({ min: 0, max: MAX_GENERATION }),
        (i, g) => {
          const id = makeId(i, g);
          expect(Number.isSafeInteger(id)).toBe(true);
          expect(idIndex(id)).toBe(i);
          expect(idGen(id)).toBe(g);
        },
      ),
    );
  });
  it('rejects out-of-range parts', () => {
    expect(() => makeId(MAX_ENTITIES, 0)).toThrow();
    expect(() => makeId(0, MAX_GENERATION + 1)).toThrow();
    expect(() => makeId(-1, 0)).toThrow();
  });
});
