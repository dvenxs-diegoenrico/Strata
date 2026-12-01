import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { Simulation, createWorldDefinition, parseWorldData, summarizeWorld } from '@strata/sim';
import type { WorldData } from '@strata/sim';

const dir = join(import.meta.dirname, '..', '..', 'data', 'world');
const read = (f: string): unknown => JSON.parse(readFileSync(join(dir, f), 'utf8')) as unknown;
export const loadWorldData = (): WorldData =>
  parseWorldData(read('goods.json'), read('terrain.json'), read('world.json'), read('names.json'));

export const worldDef = (data = loadWorldData()) => createWorldDefinition(data);
export const worldCfg = (seed: number, log = false) => ({
  seed,
  maxEntities: 2048,
  keepEventLog: log,
});
export const worldSim = (seed = 42, opts: { log?: boolean; verify?: boolean } = {}) =>
  Simulation.create(worldDef(), worldCfg(seed, opts.log ?? false), {
    verify: opts.verify ?? false,
  });
export type WorldSim = ReturnType<typeof worldSim>;
export const wsum = (s: WorldSim) => summarizeWorld(s.world, s.def.tokens);
export const YEAR = 8064;
export const DAY = 24;

/** Advances day by day, calling `f` after each day (cheap column reads only). */
export function eachDay(s: WorldSim, days: number, f: (day: number) => void): void {
  for (let d = 0; d < days; d++) {
    s.advanceTicks(DAY);
    f(d);
  }
}
