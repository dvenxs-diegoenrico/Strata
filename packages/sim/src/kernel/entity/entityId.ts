/** EntityId = generation * 2^24 + index, a plain safe integer (max < 2^52). */
export type EntityId = number & { readonly __brand: 'EntityId' };

export const INDEX_BITS = 24;
export const MAX_ENTITIES = 2 ** INDEX_BITS;
export const MAX_GENERATION = 2 ** 28 - 1;

export function makeId(index: number, generation: number): EntityId {
  if (!Number.isInteger(index) || index < 0 || index >= MAX_ENTITIES)
    throw new RangeError(`entity index out of range: ${index}`);
  if (!Number.isInteger(generation) || generation < 0 || generation > MAX_GENERATION) {
    throw new RangeError(`entity generation out of range: ${generation}`);
  }
  return (generation * MAX_ENTITIES + index) as EntityId;
}

export const idIndex = (id: number): number => id % MAX_ENTITIES;
export const idGen = (id: number): number => Math.floor(id / MAX_ENTITIES);
