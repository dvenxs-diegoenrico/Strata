import { idIndex } from '../../kernel/entity/entityId';
import { ledgerOf, ledgerResource, walletStore } from '../../kernel/ledger/ledger';
import type { System } from '../../kernel/pipeline/system';
import type { Good } from '../../economy/dataSchemas';
import { rotationStart } from '../../economy/formulas';
import { daysUntilHarvest } from '../../world/climate';
import type { SeasonParams } from '../../world/climate';
import type { WorldTokens } from '../../world/schema';
import type { LifecycleParams } from '../dataSchemas';
import { RATION_READS, rationsOf } from '../rations';
import type { LifeTokens } from '../schema';
import { at } from './at';

/** `fed` is a u16 column: a household's ration sum is clamped to it (65 adult rations). */
const FED_MAX = 65_535;

/**
 * The M3 town market for the lineage world (replaces `world.market`): same rotation, prices and granary
 * rationing, but a household's need is the sum of its members' rations (`stages[].rationPermille`, adult
 * equivalents) instead of one ration per head, and `household.fed` holds the ration permille bought today
 * (read by `life.hunger`, which shares it out). Children and the old eat less; infants mostly nurse.
 */
export function lineageMarketSystem(
  t: LifeTokens,
  wt: WorldTokens,
  lc: LifecycleParams,
  staple: Good,
  season: SeasonParams,
): System {
  const perUnit = 1000 * staple.nutrition;
  return {
    name: 'life.market',
    cadence: 'day',
    reads: [wt.residence, ...RATION_READS(t, wt)],
    writes: [wt.town, wt.household, wt.inventory, walletStore, ledgerResource],
    streams: [],
    run(ctx) {
      const ledger = ledgerOf(ctx);
      const towns = ctx.store(wt.town);
      const households = ctx.store(wt.household);
      const stock = ctx.store(wt.inventory).columns[staple.id];
      if (stock === undefined) throw new RangeError(`no inventory column '${staple.id}'`);
      const { town: home } = ctx.store(wt.residence).columns;
      const { price, unitsSold, unitsDemanded } = towns.columns;
      const { fed } = households.columns;
      const rations = rationsOf(ctx, t, wt, lc, fed.length).household;
      const needOf = (h: number): number => Math.ceil(at(rations, h) / perUnit);

      const byTown = new Map<number, number[]>();
      households.forEachIndex((h) => {
        const ti = idIndex(at(home, h));
        const list = byTown.get(ti);
        if (list === undefined) byTown.set(ti, [h]);
        else list.push(h);
      });
      const day = Math.floor(ctx.tick / 24);
      const wait = daysUntilHarvest(day, season);
      towns.forEachIndex((ti) => {
        const order = byTown.get(ti) ?? [];
        const firm = towns.idAt(ti);
        const cost = at(price, ti);
        const start = rotationStart(day, order.length);
        let left = at(stock, ti);
        let sold = 0;
        let wanted = 0;
        for (const h of order) wanted += needOf(h);
        const rationed = wait > 0 && wanted > 0 && left < wanted * wait;
        for (let k = 0; k < order.length; k++) {
          const h = at(order, (start + k) % order.length);
          const need = needOf(h);
          const cap = rationed ? Math.ceil((need * left) / (wanted * wait)) : need;
          const id = households.idAt(h);
          const buy = Math.min(cap, Math.floor(ledger.balance(id) / cost), left);
          if (buy > 0) {
            ledger.post(id, firm, buy * cost);
            left -= buy;
            sold += buy;
          }
          fed[h] = Math.min(at(rations, h), buy * perUnit, FED_MAX);
        }
        stock[ti] = left;
        unitsSold[ti] = sold;
        unitsDemanded[ti] = wanted;
      });
    },
  };
}
