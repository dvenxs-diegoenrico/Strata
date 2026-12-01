import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import { econSim } from '../economy/helpers';

/**
 * Golden hash for the M2 economy: seed 42, 100 years, a 50% harvest for one year starting in year 3.
 * NEVER edit m2.golden.json to make this pass without stating in the commit and docs/PROGRESS.md
 * WHY the economy's behaviour (or a data file / hash / snapshot format) changed on purpose.
 */
const golden = JSON.parse(readFileSync(join(import.meta.dirname, 'm2.golden.json'), 'utf8')) as {
  seed: number;
  years: number;
  hash: string;
  population: number;
  starved: number;
};

describe('golden (economy)', () => {
  it('seed 42 / 100 years with a lost harvest year still produces the recorded state', () => {
    const s = econSim(golden.seed);
    s.submit('economy.setHarvest', { permille: 500 }, 3 * 8064);
    s.submit('economy.setHarvest', { permille: 1000 }, 4 * 8064);
    s.advanceYears(golden.years);
    expect(s.stateHash()).toBe(golden.hash);
  });
});
