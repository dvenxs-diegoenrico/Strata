import { flagsHas } from '../kernel/clock/calendar';
import type { System } from '../kernel/pipeline/system';
import { counterResource } from './demoSchema';

/** Counts executed ticks (hours) and day boundaries. State lives in a resource, never in the closure. */
export const counterSystem: System = {
  name: 'demo.counter',
  cadence: 'hour',
  reads: [],
  writes: [counterResource],
  streams: [],
  run(ctx) {
    const c = ctx.resource(counterResource);
    c.set('hours', c.get('hours') + 1);
    if (flagsHas(ctx.flags, 'day')) c.set('days', c.get('days') + 1);
  },
};
