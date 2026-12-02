import fc from 'fast-check';
import { Simulation } from '@strata/sim';
import type { DemoTokens } from '@strata/sim';
import { describe, expect, it } from 'vitest';
import { cfg, demo, newSim, script } from '../helpers';

const TICKS = 10_000;
const run = (seed = 42, withScript = false) => {
  const s = newSim(seed);
  if (withScript) script(s);
  s.advanceTicks(TICKS);
  return s;
};

describe('determinism', () => {
  it('seed 42 / 10,000 ticks: identical hash across 3 fresh runs', () => {
    const hashes = [run(), run(), run()].map((s) => s.stateHash());
    expect(new Set(hashes).size).toBe(1);
    expect(run().tick).toBe(TICKS);
  });
  it('stepping tick by tick equals advanceTicks, days and years helpers', () => {
    const a = newSim();
    for (let i = 0; i < 480; i++) a.step();
    const b = newSim();
    b.advanceDays(20);
    expect(b.tick).toBe(480);
    expect(a.stateHash()).toBe(b.stateHash());
    const c = newSim();
    c.advanceUntil(480);
    expect(c.stateHash()).toBe(a.stateHash());
    const y = newSim();
    y.advanceYears(1);
    expect(y.tick).toBe(8064);
  });
  it('different seeds diverge', () => {
    expect(run(42).stateHash()).not.toBe(run(43).stateHash());
  });
  it('snapshot -> load -> continue equals a straight run (at several split points)', () => {
    const straight = run(42, true).stateHash();
    fc.assert(
      fc.property(fc.integer({ min: 0, max: TICKS }), (k) => {
        const a = newSim();
        script(a);
        a.advanceTicks(k);
        const bytes = a.saveSnapshot();
        const loaded = Simulation.loadSnapshot(demo(), bytes, { commands: a.commandLog() });
        expect(loaded.stateHash()).toBe(a.stateHash());
        loaded.advanceUntil(TICKS);
        a.advanceUntil(TICKS); // original keeps going too
        expect(loaded.stateHash()).toBe(straight);
        expect(a.stateHash()).toBe(straight);
      }),
      { numRuns: 12 },
    );
  });
  it('snapshot is byte-stable: save(load(save(x))) == save(x)', () => {
    const a = run(42, true);
    const bytes = a.saveSnapshot();
    expect(
      Simulation.loadSnapshot(demo(), bytes, { commands: a.commandLog() }).saveSnapshot(),
    ).toEqual(bytes);
  });
  it('verify mode (consistency + access checks every tick) never fires on the demo', () => {
    const s = Simulation.create(demo(), cfg(42), { verify: true });
    script(s);
    s.advanceTicks(2000);
    expect(s.tick).toBe(2000);
  });
  it('rejects tampered / mismatched snapshots', () => {
    const bytes = run(42).saveSnapshot();
    const flip = bytes.slice();
    flip[Math.floor(flip.length / 2)]! ^= 0xff;
    expect(() => Simulation.loadSnapshot(demo(), flip)).toThrow();
    expect(() => Simulation.loadSnapshot(demo(), bytes.subarray(0, bytes.length - 3))).toThrow();
    const bad = bytes.slice();
    bad[0] = 0;
    expect(() => Simulation.loadSnapshot(demo(), bad)).toThrow(/magic/i);
    const longer = new Uint8Array(bytes.length + 1);
    longer.set(bytes);
    expect(() => Simulation.loadSnapshot(demo(), longer)).toThrow();
  });
  it('a different schema/pipeline refuses to load a snapshot', () => {
    const bytes = run(42).saveSnapshot();
    const other = { ...demo(), systems: [...demo().systems].reverse() };
    expect(() => Simulation.loadSnapshot(other, bytes)).toThrow(/signature/i);
  });
  it('every snapshot section is hash-sensitive', () => {
    const base = run(42);
    const h0 = base.stateHash();
    const mutate = (f: (s: Simulation<DemoTokens>) => void): string => {
      const s = run(42);
      f(s);
      return s.stateHash();
    };
    expect(mutate((s) => s.world.rng.stream('extra.stream').nextU32())).not.toBe(h0);
    expect(mutate((s) => s.world.rng.stream('demo.walker.move').nextU32())).not.toBe(h0);
    expect(mutate((s) => s.world.spawn())).not.toBe(h0);
    expect(mutate((s) => s.world.events.emit({ type: 'walker.moved' }))).not.toBe(h0);
    expect(mutate((s) => s.world.resource(s.def.tokens.counter).set('hours', 1))).not.toBe(h0);
    expect(
      mutate((s) => {
        s.world.store(s.def.tokens.walker).columns.x[0]! += 1;
      }),
    ).not.toBe(h0);
    expect(mutate((s) => s.step())).not.toBe(h0);
  });
});
