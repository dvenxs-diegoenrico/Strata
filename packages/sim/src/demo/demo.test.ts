import { describe, expect, it } from 'vitest';
import { Simulation } from '../kernel/simulation';
import { createDemoDefinition } from './demoPipeline';

describe('demo systems', () => {
  const make = (walkers = 14) =>
    Simulation.create(createDemoDefinition({ walkers }), { seed: 3, maxEntities: 1024 });
  it('counter counts every tick and every day boundary', () => {
    const s = make();
    s.advanceTicks(100);
    const c = s.world.resource(s.def.tokens.counter);
    expect(c.get('hours')).toBe(100);
    expect(c.get('days')).toBe(Math.ceil(100 / 24)); // day flag fires on ticks 0,24,48,72,96
  });
  it('each walker moves exactly once per week, on its own offset day', () => {
    const s = make();
    const before = s.world.events.length;
    s.advanceDays(14);
    const moves = s.world.events.since(before).filter((e) => e.type === 'walker.moved');
    expect(moves).toHaveLength(14 * 2);
    for (const m of moves) {
      const off = s.world.store(s.def.tokens.schedule).get(m.actors[0]!, 'dayOffset');
      expect(Math.floor(m.tick / 24) % 7).toBe(off);
    }
  });
  it('walkers spread across all 7 offsets', () => {
    const s = make(700);
    const sched = s.world.store(s.def.tokens.schedule).columns.dayOffset;
    const counts = new Array<number>(7).fill(0);
    for (let i = 0; i < 700; i++) counts[sched[i]!]!++;
    for (const n of counts) expect(Math.abs(n - 100)).toBeLessThan(25);
  });
});
