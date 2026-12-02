import { Simulation } from '@strata/sim';
import { describe, expect, it } from 'vitest';
import { YEAR, lineageDef, lineageSim } from './helpers';

describe('lineage determinism', () => {
  it('same seed, same hash after 5 years; another seed differs', () => {
    const a = lineageSim(7).advanceYears(5);
    const b = lineageSim(7).advanceYears(5);
    const c = lineageSim(8).advanceYears(5);
    expect(a.stateHash()).toBe(b.stateHash());
    expect(a.stateHash()).not.toBe(c.stateHash());
  });

  it(
    'verify mode proves every system declares what it touches (one full year, so the yearly systems run too)',
    { timeout: 300_000 },
    () => {
      const s = lineageSim(3, { verify: true, maxEntities: 8192 });
      s.advanceYears(1);
      s.world.assertConsistent();
    },
  );

  it('snapshot mid-run (mid-pregnancies) equals a straight run', () => {
    const straight = lineageSim(11).advanceYears(6);
    const half = lineageSim(11).advanceYears(3);
    const pregnant = half.world.store(half.def.tokens.kin);
    let carrying = 0;
    pregnant.forEach((id) => {
      if (pregnant.get(id, 'pregnantUntil') > half.tick) carrying++;
    });
    expect(carrying).toBeGreaterThan(0);
    const restored = Simulation.loadSnapshot(lineageDef(), half.saveSnapshot(), {
      keepEventLog: false,
    });
    restored.advanceYears(3);
    expect(restored.stateHash()).toBe(straight.stateHash());
  });

  it('replay with a lost harvest equals a straight run', () => {
    const run = () => {
      const s = lineageSim(5);
      s.submit('world.setHarvest', { permille: 300, town: -1 }, 2 * YEAR);
      s.submit('world.setHarvest', { permille: 1000, town: -1 }, 3 * YEAR);
      return s;
    };
    const a = run().advanceYears(5);
    const b = Simulation.replay(
      lineageDef(),
      { seed: 5, maxEntities: 65_536 },
      a.commandLog().all(),
      5 * YEAR,
    );
    expect(b.stateHash()).toBe(a.stateHash());
  });
});
