import type { EntityId } from '../../kernel/entity/entityId';
import { idIndex } from '../../kernel/entity/entityId';
import { ledgerOf, ledgerResource, walletStore } from '../../kernel/ledger/ledger';
import type { System } from '../../kernel/pipeline/system';
import type { Good } from '../../economy/dataSchemas';
import { rotationStart } from '../../economy/formulas';
import { daysUntilHarvest } from '../climate';
import type { SeasonParams } from '../climate';
import type { WorldTokens } from '../schema';

/**
 * One market per town: households buy what they can afford at the town's posted price; service order rotates daily.
 * Granary rationing: while the stock cannot last until the next harvest, each household may buy only the share
 * (stock / (demand x days to harvest)) of its need, so a shortfall is spread over the wait instead of ending in a crash.
 */
export function marketSystem(t: WorldTokens, staple: Good, season: SeasonParams): System {
  return {
    name: 'world.market',
    cadence: 'day',
    reads: [t.residence],
    writes: [t.town, t.household, t.inventory, walletStore, ledgerResource],
    streams: [],
    run(ctx) {
      const ledger = ledgerOf(ctx);
      const towns = ctx.store(t.town);
      const households = ctx.store(t.household);
      const stock = ctx.store(t.inventory).columns[staple.id] as Float64Array;
      const { town: home } = ctx.store(t.residence).columns;
      const { price, unitsSold, unitsDemanded } = towns.columns;
      const { members, fed } = households.columns;

      const byTown = new Map<number, number[]>();
      households.forEachIndex((h) => {
        const ti = idIndex(home[h]!);
        const list = byTown.get(ti);
        if (list === undefined) byTown.set(ti, [h]);
        else list.push(h);
      });
      const day = Math.floor(ctx.tick / 24);
      const wait = daysUntilHarvest(day, season);
      towns.forEachIndex((ti) => {
        const order = byTown.get(ti) ?? [];
        const firm = towns.idAt(ti) as EntityId;
        const start = rotationStart(day, order.length);
        let left = stock[ti]!;
        let sold = 0;
        let wanted = 0;
        for (const h of order) wanted += Math.ceil(members[h]! / staple.nutrition);
        const rationed = wait > 0 && wanted > 0 && left < wanted * wait;
        for (let k = 0; k < order.length; k++) {
          const h = order[(start + k) % order.length]!;
          const need = Math.ceil(members[h]! / staple.nutrition);
          const cap = rationed ? Math.ceil((need * left) / (wanted * wait)) : need;
          const id = households.idAt(h);
          const buy = Math.min(cap, Math.floor(ledger.balance(id) / price[ti]!), left);
          if (buy > 0) {
            ledger.post(id, firm, buy * price[ti]!);
            left -= buy;
            sold += buy;
          }
          fed[h] = Math.min(members[h]!, buy * staple.nutrition);
        }
        stock[ti] = left;
        unitsSold[ti] = sold;
        unitsDemanded[ti] = wanted;
      });
    },
  };
}
