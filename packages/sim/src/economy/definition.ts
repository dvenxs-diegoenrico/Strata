import { ledgerOfWorld, ledgerSchemaPart } from '../kernel/ledger/ledger';
import type { SimDefinition } from '../kernel/simulation';
import { setHarvestCommand } from './commands';
import type { EconomyData } from './dataSchemas';
import { ECONOMY_EVENT_TYPES, createEconomyTokens } from './schema';
import type { EconomyTokens } from './schema';
import { hungerSystem } from './systems/hunger';
import { marketSystem } from './systems/market';
import { pricesSystem } from './systems/prices';
import { productionSystem } from './systems/production';
import { wagesSystem } from './systems/wages';
import type { World } from '../kernel/world/world';

/**
 * Milestone 2 simulation: one farm firm, households that share a budget, a grain market.
 * Daily order: production -> wages -> market -> hunger; weekly: prices.
 */
export function createEconomyDefinition(data: EconomyData): SimDefinition<EconomyTokens> {
  const t = createEconomyTokens(data.goods);
  const p = data.economy;
  const staple = data.goods.find((g) => g.id === p.staple)!;
  return {
    schema: {
      stores: [...ledgerSchemaPart.stores, t.person, t.household, t.firm, t.inventory],
      resources: [...ledgerSchemaPart.resources, t.economy],
      eventTypes: [...ledgerSchemaPart.eventTypes, ...ECONOMY_EVENT_TYPES],
      commands: [setHarvestCommand(t)],
      invariants: ledgerSchemaPart.invariants ?? [],
    },
    systems: [
      productionSystem(t, p, staple),
      wagesSystem(t, p),
      marketSystem(t, staple),
      hungerSystem(t, p),
      pricesSystem(t, p, staple),
    ],
    init: (world) => initWorld(world, t, data, staple.id),
    tokens: t,
  };
}

function initWorld(world: World, t: EconomyTokens, data: EconomyData, stapleId: string): void {
  const p = data.economy;
  const ledger = ledgerOfWorld(world);
  const treasury = world.spawn();
  ledger.open(treasury);

  const firm = world.spawn();
  ledger.open(firm);
  world.store(t.firm).add(firm, { price: p.pricing.initialPrice });
  world.store(t.inventory).add(firm, { [stapleId]: p.endowment.firmGrain });
  if (p.endowment.firmCoins > 0)
    ledger.mint(firm, p.endowment.firmCoins, undefined, 'initial endowment');

  for (let h = 0; h < p.scenario.households; h++) {
    const hh = world.spawn();
    ledger.open(hh);
    world.store(t.household).add(hh, { members: p.scenario.householdSize });
    if (p.endowment.householdCoins > 0)
      ledger.mint(hh, p.endowment.householdCoins, undefined, 'initial endowment');
    for (let k = 0; k < p.scenario.householdSize; k++) {
      world.store(t.person).add(world.spawn(), { household: hh, employed: 1 });
    }
  }
  const econ = world.resource(t.economy);
  econ.set('firm', firm);
  econ.set('treasury', treasury);
  econ.set('harvestPermille', 1000);
  econ.set('lastReviewStock', p.endowment.firmGrain);
}
