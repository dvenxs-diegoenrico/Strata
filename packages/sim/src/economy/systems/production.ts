import { idIndex } from '../../kernel/entity/entityId';
import type { System } from '../../kernel/pipeline/system';
import type { EconomyParams, Good } from '../dataSchemas';
import { outputPerDay, spoil } from '../formulas';
import type { EconomyTokens } from '../schema';

/** The farm: spoilage, then saturating output by working persons; it stops planting once the granary is at target. */
export function productionSystem(t: EconomyTokens, p: EconomyParams, staple: Good): System {
  return {
    name: 'econ.production',
    cadence: 'day',
    reads: [t.person, t.economy],
    writes: [t.inventory],
    streams: [],
    run(ctx) {
      const persons = ctx.store(t.person);
      const stock = ctx.store(t.inventory).columns[staple.id] as Float64Array;
      const firmIdx = idIndex(ctx.resource(t.economy).get('firm'));
      const { employed } = persons.columns;
      let workers = 0;
      persons.forEachIndex((i) => {
        if (employed[i] === 1) workers++;
      });
      const afterSpoil = spoil(stock[firmIdx]!, staple.spoilPermillePerDay);
      const room = Math.max(
        0,
        p.pricing.highStockDays * Math.ceil(persons.count / staple.nutrition) - afterSpoil,
      );
      const harvest = ctx.resource(t.economy).get('harvestPermille');
      stock[firmIdx] = afterSpoil + Math.min(outputPerDay(workers, p.production, harvest), room);
    },
  };
}
