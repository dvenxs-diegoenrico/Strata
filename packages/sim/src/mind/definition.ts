import type { EntityId } from '../kernel/entity/entityId';
import { ledgerSchemaPart } from '../kernel/ledger/ledger';
import type { SimDefinition } from '../kernel/simulation';
import { ECONOMY_EVENT_TYPES } from '../economy/schema';
import { initWorld } from '../world/definition';
import type { WorldData } from '../world/dataSchemas';
import { WORLD_EVENT_TYPES, createWorldTokens } from '../world/schema';
import type { WorldTokens } from '../world/schema';
import { setHarvestCommand } from '../world/commands';
import { censusSystem } from '../world/systems/census';
import { climateSystem } from '../world/systems/climateSystem';
import { hungerSystem } from '../world/systems/hunger';
import { marketSystem } from '../world/systems/market';
import { pricesSystem } from '../world/systems/prices';
import { productionSystem } from '../world/systems/production';
import { wagesSystem } from '../world/systems/wages';
import { weatherSystem } from '../world/systems/weatherSystem';
import { compileMind } from './compiled';
import type { CompiledMind } from './compiled';
import type { MindData } from './dataSchemas';
import { seedMinds } from './genesis';
import { MIND_EVENT_TYPES, createMindTokens } from './schema';
import type { MindTokens } from './schema';
import { decideSystem } from './systems/decide';
import { needsSystem } from './systems/needs';
import { opinionsSystem } from './systems/opinions';

export type LifeTokens = WorldTokens & MindTokens & { readonly compiled: CompiledMind };

/**
 * Milestone 4: the M3 world plus a mind for every person (personality, values, needs, utility AI, opinions).
 * Daily: needs -> decisions -> census -> production -> wages -> market -> hunger; weekly: prices, opinions.
 * Decisions come before the census so each person's week of work or leisure drives production and wages.
 */
export function createLifeDefinition(
  data: WorldData,
  mindData: MindData,
): SimDefinition<LifeTokens> {
  const w = data.world;
  const wt = createWorldTokens(data.goods, w.map.width * w.map.height);
  const compiled = compileMind(mindData);
  const mt = createMindTokens(compiled.verbIds);
  const t = { ...wt, ...mt };
  const staple = data.goods.find((g) => g.id === w.staple)!;
  return {
    schema: {
      stores: [
        ...ledgerSchemaPart.stores,
        wt.person,
        wt.household,
        wt.residence,
        wt.town,
        wt.inventory,
        mt.mind,
        mt.psyche,
      ],
      resources: [...ledgerSchemaPart.resources, wt.economy, wt.climate, mt.tally],
      grids: [wt.tiles],
      eventTypes: [
        ...ledgerSchemaPart.eventTypes,
        ...ECONOMY_EVENT_TYPES,
        ...WORLD_EVENT_TYPES,
        ...MIND_EVENT_TYPES,
      ],
      commands: [setHarvestCommand(wt)],
      invariants: ledgerSchemaPart.invariants ?? [],
    },
    systems: [
      climateSystem(wt, w.climate),
      weatherSystem(wt, w),
      needsSystem(compiled, t, w),
      decideSystem(compiled, t),
      censusSystem(wt),
      productionSystem(wt, w, staple),
      wagesSystem(wt, w),
      marketSystem(wt, staple, w.season),
      hungerSystem(wt, w),
      pricesSystem(wt, w, staple),
      opinionsSystem(compiled, mt),
    ],
    init: (world) => {
      initWorld(world, wt, data);
      const persons: EntityId[] = [];
      const store = world.store(wt.person);
      store.forEach((id) => persons.push(id));
      seedMinds(world, compiled, mt, persons);
    },
    tokens: { ...t, compiled },
  };
}
