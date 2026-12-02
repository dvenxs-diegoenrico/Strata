/**
 * Hand-built lineage worlds for unit tests of the life systems (no map generation, no M3/M4 init).
 * Pure: only builds stores through the World API.
 */
import type { EntityId } from '../kernel/entity/entityId';
import { ledgerOfWorld, ledgerSchemaPart } from '../kernel/ledger/ledger';
import type { System, SystemContext } from '../kernel/pipeline/system';
import { Simulation } from '../kernel/simulation';
import type { World } from '../kernel/world/world';
import { ECONOMY_EVENT_TYPES } from '../economy/schema';
import { paramsFixture, quirksFixture, verbsFixture } from '../mind/fixtures';
import { parseMindData } from '../mind/dataSchemas';
import { parseWorldData } from '../world/dataSchemas';
import { goodsFixture, namesFixture, terrainFixture, worldFixture } from '../world/fixtures';
import { WORLD_EVENT_TYPES } from '../world/schema';
import { genesFixture, lifecycleFixture, surnamesFixture } from './fixtures';
import type { GeneRow } from './genes';
import { parseLifeData, type LifeData } from './lifeData';
import { EPOCH_TICKS, YEAR_TICKS, addLineage } from './lineage';
import { medicineFixture, mortalityFixture } from './mortalityFixtures';
import { createLineageTokens, lineageSchema, type LineageTokens } from './tokens';
import { cadenceFlags } from '../kernel/clock/calendar';
import { Pipeline } from '../kernel/pipeline/pipeline';
import type { AccessToken } from '../kernel/pipeline/system';
import type { SimConfig } from '../kernel/world/worldConfig';
import { compileMind } from '../mind/compiled';
import { seedMinds } from '../mind/genesis';
import { MIND_EVENT_TYPES, createMindTokens } from '../mind/schema';
import { initWorld } from '../world/definition';
import { createWorldTokens } from '../world/schema';
import { parseLifecycleData } from './dataSchemas';
import type { LifecycleData } from './dataSchemas';
import { NO_BIRTH_TICK, seedLineage } from './genesis';
import { parseMortalityData } from './mortalityData';
import { DEATH_EVENT_TYPES, LIFE_EVENT_TYPES, createLifeTokens } from './schema';

export { lineageSchema };
import { World as WorldClass } from '../kernel/world/world';

export const testLifeData = (over: Partial<Record<keyof LifeData, unknown>> = {}): LifeData =>
  parseLifeData({
    lifecycle: lifecycleFixture,
    genes: genesFixture,
    surnames: surnamesFixture,
    mortality: mortalityFixture,
    medicine: medicineFixture,
    ...over,
  });

/** The mind fixture verbs plus `study` (a copy of `help` that does not count as work) for scholarship tests. */
export const lifeVerbsFixture = [
  ...verbsFixture,
  { ...verbsFixture[verbsFixture.length - 1]!, id: 'study', name: 'Study', works: false },
];

export function testTokens(life: LifeData = testLifeData()): LineageTokens {
  return createLineageTokens(
    parseWorldData(goodsFixture, terrainFixture, worldFixture, namesFixture),
    parseMindData(paramsFixture, lifeVerbsFixture, quirksFixture),
    life,
  );
}

const flatGenes = (v = 128): GeneRow => ({
  intelligence: v,
  athleticism: v,
  constitution: v,
  build: v,
  complexion: v,
  hair: v,
  eyes: v,
});

/** Small builder: a treasury, one town, households and persons with lineage records. */
export class Builder {
  readonly treasury: EntityId;
  readonly town: EntityId;
  constructor(
    readonly world: World,
    readonly t: LineageTokens,
  ) {
    const ledger = ledgerOfWorld(world);
    this.treasury = world.spawn();
    ledger.open(this.treasury);
    world.resource(t.economy).set('treasury', this.treasury);
    this.town = world.spawn();
    ledger.open(this.town);
    world.store(t.town).add(this.town, { capacity: 100, yield: 1000, lever: 1000, price: 10 });
    world.store(t.inventory).add(this.town);
  }

