import { Simulation, createDemoDefinition } from '@strata/sim';
import { describe, expect, it } from 'vitest';
import { parseCliArgs } from './args';
import { runCli } from './run';

const capture = () => {
  const out: string[] = [];
  const err: string[] = [];
  let t = 0;
  return {
    out,
    err,
    io: {
      out: (s: string) => out.push(s),
      err: (s: string) => err.push(s),
      now: () => (t += 12.5),
    },
  };
};

describe('cli args', () => {
  it('parses seed + one duration option', () => {
    expect(parseCliArgs(['--seed', '42', '--ticks', '10000'])).toMatchObject({
      seed: 42,
      ticks: 10000,
    });
    expect(parseCliArgs(['--seed', '1', '--days', '2'])).toMatchObject({ ticks: 48 });
    expect(parseCliArgs(['--seed', '1', '--years', '1'])).toMatchObject({ ticks: 8064 });
  });
  it('rejects missing/invalid/conflicting args', () => {
    expect(() => parseCliArgs(['--ticks', '5'])).toThrow(/seed/);
    expect(() => parseCliArgs(['--seed', '1'])).toThrow(/ticks|days|years/);
    expect(() => parseCliArgs(['--seed', '1', '--ticks', '5', '--days', '1'])).toThrow(/one of/);
    expect(() => parseCliArgs(['--seed', 'abc', '--ticks', '5'])).toThrow();
    expect(() => parseCliArgs(['--seed', '1', '--ticks', '-5'])).toThrow();
    expect(() => parseCliArgs(['--seed', '1', '--ticks', '5', '--bogus'])).toThrow();
  });
});

describe('runCli', () => {
  it('prints tick count, elapsed ms and the same hash the library computes', () => {
    const c = capture();
    expect(runCli(['--seed', '42', '--ticks', '300'], c.io)).toBe(0);
    const text = c.out.join('\n');
    const s = Simulation.create(createDemoDefinition({ walkers: 64 }), {
      seed: 42,
      maxEntities: 4096,
      keepEventLog: false,
    });
    s.advanceTicks(300);
    expect(text).toContain('ticks: 300');
    expect(text).toMatch(/elapsed: 12\.5 ms/);
    expect(text).toContain(`hash: ${s.stateHash()}`);
  });
  it('exits non-zero with a message on bad args', () => {
    const c = capture();
    expect(runCli(['--seed'], c.io)).toBe(2);
    expect(c.err.join('')).toMatch(/seed/);
  });
});
