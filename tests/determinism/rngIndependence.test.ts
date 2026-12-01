import { Simulation, createDemoDefinition } from '@strata/sim';
import type { System } from '@strata/sim';
import { describe, expect, it } from 'vitest';
import { cfg } from '../helpers';

const base = createDemoDefinition({ walkers: 64 });
const extraSystem: System = {
  name: 'extra.noise',
  cadence: 'hour',
  reads: [],
  writes: [],
  streams: ['extra.noise'],
  run: (ctx) => {
    ctx.rng('extra.noise').nextU32();
  },
};

describe('RNG stream independence at world level', () => {
  it('adding a system with its own stream does not change the walkers', () => {
    const a = Simulation.create(base, cfg(42));
    const b = Simulation.create({ ...base, systems: [extraSystem, ...base.systems] }, cfg(42));
    a.advanceTicks(5000);
    b.advanceTicks(5000);
    const wa = a.world.store(base.tokens.walker);
    const wb = b.world.store(base.tokens.walker);
    expect(Array.from(wb.columns.x.subarray(0, 64))).toEqual(
      Array.from(wa.columns.x.subarray(0, 64)),
    );
    expect(Array.from(wb.columns.y.subarray(0, 64))).toEqual(
      Array.from(wa.columns.y.subarray(0, 64)),
    );
    expect(b.world.rng.exportStates().length).toBe(a.world.rng.exportStates().length + 1);
    expect(b.stateHash()).not.toBe(a.stateHash()); // the new stream exists, so whole-world hash differs
  });
});