  household(coins = 0, goods: Record<string, number> = {}): EntityId {
    const w = this.world;
    const hh = w.spawn();
    const ledger = ledgerOfWorld(w);
    ledger.open(hh);
    if (coins > 0) ledger.mint(hh, coins);
    w.store(this.t.household).add(hh, { members: 0 });
    w.store(this.t.residence).add(hh, { town: this.town });
    w.store(this.t.inventory).add(hh, goods);
    return hh;
  }

  /** A living person aged `age` years at tick 0. Returns the person id; `linOf` maps it to the lineage id. */
  person(
    hh: EntityId,
    age: number,
    o: { sex?: number; mother?: EntityId; father?: EntityId; house?: number; genes?: GeneRow } = {},
  ): EntityId {
    const w = this.world;
    const t = this.t;
    const lin = addLineage(() => w.spawn(), w.store(t.lineage), {
      mother: o.mother === undefined ? 0 : this.linOf(o.mother),
      father: o.father === undefined ? 0 : this.linOf(o.father),
      birthTick: EPOCH_TICKS - age * YEAR_TICKS,
      sex: o.sex ?? 0,
      house: o.house ?? 0,
      genes: o.genes ?? flatGenes(),
    });
    const p = w.spawn();
    w.store(t.person).add(p, { household: hh, employed: 1 });
    w.store(t.vita).add(p, { lineage: lin, lastBirthTick: NO_BIRTH_TICK });
    w.store(t.kin).add(p);
    w.store(t.mind).add(p);
    w.store(t.psyche).add(p, { mood: 200, social: 200, energy: 200, comfort: 200, meaning: 200 });
    const hhs = w.store(t.household);
    hhs.set(hh, 'members', hhs.get(hh, 'members') + 1);
    return p;
  }

  linOf(p: EntityId): EntityId {
    return this.world.store(this.t.vita).get(p, 'lineage') as EntityId;
  }

  marry(a: EntityId, b: EntityId): void {
    const kin = this.world.store(this.t.kin);
    kin.set(a, 'spouse', b);
    kin.set(b, 'spouse', a);
  }
}

/**
 * Runs `fn` once inside a real system context (tick 0) with full access to the lineage stores,
 * after `build` populated the world. Returns the simulation for assertions.
 */
export function runOnce(
  t: LineageTokens,
  build: (b: Builder) => void,
  fn: (ctx: SystemContext) => void,
  systems: readonly System[] = [],
): Simulation<LineageTokens> {
  const schema = lineageSchema(t);
  const probe: System = {
    name: 'test.probe',
    cadence: 'year',
    reads: [...schema.stores, ...schema.resources, ...schema.grids],
    writes: [...schema.stores, ...schema.resources],
    streams: ['test'],
    mayChangeEntities: true,
    run: fn,
  };
  const sim = Simulation.create(
    { schema, systems: [probe, ...systems], init: (w) => build(new Builder(w, t)), tokens: t },
    { seed: 7, maxEntities: 4096, keepEventLog: true },
    { verify: true },
  );
  sim.step();
  return sim;
}

/** Builds a world and runs `systems` for `days` days (verify off for speed unless asked). */
export function runDays(
  t: LineageTokens,
  build: (b: Builder) => void,
  systems: readonly System[],
  days: number,
  opts: { verify?: boolean; seed?: number; maxEntities?: number } = {},
): Simulation<LineageTokens> {
  const sim = Simulation.create(
    { schema: lineageSchema(t), systems, init: (w) => build(new Builder(w, t)), tokens: t },
    { seed: opts.seed ?? 7, maxEntities: opts.maxEntities ?? 8192, keepEventLog: true },
    { verify: opts.verify ?? false },
  );
  sim.advanceDays(days);
  return sim;
}

/** Deaths by cause id so far (from the life tally). */
export function deathsByCause(sim: Simulation<LineageTokens>): Record<string, number> {
  const t = sim.def.tokens;
  const tally = sim.world.resource(t.lifeTally);
  const out: Record<string, number> = {};
  for (const c of t.tables.causeIds) out[c] = tally.get(`died_${c}`);
  return out;
}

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
  const world = new WorldClass(config, {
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
      lt.medicine,
      lt.lifeTally,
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
