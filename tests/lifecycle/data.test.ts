import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { parseLifecycleData } from '@strata/sim';
import { describe, expect, it } from 'vitest';

const dir = join(import.meta.dirname, '..', '..', 'data', 'people');
const read = (f: string): unknown => JSON.parse(readFileSync(join(dir, f), 'utf8')) as unknown;

describe('lifecycle data files', () => {
  it('loads the real data files', () => {
    const d = parseLifecycleData(read('lifecycle.json'), read('genes.json'), read('surnames.json'));
    expect(d.lifecycle.stages.map((s) => s.startAge)).toEqual([0, 5, 13, 18, 30, 50, 65]);
    expect(d.surnames.length).toBeGreaterThanOrEqual(50);
  });
});
