import { Simulation, createDemoDefinition } from '@strata/sim';
import { describe, expect, it } from 'vitest';
import { parseCliArgs } from './args';
import { runCli } from './run';

const DATA = '/virtual/data';
const ECON = `${DATA}/economy`;
const files: Record<string, string> = {
  [`${ECON}/goods.json`]: JSON.stringify([
    { id: 'grain', name: 'Grain', tier: 'raw', nutrition: 1, spoilPpmPerDay: 2000 },
  ]),
  [`${ECON}/economy.json`]: JSON.stringify({
    staple: 'grain',
    scenario: { households: 10, householdSize: 4 },
    production: { maxOutputPerDay: 66, halfSaturationWorkers: 20 },
    pricing: {
      minPrice: 5,
      initialPrice: 10,
      maxPrice: 1000,
      stepPercent: 8,
      lowStockDays: 15,
      highStockDays: 45,
    },
    wages: { firmReserve: 500, payoutDivisor: 3 },
    hunger: { perDayUnfed: 5, recoverPerDayFed: 10, starveAt: 100 },
    endowment: { householdCoins: 400, firmCoins: 1000, firmGrain: 1800 },
  }),
};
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
      readText: (path: string): string => {
        const f = files[path];
        if (f === undefined) throw new Error(`ENOENT ${path}`);
        return f;
      },
      dataRoot: DATA,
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
  it('runs the economy world from data files and reports conservation + hash', () => {
    const c = capture();
    expect(runCli(['--seed', '1', '--years', '1', '--world', 'economy'], c.io)).toBe(0);
    const text = c.out.join('\n');
    expect(text).toContain('economy (M2)');
    expect(text).toContain('population: 40 (starved 0)');
    expect(text).toContain('money: 5000');
    expect(text).toContain('conserved: yes');
    expect(text).toMatch(/hash: [0-9a-f]{16}/);
  });
  it('applies --shock and reports starvation', () => {
    const c = capture();
    expect(
      runCli(['--seed', '1', '--years', '3', '--world', 'economy', '--shock', '1:0:336'], c.io),
    ).toBe(0);
    expect(c.out.join('\n')).not.toContain('starved 0)');
  });
  it('rejects --shock without the economy world, bad shocks, and missing data files', () => {
    const c = capture();
    expect(runCli(['--seed', '1', '--ticks', '5', '--shock', '1:500:10'], c.io)).toBe(2);
    expect(
      runCli(['--seed', '1', '--ticks', '5', '--world', 'economy', '--shock', 'oops'], c.io),
    ).toBe(2);
    expect(
      runCli(['--seed', '1', '--ticks', '5', '--world', 'economy', '--data', '/nope'], c.io),
    ).toBe(1);
  });
});

describe('life world arguments', () => {
  it('accepts --world life with --map and --chronicle', () => {
    const a = parseCliArgs([
      '--seed',
      '1',
      '--days',
      '2',
      '--world',
      'life',
      '--map',
      '--chronicle',
    ]);
    expect(a.world).toBe('life');
    expect(a.map && a.chronicle).toBe(true);
    expect(() => parseCliArgs(['--seed', '1', '--days', '2', '--world', 'nope'])).toThrow(/life/);
  });
});
