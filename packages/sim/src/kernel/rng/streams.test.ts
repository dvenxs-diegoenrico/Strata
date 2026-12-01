import fc from 'fast-check';
import { describe, expect, it } from 'vitest';
import { RngStreams } from './streams';

const roll = (s: RngStreams, name: string, n: number): number[] =>
  Array.from({ length: n }, () => s.stream(name).nextU32());

describe('RngStreams', () => {
  it('same (seed,name) gives the same sequence', () => {
    expect(roll(new RngStreams(42), 'a', 20)).toEqual(roll(new RngStreams(42), 'a', 20));
  });
  it('different names or seeds give different sequences', () => {
    const base = roll(new RngStreams(42), 'a', 16);
    expect(roll(new RngStreams(42), 'b', 16)).not.toEqual(base);
    expect(roll(new RngStreams(43), 'a', 16)).not.toEqual(base);
  });
  it('accepts 53-bit seeds and uses the high bits', () => {
    expect(roll(new RngStreams(2 ** 40 + 7), 'a', 8)).not.toEqual(roll(new RngStreams(7), 'a', 8));
    expect(() => new RngStreams(-1)).toThrow();
    expect(() => new RngStreams(1.5)).toThrow();
    expect(() => new RngStreams(2 ** 53)).toThrow();
  });
  it('validates stream names', () => {
    const s = new RngStreams(1);
    for (const bad of ['', 'A', '1a', 'a b', 'x'.repeat(65)]) expect(() => s.stream(bad)).toThrow();
    expect(() => s.stream('kernel.schedule_2')).not.toThrow();
  });
  it('never yields an all-zero state', () => {
    fc.assert(
      fc.property(
        fc.nat({ max: 2 ** 31 }),
        fc.stringMatching(/^[a-z][a-z0-9_.]{0,20}$/),
        (seed, name) => {
          const st = new RngStreams(seed).stream(name).getState();
          expect(st.some((x) => x !== 0)).toBe(true);
        },
      ),
    );
  });
  it('INDEPENDENCE: consuming/creating other streams never changes stream A', () => {
    const alone = roll(new RngStreams(7), 'a', 100);
    const s = new RngStreams(7);
    const out: number[] = [];
    for (let i = 0; i < 100; i++) {
      s.stream(`other.${i % 5}`).nextU32();
      out.push(s.stream('a').nextU32());
      s.stream('zzz').nextFloat();
    }
    expect(out).toEqual(alone);
  });
  it('INDEPENDENCE: creation order does not matter', () => {
    const s1 = new RngStreams(9);
    s1.stream('a');
    s1.stream('b');
    const s2 = new RngStreams(9);
    s2.stream('b');
    s2.stream('a');
    expect(roll(s1, 'b', 10)).toEqual(roll(s2, 'b', 10));
  });
  it('export/import round-trips and continues identically; names are sorted', () => {
    const a = new RngStreams(3);
    roll(a, 'z', 5);
    roll(a, 'm', 7);
    const exported = a.exportStates();
    expect(exported.map((e) => e.name)).toEqual(['m', 'z']);
    const b = new RngStreams(3);
    b.importStates(exported);
    expect(roll(b, 'z', 10)).toEqual(roll(a, 'z', 10));
    expect(roll(b, 'm', 10)).toEqual(roll(a, 'm', 10));
  });
});
