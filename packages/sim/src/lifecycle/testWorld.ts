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
import { MIND_EVENT_TYPES } from '../mind/schema';
import { parseWorldData } from '../world/dataSchemas';
import { goodsFixture, namesFixture, terrainFixture, worldFixture } from '../world/fixtures';
import { WORLD_EVENT_TYPES } from '../world/schema';
import { genesFixture, lifecycleFixture, surnamesFixture } from './fixtures';
import type { GeneRow } from './genes';
import { parseLifeData, type LifeData } from './lifeData';
import { EPOCH_TICKS, YEAR_TICKS, addLineage } from './lineage';
import { medicineFixture, mortalityFixture } from './mortalityFixtures';
import { LIFE_EVENT_TYPES } from './schema';
import { createLineageTokens, type LineageTokens } from './tokens';

export const testLifeData = (over: Partial<Record<keyof LifeData, unknown>> = {}): LifeData =>
  parseLifeData({
    lifecycle: lifecycleFixture,
    genes: genesFixture,
    surnames: surnamesFixture,
    mortality: mortalityFixture,
    medicine: medicineFixture,
    ...over,
  });

export function testTokens(life: LifeData = testLifeData()): LineageTokens {
  return createLineageTokens(
    parseWorldData(goodsFixture, terrainFixture, worldFixture, namesFixture),
    parseMindData(paramsFixture, verbsFixture, quirksFixture),
    life,
  );
}

/** Every store/resource of the lineage world, in a fixed order. */
export function lineageSchema(t: LineageTokens, extraEvents: readonly string[] = []) {
  return {
    stores: [
      ...ledgerSchemaPart.stores,
      t.person,
      t.household,
      t.residence,
      t.town,
      t.inventory,
      t.mind,
      t.psyche,
      t.lineage,
      t.vita,
      t.kin,
      t.condition,
      t.house,
      t.townHealth,
    ],
    resources: [
      ...ledgerSchemaPart.resources,
      t.economy,
      t.climate,
      t.tally,
      t.medicine,
      t.lifeTally,
    ],
    grids: [t.tiles],
    eventTypes: [
      ...ledgerSchemaPart.eventTypes,
      ...ECONOMY_EVENT_TYPES,
      ...WORLD_EVENT_TYPES,
      ...MIND_EVENT_TYPES,
      ...LIFE_EVENT_TYPES,
      ...extraEvents,
    ],
    commands: [],
    invariants: ledgerSchemaPart.invariants ?? [],
  };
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
    w.store(t.vita).add(p, { lineage: lin });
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
