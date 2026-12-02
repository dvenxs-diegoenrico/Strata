import type { SimDefinition } from '../kernel/simulation';
import { counterSystem } from './counterSystem';
import { DEMO_EVENT_TYPES, INIT_STREAM, demoTokens } from './demoSchema';
import type { DemoTokens } from './demoSchema';
import { despawnWalkerCommand, spawnWalker, spawnWalkerCommand } from './walkerCommands';
import { walkerSystem } from './walkerSystem';

/** The Milestone 1 demo simulation: counter + random walkers. Replaced by real systems from M2 on. */
export function createDemoDefinition(opts: { walkers: number }): SimDefinition<DemoTokens> {
  return {
    schema: {
      stores: [demoTokens.schedule, demoTokens.walker],
      resources: [demoTokens.counter],
      eventTypes: DEMO_EVENT_TYPES,
      commands: [spawnWalkerCommand, despawnWalkerCommand],
    },
    systems: [counterSystem, walkerSystem],
    init(world) {
      const rng = world.rng.stream(INIT_STREAM);
      for (let i = 0; i < opts.walkers; i++)
        spawnWalker(
          world,
          rng.nextRange(-50, 50),
          rng.nextRange(-50, 50),
          undefined,
          'initial population',
        );
    },
    tokens: demoTokens,
  };
}
