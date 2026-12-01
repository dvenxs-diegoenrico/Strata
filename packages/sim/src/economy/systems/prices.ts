import { idIndex } from '../../kernel/entity/entityId';
import type { System } from '../../kernel/pipeline/system';
import type { EconomyParams, Good } from '../dataSchemas';
import { nextPrice } from '../formulas';
import type { EconomyTokens } from '../schema';

/** Weekly sticky price update from days of stock on hand. */
export function pricesSystem(t: EconomyTokens, p: EconomyParams, staple: Good): System {
  return {
    name: 'econ.prices',
    cadence: 'week',
    reads: [t.person, t.inventory],
    writes: [t.firm, t.economy],
    streams: [],
    run(ctx) {
      const econ0 = ctx.resource(t.economy);
      const firmIdx = idIndex(econ0.get('firm'));
      const stock = ctx.store(t.inventory).columns[staple.id] as Float64Array;
      const demand = Math.ceil(ctx.store(t.person).count / staple.nutrition);
      const prices = ctx.store(t.firm).columns.price;
      // Judge the granary by what was on the shelf at market open (closing stock + today's sales).
      const atOpen = stock[firmIdx]! + econ0.get('unitsSold');
      prices[firmIdx] = nextPrice(
        prices[firmIdx]!,
        atOpen,
        demand,
        p.pricing,
        econ0.get('lastReviewStock'),
      );
      econ0.set('lastReviewStock', atOpen);
    },
  };
}
