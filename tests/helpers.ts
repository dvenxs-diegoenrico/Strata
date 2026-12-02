import { Simulation, createDemoDefinition } from '@strata/sim';
import type { SimConfig } from '@strata/sim';

export const cfg = (seed = 42, extra: Partial<SimConfig> = {}): SimConfig => ({
  seed,
  maxEntities: 4096,
  keepEventLog: true,
  ...extra,
});
export const demo = (walkers = 64) => createDemoDefinition({ walkers });
export const newSim = (seed = 42, walkers = 64, extra: Partial<SimConfig> = {}) =>
  Simulation.create(demo(walkers), cfg(seed, extra));
/** Scripted inputs covering spawn, despawn, stale despawn (generation safety). */
export function script(sim: Simulation<unknown>): void {
  sim.submit('walker.spawn', { x: 1, y: 2 }, 100);
  sim.submit('walker.spawn', { x: -4, y: 9 }, 100);
  sim.submit('walker.despawn', { id: 3 }, 500);
  sim.submit('walker.despawn', { id: 3 }, 600); // stale by then -> rejected, still logged
  sim.submit('walker.spawn', { x: 0, y: 0 }, 5000);
}
