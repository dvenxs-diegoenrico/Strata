import type { EntityId } from '../kernel/entity/entityId';
import type { SimDefinition } from '../kernel/simulation';
import type { World } from '../kernel/world/world';
import { seedMinds } from '../mind/genesis';
import type { MindData } from '../mind/dataSchemas';
import { decideSystem } from '../mind/systems/decide';
import type { DecideOverride } from '../mind/systems/decide';
import type { System } from '../kernel/pipeline/system';
import { needsSystem } from '../mind/systems/needs';
import { opinionsSystem } from '../mind/systems/opinions';
import { setHarvestCommand } from '../world/commands';
import type { WorldData } from '../world/dataSchemas';
import { initWorld } from '../world/definition';
import { climateSystem } from '../world/systems/climateSystem';
import { marketSystem } from '../world/systems/market';
import { pricesSystem } from '../world/systems/prices';
import { productionSystem } from '../world/systems/production';
import type { HarvestCauses } from '../world/systems/production';
import { wagesSystem } from '../world/systems/wages';
import { weatherSystem } from '../world/systems/weatherSystem';
import { seedLineage } from './genesis';
import { lifeStageGate } from './stageGate';
import type { LifeData } from './lifeData';
import { agingSystem } from './systems/aging';
import { birthsSystem } from './systems/births';
import { conditionsSystem } from './systems/conditions';
import { courtshipSystem } from './systems/courtship';
import { housesYearlySystem } from './systems/housesYearly';
import { lineageCensusSystem } from './systems/lineageCensus';
import { lineageHungerSystem } from './systems/lineageHunger';
import { medicineSystem } from './systems/medicine';
import { mortalitySystem } from './systems/mortality';
import { createLineageTokens, lineageSchema, type LineageTokens } from './tokens';

/**
 * Milestone 5: the M4 life world plus birth, ageing, partnering, sickness, death, inheritance and houses.
 * Pipeline (spec 5.8): climate, weather, aging, needs, decide, census (no children / bedridden), production, wages,
 * market, hunger (through killPerson), medicine (yearly), conditions, mortality, courtship (weekly), births, prices,
 * opinions, houses (yearly). The M3/M4 definitions are untouched; this world has its own schema and signature.
 */
export function createLineageDefinition(
  data: WorldData,
  mind: MindData,
  life: LifeData,
): SimDefinition<LineageTokens> {
  const t = createLineageTokens(data, mind, life);
  const schema = lineageSchema(t);
  return {
    schema: { ...schema, commands: [setHarvestCommand(t)] },
    systems: lineageSystems(t, data, life),
    init: lineageInit(t, data, life),
    tokens: t,
  };
}

/** Optional hooks a derived world (the playable world) plugs into the lineage pipeline; none = the lineage world. */
export interface LineageHooks {
  readonly decide?: DecideOverride;
  readonly harvest?: HarvestCauses;
}

/** The lineage pipeline, in its fixed order. Shared by `createLineageDefinition` and derived worlds. */
export function lineageSystems(
  t: LineageTokens,
  data: WorldData,
  life: LifeData,
  hooks: LineageHooks = {},
): System[] {
  const w = data.world;
  const staple = data.goods.find((g) => g.id === w.staple)!;
  const c = t.compiled;
  return [
    climateSystem(t, w.climate),
    weatherSystem(t, w),
    agingSystem(t, t, life),
    needsSystem(c, t, w),
    decideSystem(c, t, lifeStageGate(t), hooks.decide),
    lineageCensusSystem(t, t, life),
    productionSystem(t, w, staple, hooks.harvest),
    wagesSystem(t, w),
    marketSystem(t, staple, w.season),
    lineageHungerSystem(t, t, t, life, w),
    medicineSystem(t, t, t, life, c.verbIds),
    conditionsSystem(t),
    mortalitySystem(t),
    courtshipSystem(t),
    birthsSystem(t),
    pricesSystem(t, w, staple),
    opinionsSystem(c, t),
    housesYearlySystem(t),
  ];
}

/** Genesis of the lineage world (shared with derived worlds). */
export function lineageInit(
  t: LineageTokens,
  data: WorldData,
  life: LifeData,
): (world: World) => void {
  return (world) => {
    initWorld(world, t, data);
    const persons: EntityId[] = [];
    world.store(t.person).forEach((id) => persons.push(id));
    seedMinds(world, t.compiled, t, persons);
    seedLineage(world, t, t, life);
  };
}
