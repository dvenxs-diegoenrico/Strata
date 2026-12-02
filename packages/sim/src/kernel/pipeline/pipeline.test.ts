import { describe, expect, it } from 'vitest';
import { defineResource, defineStore } from '../world/tokens';
import { World } from '../world/world';
import { cadenceFlags } from '../clock/calendar';
import { Pipeline } from './pipeline';
import type { WorldSchema } from '../world/world';
import type { System } from './system';

const Pos = defineStore('pos', { x: 'i32' } as const);
const Other = defineStore('other', { y: 'i32' } as const);
const Count = defineResource('count', { n: 'u32' } as const);
const schema: WorldSchema = {
  stores: [Pos, Other],
  resources: [Count],
  eventTypes: ['t'],
  commands: [],
};
const world = (): World => new World({ seed: 1, maxEntities: 16, keepEventLog: true }, schema);

const sys = (name: string, over: Partial<System> = {}): System => ({
  name,
  cadence: 'hour',
  reads: [],
  writes: [],
  streams: [],
  run: () => undefined,
  ...over,
});

describe('Pipeline', () => {
  it('runs systems in declared order and gates by cadence', () => {
    const trace: string[] = [];
    const p = new Pipeline(
      [
        sys('a', { run: () => trace.push('a') }),
        sys('d', { cadence: 'day', run: () => trace.push('d') }),
        sys('b', { run: () => trace.push('b') }),
      ],
      schema,
    );
    const w = world();
    p.runTick(w, 0, cadenceFlags(0), false);
    p.runTick(w, 1, cadenceFlags(1), false);
    expect(trace).toEqual(['a', 'd', 'b', 'a', 'b']);
  });
  it('rejects duplicate names, unknown tokens, bad stream names', () => {
    expect(() => new Pipeline([sys('a'), sys('a')], schema)).toThrow(/duplicate/i);
    const Ghost = defineStore('ghost', { z: 'u8' } as const);
    expect(() => new Pipeline([sys('a', { reads: [Ghost] })], schema)).toThrow(/unknown/i);
    expect(() => new Pipeline([sys('a', { streams: ['Bad Name'] })], schema)).toThrow();
  });
  it('only exposes declared stores/resources/streams', () => {
    const w = world();
    const p = new Pipeline(
      [
        sys('a', {
          reads: [Pos],
          writes: [Count],
          streams: ['s.a'],
          run: (ctx) => {
            ctx.store(Pos);
            ctx.resource(Count);
            ctx.rng('s.a');
            expect(() => ctx.store(Other)).toThrow(/not declared/);
            expect(() => ctx.rng('s.b')).toThrow(/not declared/);
            expect(() => ctx.spawn()).toThrow(/not declared/);
          },
        }),
      ],
      schema,
    );
    p.runTick(w, 0, cadenceFlags(0), false);
  });
  it('reports the live entity count and the fixed capacity to any system (read-only)', () => {
    const w = world();
    w.spawn();
    w.spawn();
    const seen: { alive: number; capacity: number }[] = [];
    const p = new Pipeline(
      [
        sys('a', { run: (ctx) => seen.push(ctx.entityCount()) }),
        sys('b', {
          mayChangeEntities: true,
          run: (ctx) => {
            ctx.spawn();
            seen.push(ctx.entityCount());
          },
        }),
      ],
      schema,
    );
    p.runTick(w, 0, cadenceFlags(0), true);
    expect(seen).toEqual([
      { alive: 2, capacity: 16 },
      { alive: 3, capacity: 16 },
    ]);
  });
  it('verifyAccess catches undeclared writes (store, resource, rng, entities)', () => {
    const mkP = (run: System['run'], over: Partial<System> = {}) =>
      new Pipeline([sys('bad', { reads: [Pos], run, ...over })], schema);
    const w = world();
    const id = w.spawn();
    w.store(Other).add(id);
    expect(() =>
      mkP(() => {
        w.store(Other).set(id, 'y', 5);
      }).runTick(w, 0, cadenceFlags(0), true),
    ).toThrow(/undeclared write/i);
    expect(() =>
      mkP(() => {
        w.resource(Count).set('n', 1);
      }).runTick(w, 0, cadenceFlags(0), true),
    ).toThrow(/undeclared write/i);
    expect(() =>
      mkP(() => {
        w.rng.stream('sneaky').nextU32();
      }).runTick(w, 0, cadenceFlags(0), true),
    ).toThrow(/undeclared write/i);
    expect(() =>
      mkP(() => {
        w.spawn();
      }).runTick(w, 0, cadenceFlags(0), true),
    ).toThrow(/undeclared write/i);
    expect(() =>
      mkP(
        () => {
          w.resource(Count).set('n', 2);
        },
        { writes: [Count] },
      ).runTick(w, 0, cadenceFlags(0), true),
    ).not.toThrow();
  });
  it('signature depends on order, names, cadence and declarations', () => {
    const sig = (...s: System[]) => new Pipeline(s, schema).signature;
    const a = sys('a');
    const b = sys('b');
    expect(sig(a, b)).toBe(sig(a, b));
    expect(sig(a, b)).not.toBe(sig(b, a));
    expect(sig(a)).not.toBe(sig(sys('a', { cadence: 'day' })));
    expect(sig(a)).not.toBe(sig(sys('a', { writes: [Count] })));
  });
});
