import { describe, expect, it } from 'vitest';
import { genesisTestWorld, lineageSchema, testTokens } from './testWorld';

describe('test worlds', () => {
  it('genesisTestWorld declares the same stores, resources, grids and events as lineageSchema', () => {
    const { world } = genesisTestWorld(1);
    const s = lineageSchema(testTokens());
    expect(world.schema.stores.map((x) => x.name)).toEqual(s.stores.map((x) => x.name));
    expect(world.schema.resources.map((x) => x.name)).toEqual(s.resources.map((x) => x.name));
    expect((world.schema.grids ?? []).map((x) => x.name)).toEqual(
      (s.grids ?? []).map((x) => x.name),
    );
    expect(world.schema.eventTypes).toEqual(s.eventTypes);
  });
});
