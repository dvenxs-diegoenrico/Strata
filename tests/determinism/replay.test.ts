import { Simulation, parseCommandLog } from '@strata/sim';
import { describe, expect, it } from 'vitest';
import { cfg, demo, newSim, script } from '../helpers';

const TICKS = 10_000;

describe('replay: seed + command log = same state', () => {
  const live = newSim();
  script(live);
  live.advanceTicks(TICKS);
  const liveHash = live.stateHash();

  it('replaying from seed + log reproduces the hash (via JSON round trip)', () => {
    const json = live.commandLog().toJSON();
    const log = parseCommandLog(json, demo().schema.commands);
    const re = Simulation.replay(demo(), cfg(42), log.all(), TICKS);
    expect(re.stateHash()).toBe(liveHash);
  });
  it('commands actually changed the world', () => {
    expect(newSim().advanceTicks(TICKS).stateHash()).not.toBe(liveHash);
  });
  it('a different log gives a different hash', () => {
    const other = newSim();
    other.submit('walker.spawn', { x: 1, y: 2 }, 100);
    other.advanceTicks(TICKS);
    expect(other.stateHash()).not.toBe(liveHash);
  });
  it('snapshot mid-run + the log reproduces the hash', () => {
    const a = newSim();
    script(a);
    a.advanceTicks(550); // after the first despawn, before the stale one
    const loaded = Simulation.loadSnapshot(demo(), a.saveSnapshot(), { commands: a.commandLog() });
    loaded.advanceUntil(TICKS);
    expect(loaded.stateHash()).toBe(liveHash);
  });
  it('commands apply at their tick, before systems, and are ordered', () => {
    const s = newSim(42, 0);
    s.submit('walker.spawn', { x: 1, y: 1 }, 3);
    s.submit('walker.spawn', { x: 2, y: 2 }, 3);
    s.advanceTicks(3);
    expect(s.world.store(s.def.tokens.walker).count).toBe(0);
    s.step();
    const w = s.world.store(s.def.tokens.walker);
    expect([w.columns.x[0], w.columns.x[1]]).toEqual([1, 2]);
  });
  it('stale-id commands emit command.rejected but stay in the log', () => {
    const s = newSim(42, 0);
    s.submit('walker.despawn', { id: 12345 }, 1);
    s.advanceTicks(2);
    expect(s.world.events.since(0).some((e) => e.type === 'command.rejected')).toBe(true);
    expect(s.commandLog().all()).toHaveLength(1);
  });
  it('submit validates: past ticks, unknown types, bad payloads', () => {
    const s = newSim();
    s.advanceTicks(10);
    expect(() => s.submit('walker.spawn', { x: 0, y: 0 }, 5)).toThrow();
    expect(() => s.submit('nope', {})).toThrow();
    expect(() => s.submit('walker.spawn', { x: 'a' })).toThrow();
    expect(s.commandLog().all()).toHaveLength(0);
    expect(s.submit('walker.spawn', { x: 0, y: 0 }).tick).toBe(10); // default: next tick to run
  });
  it('events carry cause chains: spawn command -> walker.spawned; moves chain to previous move', () => {
    const s = newSim(42, 0);
    s.submit('walker.spawn', { x: 0, y: 0 }, 0);
    s.advanceDays(30);
    const ev = s.world.events.since(0);
    const spawned = ev.find((e) => e.type === 'walker.spawned')!;
    const applied = ev.find((e) => e.type === 'command.issued')!;
    expect(spawned.causes).toEqual([applied.id]);
    const moves = ev.filter((e) => e.type === 'walker.moved');
    expect(moves.length).toBeGreaterThanOrEqual(4);
    expect(moves[0]!.causes).toEqual([spawned.id]);
    expect(moves[1]!.causes).toEqual([moves[0]!.id]);
  });
});
