import { isAgentDay } from '../kernel/clock/calendar';
import type { System } from '../kernel/pipeline/system';
import { MOVE_STREAM, scheduleStore, walkerStore } from './demoSchema';

/**
 * Random walker, staggered: each walker moves once a week on its own day offset (DESIGN §15.9).
 * Every move is an event caused by that walker's previous event (a cause chain).
 */
export const walkerSystem: System = {
  name: 'demo.walker',
  cadence: 'day',
  reads: [scheduleStore],
  writes: [walkerStore],
  streams: [MOVE_STREAM],
  run(ctx) {
    const schedule = ctx.store(scheduleStore);
    const walkers = ctx.store(walkerStore);
    const rng = ctx.rng(MOVE_STREAM);
    const { x, y, lastEvent } = walkers.columns;
    const { dayOffset } = schedule.columns;
    walkers.forEachIndex((i) => {
      if (!isAgentDay(ctx.tick, dayOffset[i]!)) return;
      x[i]! += rng.nextRange(-1, 1);
      y[i]! += rng.nextRange(-1, 1);
      const prev = lastEvent[i]!;
      lastEvent[i] = ctx.emit({
        type: 'walker.moved',
        actors: [walkers.idAt(i)],
        causes: prev > 0 ? [prev as never] : [],
        payload: { x: x[i]!, y: y[i]! },
      });
    });
  },
};
