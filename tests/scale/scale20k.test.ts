import { Simulation, createDemoDefinition } from '@strata/sim';
import { describe, expect, it } from 'vitest';

describe('scale: 20,000 agents', () => {
  it('stays deterministic and consistent over 100 days with the event log off', () => {
    const mk = () =>
      Simulation.create(createDemoDefinition({ walkers: 20_000 }), {
        seed: 7,
        maxEntities: 32_768,
        keepEventLog: false,
      });
    const a = mk();
    a.advanceDays(100);
    a.world.assertConsistent();
    const b = mk();
    b.advanceDays(100);
    expect(a.stateHash()).toBe(b.stateHash());
    expect(a.world.events.nextId).toBeGreaterThan(200_000); // ~1/7 of 20k agents move per day
  });
});
