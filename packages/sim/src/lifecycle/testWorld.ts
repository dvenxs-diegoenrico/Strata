import type { EntityId } from '../kernel/entity/entityId';
import { ledgerSchemaPart } from '../kernel/ledger/ledger';
import type { SimConfig } from '../kernel/world/worldConfig';
import { World } from '../kernel/world/world';
import { ECONOMY_EVENT_TYPES } from '../economy/schema';
import { compileMind } from '../mind/compiled';
import { parseMindData } from '../mind/dataSchemas';
import { paramsFixture, quirksFixture, verbsFixture } from '../mind/fixtures';
import { seedMinds } from '../mind/genesis';
import { createMindTokens } from '../mind/schema';
import { parseWorldData } from '../world/dataSchemas';
import { initWorld } from '../world/definition';
import { goodsFixture, namesFixture, terrainFixture, worldFixture } from '../world/fixtures';
import { WORLD_EVENT_TYPES, createWorldTokens } from '../world/schema';
import { parseLifecycleData } from './dataSchemas';
import type { LifecycleData } from './dataSchemas';
import { genesFixture, lifecycleFixture, surnamesFixture } from './fixtures';
import { seedLineage } from './genesis';
import { mortalityFixture } from './mortalityFixtures';
import { createLifeTokens } from './schema';

/** Small generated lineage world for unit tests: M4 world + minds + founder lineage (fixtures, no file I/O). */
export function genesisTestWorld(seed = 42, patch?: (d: LifecycleData) => LifecycleData) {
  const data = parseWorldData(goodsFixture, terrainFixture, worldFixture, namesFixture);
  const wt = createWorldTokens(data.goods, data.world.map.width * data.world.map.height);
  const compiled = compileMind(parseMindData(paramsFixture, verbsFixture, quirksFixture));
  const mt = createMindTokens(compiled.verbIds);
  const lt = createLifeTokens(
    mortalityFixture.causes.map((c) => c.id),
    mortalityFixture.illnesses.map((i) => i.id),
  );
  const base = parseLifecycleData(lifecycleFixture, genesFixture, surnamesFixture);
  const life = patch ? patch(base) : base;
  const config: SimConfig = { seed, maxEntities: 8192, keepEventLog: false };
  const world = new World(config, {
    stores: [
      ...ledgerSchemaPart.stores,
      wt.person,
      wt.household,
      wt.residence,
      wt.town,
      wt.inventory,
      mt.mind,
      mt.psyche,
      lt.lineage,
      lt.vita,
      lt.kin,
      lt.house,
    ],
    resources: [...ledgerSchemaPart.resources, wt.economy, wt.climate, mt.tally],
    grids: [wt.tiles],
    eventTypes: [...ledgerSchemaPart.eventTypes, ...ECONOMY_EVENT_TYPES, ...WORLD_EVENT_TYPES],
    commands: [],
  });
  initWorld(world, wt, data);
  const persons: EntityId[] = [];
  world.store(wt.person).forEach((id) => persons.push(id));
  seedMinds(world, compiled, mt, persons);
  seedLineage(world, lt, wt, life);
  return { world, wt, mt, lt, compiled, life, persons };
}

/** Column of a store as a number array, for tests that read raw columns by index. */
export function col(store: { readonly columns: unknown }, name: string): Float64Array {
  const c = (store.columns as Record<string, Float64Array | undefined>)[name];
  if (c === undefined) throw new RangeError(`no column '${name}'`);
  return c;
}
