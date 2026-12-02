import type { EntityId } from '../kernel/entity/entityId';
import type { SimDefinition } from '../kernel/simulation';
import { seedMinds } from '../mind/genesis';
import type { MindData } from '../mind/dataSchemas';
import { decideSystem } from '../mind/systems/decide';
import { needsSystem } from '../mind/systems/needs';
import { opinionsSystem } from '../mind/systems/opinions';
import { setHarvestCommand } from '../world/commands';
import type { WorldData } from '../world/dataSchemas';
import { initWorld } from '../world/definition';
import { climateSystem } from '../world/systems/climateSystem';
import { pricesSystem } from '../world/systems/prices';
import { productionSystem } from '../world/systems/production';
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
import { lineageMarketSystem } from './systems/lineageMarket';
import { lineageWagesSystem } from './systems/lineageWages';
import { medicineSystem } from './systems/medicine';
import { mortalitySystem } from './systems/mortality';
import { createLineageTokens, lineageSchema, type LineageTokens } from './tokens';

/**
 * Milestone 5: the M4 life world plus birth, ageing, partnering, sickness, death, inheritance and houses.
 * Pipeline (spec 5.8): climate, weather, aging, needs, decide, census (no children / bedridden), production, wages
 * (part by mouths, part by workers), market (rations by stage), hunger (shares rations, kills through killPerson), medicine (yearly), conditions, mortality, courtship (weekly), births, prices,
 * opinions, houses (yearly). The M3/M4 definitions are untouched; this world has its own schema and signature.
 */
export function createLineageDefinition(
  data: WorldData,
  mind: MindData,
  life: LifeData,
): SimDefinition<LineageTokens> {
  const w = data.world;
  const t = createLineageTokens(data, mind, life);
  const staple = data.goods.find((g) => g.id === w.staple)!;
  const c = t.compiled;
  const schema = lineageSchema(t);
  return {
    schema: { ...schema, commands: [setHarvestCommand(t)] },
    systems: [
      climateSystem(t, w.climate),
      weatherSystem(t, w),
      agingSystem(t, t, life),
      needsSystem(c, t, w),
      decideSystem(c, t, lifeStageGate(t)),
      lineageCensusSystem(t, t, life),
      productionSystem(t, w, staple),
      lineageWagesSystem(t, t, life.lifecycle, w),
      lineageMarketSystem(t, t, life.lifecycle, staple, w.season),
      lineageHungerSystem(t, t, t, life, w),
      medicineSystem(t, t, t, life, c.verbIds),
      conditionsSystem(t),
      mortalitySystem(t),
      courtshipSystem(t),
      birthsSystem(t),
      pricesSystem(t, w, staple),
      opinionsSystem(c, t),
      housesYearlySystem(t),
    ],
    init: (world) => {
      initWorld(world, t, data);
      const persons: EntityId[] = [];
      world.store(t.person).forEach((id) => persons.push(id));
      seedMinds(world, c, t, persons);
      seedLineage(world, t, t, life);
    },
    tokens: t,
  };
}
