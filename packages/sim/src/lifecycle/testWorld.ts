import type { EntityId } from '../kernel/entity/entityId';
import { cadenceFlags } from '../kernel/clock/calendar';
import { ledgerSchemaPart } from '../kernel/ledger/ledger';
import { Pipeline } from '../kernel/pipeline/pipeline';
import type { AccessToken, System, SystemContext } from '../kernel/pipeline/system';
import type { SimConfig } from '../kernel/world/worldConfig';
import { World } from '../kernel/world/world';
import { ECONOMY_EVENT_TYPES } from '../economy/schema';
import { compileMind } from '../mind/compiled';
import { parseMindData } from '../mind/dataSchemas';
import { paramsFixture, quirksFixture, verbsFixture } from '../mind/fixtures';
import { seedMinds } from '../mind/genesis';
import { MIND_EVENT_TYPES, createMindTokens } from '../mind/schema';
import { parseWorldData } from '../world/dataSchemas';
import { initWorld } from '../world/definition';
import { goodsFixture, namesFixture, terrainFixture, worldFixture } from '../world/fixtures';
import { WORLD_EVENT_TYPES, createWorldTokens } from '../world/schema';
import { parseLifecycleData } from './dataSchemas';
import type { LifecycleData } from './dataSchemas';
import { genesFixture, lifecycleFixture, surnamesFixture } from './fixtures';
import { seedLineage } from './genesis';
import type { LifeData } from './lifeData';
import { parseMortalityData } from './mortalityData';
import { medicineFixture, mortalityFixture } from './mortalityFixtures';
import { DEATH_EVENT_TYPES, LIFE_EVENT_TYPES, createLifeTokens } from './schema';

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
  const config: SimConfig = { seed, maxEntities: 8192, keepEventLog: true };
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
      lt.condition,
      lt.house,
      lt.townHealth,
    ],
    resources: [
      ...ledgerSchemaPart.resources,
      wt.economy,
      wt.climate,
      mt.tally,
      lt.lifeTally,
      lt.medicine,
    ],
    grids: [wt.tiles],
    eventTypes: [
      ...ledgerSchemaPart.eventTypes,
      ...ECONOMY_EVENT_TYPES,
      ...WORLD_EVENT_TYPES,
      ...MIND_EVENT_TYPES,
      ...LIFE_EVENT_TYPES,
      ...DEATH_EVENT_TYPES,
    ],
    commands: [],
    invariants: ledgerSchemaPart.invariants ?? [],
  });
  initWorld(world, wt, data);
  const persons: EntityId[] = [];
  world.store(wt.person).forEach((id) => persons.push(id));
  seedMinds(world, compiled, mt, persons);
  seedLineage(world, lt, wt, life);
  const lifeData: LifeData = { ...life, ...parseMortalityData(mortalityFixture, medicineFixture) };
  return { world, wt, mt, lt, compiled, life, lifeData, persons };
}

/**
 * Runs `fn` as the body of a one-system pipeline at `tick`, in verify mode: any write outside `access.writes`
 * throws, so tests also prove a caller's declared access (e.g. DEATH_ACCESS) is complete.
 */
export function runInSystem(
  world: World,
  access: { readonly reads: readonly AccessToken[]; readonly writes: readonly AccessToken[] },
  tick: number,
  fn: (ctx: SystemContext) => void,
): void {
  const sys: System = {
    name: 'test.harness',
    cadence: 'hour',
    reads: access.reads,
    writes: access.writes,
    streams: [],
    mayChangeEntities: true,
    run: fn,
  };
  world.events.beginTick(tick);
  new Pipeline([sys], world.schema).runTick(world, tick, cadenceFlags(tick), true);
}

/** Column of a store as a number array, for tests that read raw columns by index. */
export function col(store: { readonly columns: unknown }, name: string): Float64Array {
  const c = (store.columns as Record<string, Float64Array | undefined>)[name];
  if (c === undefined) throw new RangeError(`no column '${name}'`);
  return c;
}
