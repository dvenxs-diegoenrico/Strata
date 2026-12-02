import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import {
  Simulation,
  createLifeDefinition,
  parseMindData,
  parseWorldData,
  summarizeMind,
} from '@strata/sim';
import type { MindData, WorldData } from '@strata/sim';

const data = join(import.meta.dirname, '..', '..', 'data');
const read = (dir: string, f: string): unknown =>
  JSON.parse(readFileSync(join(data, dir, f), 'utf8')) as unknown;

export const loadWorldData = (): WorldData =>
  parseWorldData(
    read('world', 'goods.json'),
    read('world', 'terrain.json'),
    read('world', 'world.json'),
    read('world', 'names.json'),
  );
export const loadMindData = (): MindData =>
  parseMindData(
    read('people', 'mind.json'),
    read('people', 'verbs.json'),
    read('people', 'quirks.json'),
  );

export const lifeDef = () => createLifeDefinition(loadWorldData(), loadMindData());
export const lifeCfg = (seed: number, log = false) => ({
  seed,
  maxEntities: 4096,
  keepEventLog: log,
});
export const lifeSim = (seed = 42, opts: { log?: boolean; verify?: boolean } = {}) =>
  Simulation.create(lifeDef(), lifeCfg(seed, opts.log ?? false), { verify: opts.verify ?? false });
export type LifeSim = ReturnType<typeof lifeSim>;
export const msum = (s: LifeSim) => summarizeMind(s.world, s.def.tokens);
export const YEAR = 8064;
export const DAY = 24;
