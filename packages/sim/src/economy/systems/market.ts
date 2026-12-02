import type { EntityId } from '../../kernel/entity/entityId';
import { idIndex } from '../../kernel/entity/entityId';
import { ledgerOf, ledgerResource, walletStore } from '../../kernel/ledger/ledger';
import type { System } from '../../kernel/pipeline/system';
import type { Good } from '../dataSchemas';
import { rotationStart } from '../formulas';
import type { EconomyTokens } from '../schema';

/** One grain market: households buy what they can afford at the firm's price; service order rotates daily. */
export function marketSystem(t: EconomyTokens, staple: Good): System {
  return {
    name: 'econ.market',
    cadence: 'day',
    reads: [t.firm],
    writes: [t.household, t.inventory, t.economy, walletStore, ledgerResource],
    streams: [],
    run(ctx) {
      const ledger = ledgerOf(ctx);
      const econ = ctx.resource(t.economy);
      const firm = econ.get('firm') as EntityId;
      const firmIdx = idIndex(firm);
      const price = ctx.store(t.firm).columns.price[firmIdx]!;
      const stock = ctx.store(t.inventory).columns[staple.id] as Float64Array;
      const households = ctx.store(t.household);
      const { members, fed } = households.columns;

      const order: number[] = [];
      households.forEachIndex((i) => order.push(i));
      const start = rotationStart(Math.floor(ctx.tick / 24), order.length);
      let left = stock[firmIdx]!;
      let sold = 0;
      let wanted = 0;
      for (let k = 0; k < order.length; k++) {
        const i = order[(start + k) % order.length]!;
        const need = Math.ceil(members[i]! / staple.nutrition);
        wanted += need;
        const id = households.idAt(i);
        const buy = Math.min(need, Math.floor(ledger.balance(id) / price), left);
        if (buy > 0) {
          ledger.post(id, firm, buy * price);
          left -= buy;
          sold += buy;
        }
        fed[i] = Math.min(members[i]!, buy * staple.nutrition);
      }
      stock[firmIdx] = left;
      econ.set('unitsSold', sold);
      econ.set('unitsDemanded', wanted);
      econ.set('totalUnitsSold', econ.get('totalUnitsSold') + sold);
    },
  };
}
