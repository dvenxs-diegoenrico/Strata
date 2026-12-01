import type { System } from '../../kernel/pipeline/system';
import { CAL } from '../../kernel/clock/calendar';
import type { WorldParams } from '../dataSchemas';
import { ensoFactor } from '../climate';
import type { WorldTokens } from '../schema';

export const CLIMATE_STREAM = 'world.climate';

/** Monthly: advances the multi-year rain oscillation; when a cycle ends, draws the next length (3-7 years). */
export function climateSystem(t: WorldTokens, p: WorldParams['climate']): System {
  return {
    name: 'world.climate',
    cadence: 'month',
    reads: [],
    writes: [t.climate],
    streams: [CLIMATE_STREAM],
    run(ctx) {
      const c = ctx.resource(t.climate);
      let phase = c.get('phaseDays') + CAL.daysPerMonth;
      let period = c.get('periodDays');
      if (phase >= period) {
        phase -= period;
        const years = ctx.rng(CLIMATE_STREAM).nextRange(p.minCycleYears, p.maxCycleYears);
        period = years * CAL.daysPerYear;
        ctx.emit({ type: 'climate.cycle', payload: { years }, label: 'a new rain cycle begins' });
      }
      c.set('phaseDays', phase);
      c.set('periodDays', period);
      c.set('enso', ensoFactor(phase, period, p.amplitudePermille));
    },
  };
}
