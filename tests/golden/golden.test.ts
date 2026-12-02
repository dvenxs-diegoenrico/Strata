import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import { newSim } from '../helpers';

/**
 * Golden hash for seed 42 / 10,000 ticks / 64 walkers.
 * NEVER edit m1.golden.json to make this pass without stating in the commit and
 * docs/PROGRESS.md WHY the simulation's behaviour (or hash/snapshot format) changed on purpose.
 */
const golden = JSON.parse(readFileSync(join(import.meta.dirname, 'm1.golden.json'), 'utf8')) as {
  seed: number;
  ticks: number;
  walkers: number;
  hash: string;
  note: string;
};

describe('golden', () => {
  it('seed 42, 10,000 ticks still produces the recorded state hash', () => {
    const s = newSim(golden.seed, golden.walkers);
    s.advanceTicks(golden.ticks);
    expect(s.stateHash()).toBe(golden.hash);
  });
});
