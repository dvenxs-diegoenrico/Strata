import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import { lifeSim } from '../mind/helpers';

/**
 * Golden hash for the M4 life world: seed 42, 100 years, a 50% harvest for year 3.
 * NEVER edit m4.golden.json to make this pass without stating in the commit and docs/PROGRESS.md
 * WHY the behaviour (a data file, scoring rule, genesis draw, hash or snapshot format) changed on purpose.
 */
const golden = JSON.parse(readFileSync(join(import.meta.dirname, 'm4.golden.json'), 'utf8')) as {
  seed: number;
  years: number;
  hash: string;
};

describe('golden (life)', () => {
  it('seed 42 / 100 years with a lost harvest year still produces the recorded state', () => {
    const s = lifeSim(golden.seed);
    s.submit('world.setHarvest', { permille: 500, town: -1 }, 3 * 8064);
    s.submit('world.setHarvest', { permille: 1000, town: -1 }, 4 * 8064);
    s.advanceYears(golden.years);
    expect(s.stateHash()).toBe(golden.hash);
  });
});
