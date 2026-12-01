import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import { worldSim } from '../world/helpers';

/**
 * Golden hash for the M3 world: seed 42, 100 years, a 50% harvest for year 3.
 * NEVER edit m3.golden.json to make this pass without stating in the commit and docs/PROGRESS.md
 * WHY the world's behaviour (or a data file / map generator / hash / snapshot format) changed on purpose.
 */
const golden = JSON.parse(readFileSync(join(import.meta.dirname, 'm3.golden.json'), 'utf8')) as {
  seed: number;
  years: number;
  hash: string;
};

describe('golden (world)', () => {
  it('seed 42 / 100 years with a lost harvest year still produces the recorded state', () => {
    const s = worldSim(golden.seed);
    s.submit('world.setHarvest', { permille: 500, town: -1 }, 3 * 8064);
    s.submit('world.setHarvest', { permille: 1000, town: -1 }, 4 * 8064);
    s.advanceYears(golden.years);
    expect(s.stateHash()).toBe(golden.hash);
  });
});
