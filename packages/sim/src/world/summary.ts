import { ledgerOfWorld } from '../kernel/ledger/ledger';
import type { World } from '../kernel/world/world';
import type { WorldTokens } from './schema';

export interface TownSummary {
  readonly index: number;
  readonly price: number;
  readonly stock: number;
  readonly population: number;
  readonly workers: number;
  readonly capacity: number;
  readonly yield: number;
  readonly lever: number;
  readonly balance: number;
}
export interface WorldSummary {
  readonly population: number;
  readonly households: number;
  readonly money: number;
  readonly created: number;
  readonly destroyed: number;
  readonly starved: number;
  readonly treasury: number;
  readonly towns: readonly TownSummary[];
}

/** Read-only dashboard numbers for CLI and tests. Town counts reflect the latest daily census. */
export function summarizeWorld(world: World, t: WorldTokens): WorldSummary {
  const ledger = ledgerOfWorld(world);
  const towns = world.store(t.town);
  const stockCol = world.store(t.inventory).columns[
    Object.keys(t.inventory.spec)[0]!
  ] as Float64Array;
  const c = towns.columns;
  const rows: TownSummary[] = [];
  towns.forEachIndex((i) => {
    rows.push({
      index: c.ordinal[i]!,
      price: c.price[i]!,
      stock: stockCol[i]!,
      population: c.population[i]!,
      workers: c.workers[i]!,
      capacity: c.capacity[i]!,
      yield: c.yield[i]!,
      lever: c.lever[i]!,
      balance: ledger.balance(towns.idAt(i)),
    });
  });
  rows.sort((a, b) => a.index - b.index);
  const econ = world.resource(t.economy);
  return {
    population: world.store(t.person).count,
    households: world.store(t.household).count,
    money: ledger.total(),
    created: ledger.created,
    destroyed: ledger.destroyed,
    starved: econ.get('starved'),
    treasury: ledger.balance(econ.get('treasury') as never),
    towns: rows,
  };
}
