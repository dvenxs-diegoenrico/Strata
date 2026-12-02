import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { parseLifeData, parseLifecycleData } from '@strata/sim';
import { describe, expect, it } from 'vitest';
import {
  genesFixture,
  lifecycleFixture,
  surnamesFixture,
} from '../../packages/sim/src/lifecycle/fixtures';
import {
  medicineFixture,
  mortalityFixture,
} from '../../packages/sim/src/lifecycle/mortalityFixtures';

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
  it('loads the real mortality and medicine files through parseLifeData', () => {
    const d = parseLifeData({
      lifecycle: read('lifecycle.json'),
      genes: read('genes.json'),
      surnames: read('surnames.json'),
      mortality: read('mortality.json'),
      medicine: read('medicine.json'),
    });
    expect(d.medicine.tiers.map((t) => t.id)).toEqual(['T0', 'T1', 'T2', 'T3', 'T4', 'T5', 'T6']);
    expect(d.mortality.illnesses.map((i) => i.id)).toEqual([
      'fever',
      'flux',
      'lung',
      'pox',
      'wound',
    ]);
  });
  it('keeps the mortality and medicine fixtures identical to the real data files', () => {
    expect(read('mortality.json')).toEqual(mortalityFixture);
    expect(read('medicine.json')).toEqual(medicineFixture);
  });
});
