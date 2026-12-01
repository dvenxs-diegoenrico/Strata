import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { parseLifecycleData } from '@strata/sim';
import { describe, expect, it } from 'vitest';
import {
  genesFixture,
  lifecycleFixture,
  surnamesFixture,
} from '../../packages/sim/src/lifecycle/fixtures';

const dir = join(import.meta.dirname, '..', '..', 'data', 'people');
const read = (f: string): unknown => JSON.parse(readFileSync(join(dir, f), 'utf8')) as unknown;

describe('lifecycle data files', () => {
  it('loads the real data files', () => {
    const d = parseLifecycleData(read('lifecycle.json'), read('genes.json'), read('surnames.json'));
    expect(d.lifecycle.stages.map((s) => s.startAge)).toEqual([0, 5, 13, 18, 30, 50, 65]);
    expect(d.surnames.length).toBeGreaterThanOrEqual(50);
  });
  it('keeps the sim-side fixtures identical to the real data files', () => {
    expect(read('lifecycle.json')).toEqual(lifecycleFixture);
    expect(read('genes.json')).toEqual(genesFixture);
    expect(read('surnames.json')).toEqual(surnamesFixture);
  });
});
