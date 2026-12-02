import type { System } from '../../kernel/pipeline/system';
import type { WorldParams } from '../dataSchemas';
import { weatherFactor } from '../climate';
import type { WorldTokens } from '../schema';

export const WEATHER_STREAM = 'world.weather';

/** Yearly: each town draws its weather; the yield factor combines it with the rain cycle. One event per town-year. */
export function weatherSystem(t: WorldTokens, p: WorldParams): System {
  return {
    name: 'world.weather',
    cadence: 'year',
    reads: [t.climate],
    writes: [t.town],
    streams: [WEATHER_STREAM],
    run(ctx) {
      const rng = ctx.rng(WEATHER_STREAM);
      const enso = ctx.resource(t.climate).get('enso');
      const towns = ctx.store(t.town);
      const { yield: yieldCol, ordinal, lastWeather } = towns.columns;
      towns.forEachIndex((i) => {
        const w = weatherFactor(() => rng.nextU32(), p.weather);
        const factor = Math.floor((w.permille * enso) / 1000);
        yieldCol[i] = factor;
        lastWeather[i] = ctx.emit({
          type: 'weather.year',
          actors: [towns.idAt(i)],
          payload: { town: ordinal[i]!, permille: factor, frost: w.frost, enso },
          label: w.frost ? 'late frost' : '',
        });
      });
    },
  };
}
