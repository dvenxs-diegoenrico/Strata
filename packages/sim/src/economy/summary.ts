import type { EntityId } from '../kernel/entity/entityId';
import { idIndex } from '../kernel/entity/entityId';
import { ledgerOfWorld } from '../kernel/ledger/ledger';
import type { World } from '../kernel/world/world';
import type { EconomyTokens } from './schema';

export interface EconomySummary {
  readonly population: number;
  readonly households: number;
  readonly money: number;
  readonly created: number;
  readonly destroyed: number;
  readonly price: number;
  readonly grainStock: number;
  readonly starved: number;
  readonly treasury: number;
  readonly firmBalance: number;
  readonly harvestPermille: number;
  readonly unitsSold: number;
  readonly unitsDemanded: number;
  readonly totalUnitsSold: number;
}

/** Read-only dashboard numbers for CLI and tests. */
export function summarizeEconomy(world: World, t: EconomyTokens): EconomySummary {
  const ledger = ledgerOfWorld(world);
  const econ = world.resource(t.economy);
  const firm = econ.get('firm') as EntityId;
  const stapleCol = Object.keys(t.inventory.spec)[0]!;
  return {
    population: world.store(t.person).count,
    households: world.store(t.household).count,
    money: ledger.total(),
    created: ledger.created,
    destroyed: ledger.destroyed,
    price: world.store(t.firm).columns.price[idIndex(firm)]!,
    grainStock: (world.store(t.inventory).columns[stapleCol] as Float64Array)[idIndex(firm)]!,
    starved: econ.get('starved'),
    treasury: ledger.balance(econ.get('treasury') as EntityId),
    firmBalance: ledger.balance(firm),
    harvestPermille: econ.get('harvestPermille'),
    unitsSold: econ.get('unitsSold'),
    unitsDemanded: econ.get('unitsDemanded'),
    totalUnitsSold: econ.get('totalUnitsSold'),
  };
}
