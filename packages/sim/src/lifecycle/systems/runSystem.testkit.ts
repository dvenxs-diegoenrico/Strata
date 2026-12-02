import { cadenceFlags } from '../../kernel/clock/calendar';
import { Pipeline } from '../../kernel/pipeline/pipeline';
import type { System } from '../../kernel/pipeline/system';
import type { World } from '../../kernel/world/world';

/** Runs one real system through a one-system pipeline at `tick` in verify mode (undeclared access throws). */
export function runSystem(world: World, sys: System, tick: number): void {
  world.events.beginTick(tick);
  new Pipeline([sys], world.schema).runTick(world, tick, cadenceFlags(tick), true);
}
