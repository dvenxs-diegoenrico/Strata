import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import { lineageSim } from '../lineage/helpers';

/**
 * Golden hash for the M5 lineage world: seed 42, 100 years, a 50% harvest for year 3.
 * NEVER edit m5.golden.json to make this pass without stating in the commit and docs/PROGRESS.md
 * WHY the behaviour (a data file, a rule, a genesis draw, the hash or snapshot format) changed on purpose.
 * Recorded after the M5 calibration (see docs/PROGRESS.md, "Calibration changes").
 */
const golden = JSON.parse(readFileSync(join(import.meta.dirname, 'm5.golden.json'), 'utf8')) as {
  seed: number;
  years: number;
  hash: string;
};

describe('golden (lineage)', () => {
  it('seed 42 / 100 years with a lost harvest year still produces the recorded state', () => {
    const s = lineageSim(golden.seed);
    s.submit('world.setHarvest', { permille: 500, town: -1 }, 3 * 8064);
    s.submit('world.setHarvest', { permille: 1000, town: -1 }, 4 * 8064);
    s.advanceYears(golden.years);
    expect(s.stateHash()).toBe(golden.hash);
  }, 600_000);
});
