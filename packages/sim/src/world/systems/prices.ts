import type { System } from '../../kernel/pipeline/system';
import type { Good } from '../../economy/dataSchemas';
import { nextPrice } from '../../economy/formulas';
import { daysUntilHarvest } from '../climate';
import type { WorldParams } from '../dataSchemas';
import { priceLevel } from '../schema';
import type { WorldTokens } from '../schema';

/**
 * Weekly sticky quotes per town. Scarcity is measured against the wait for the next harvest:
 * scarce below (days until harvest + lowSafetyDays) of stock, glut above (+ highSafetyDays).
 */
export function pricesSystem(t: WorldTokens, p: WorldParams, staple: Good): System {
  return {
    name: 'world.prices',
    cadence: 'week',
    reads: [t.inventory],
    writes: [t.town],
    streams: [],
    run(ctx) {
      const wait = daysUntilHarvest(Math.floor(ctx.tick / 24), p.season);
      const pricing = {
        ...p.pricing,
        lowStockDays: wait + p.pricing.lowSafetyDays,
        highStockDays: wait + p.pricing.highSafetyDays,
      };
      const stock = ctx.store(t.inventory).columns[staple.id] as Float64Array;
      const towns = ctx.store(t.town);
      const {
        price,
        population,
        unitsSold,
        lastReviewStock,
        spike,
        ordinal,
        lastHarvest,
        lastWeather,
      } = towns.columns;
      towns.forEachIndex((i) => {
        const demand = Math.ceil(population[i]! / staple.nutrition);
        const atOpen = stock[i]! + unitsSold[i]!;
        price[i] = nextPrice(price[i]!, atOpen, demand, pricing, lastReviewStock[i]!);
        lastReviewStock[i] = atOpen;
        const level = priceLevel(price[i]!, p.pricing.minPrice);
        if (level > spike[i]!) {
          const cause = lastHarvest[i]! > 0 ? lastHarvest[i]! : lastWeather[i]!;
          ctx.emit({
            type: 'market.price_spike',
            actors: [towns.idAt(i)],
            causes: cause > 0 ? [cause as never] : [],
            payload: { town: ordinal[i]!, price: price[i]!, level },
          });
        } else if (level === 0 && spike[i]! > 0) {
          ctx.emit({
            type: 'market.price_normalised',
            actors: [towns.idAt(i)],
            payload: { town: ordinal[i]!, price: price[i]! },
          });
        }
        spike[i] = level;
      });
    },
  };
}
