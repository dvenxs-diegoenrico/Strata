import { toCalendar } from '../../kernel/clock/calendar';
import type { System } from '../../kernel/pipeline/system';
import type { Good } from '../../economy/dataSchemas';
import { outputPerDay, spoil } from '../../economy/formulas';
import { inHarvestWindow, isDayAfterHarvest } from '../climate';
import type { WorldParams } from '../dataSchemas';
import type { WorldTokens } from '../schema';

/**
 * Daily: spoilage everywhere; grain is produced only inside the harvest window (saturating in workers,
 * scaled by land capacity and this year's yield); the day after the window closes the harvest is reported.
 */
export function productionSystem(t: WorldTokens, p: WorldParams, staple: Good): System {
  return {
    name: 'world.production',
    cadence: 'day',
    reads: [t.person],
    writes: [t.town, t.inventory],
    streams: [],
    run(ctx) {
      const cal = toCalendar(ctx.tick);
      const open = inHarvestWindow(cal.month, p.season);
      const report = isDayAfterHarvest(cal.month, cal.dayOfMonth, p.season);
      const towns = ctx.store(t.town);
      const stock = ctx.store(t.inventory).columns[staple.id] as Float64Array;
      const {
        capacity,
        workers,
        population,
        yield: yieldCol,
        lever,
        harvested,
        ordinal,
        lastWeather,
        lastHarvest,
      } = towns.columns;
      towns.forEachIndex((i) => {
        let s = spoil(stock[i]!, staple.spoilPpmPerDay);
        const effective = Math.floor((yieldCol[i]! * lever[i]!) / 1000);
        if (open) {
          const out = outputPerDay(
            workers[i]!,
            {
              maxOutputPerDay: capacity[i]!,
              halfSaturationWorkers: p.production.halfSaturationWorkers,
            },
            effective,
          );
          const room = Math.max(
            0,
            p.pricing.granaryDays * Math.ceil(population[i]! / staple.nutrition) - s,
          );
          const made = Math.min(out, room);
          s += made;
          harvested[i]! += made;
        }
        stock[i] = s;
        if (report) {
          const cause = lastWeather[i]!;
          lastHarvest[i] = ctx.emit({
            type: 'harvest.result',
            actors: [towns.idAt(i)],
            causes: cause > 0 ? [cause as never] : [],
            payload: { town: ordinal[i]!, grain: harvested[i]!, permille: effective },
          });
          harvested[i] = 0;
        }
      });
    },
  };
}
