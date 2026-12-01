import { describe, expect, it } from 'vitest';
import { Xoshiro128 } from './xoshiro128';

const M = 0xffffffffn;
const rotl = (x: bigint, k: bigint): bigint => ((x << k) | (x >> (32n - k))) & M;

function* reference(init: readonly [number, number, number, number]): Generator<number> {
  let [s0, s1, s2, s3] = init.map(BigInt) as [bigint, bigint, bigint, bigint];
  for (;;) {
    const result = (rotl((s1 * 5n) & M, 7n) * 9n) & M;
    const t = (s1 << 9n) & M;
    s2 ^= s0;
    s3 ^= s1;
    s1 ^= s2;
    s0 ^= s3;
    s2 ^= t;
    s3 = rotl(s3, 11n);
    yield Number(result);
  }
}

describe('Xoshiro128**', () => {
  it('matches a BigInt reference implementation over 100k outputs', () => {
    const init = [0x12345678, 0x9abcdef0, 0xdeadbeef, 0x0badf00d] as const;
    const fast = new Xoshiro128(...init);
    const ref = reference(init);
    for (let i = 0; i < 100_000; i++) expect(fast.nextU32()).toBe(ref.next().value);
  });
  it('produces unsigned 32-bit integers', () => {
    const r = new Xoshiro128(1, 2, 3, 4);
    for (let i = 0; i < 1000; i++) {
      const v = r.nextU32();
      expect(Number.isInteger(v) && v >= 0 && v <= 0xffffffff).toBe(true);
    }
  });
  it('rejects the all-zero state', () => {
    expect(() => new Xoshiro128(0, 0, 0, 0)).toThrow();
  });
  it('state can be exported and restored', () => {
    const a = new Xoshiro128(5, 6, 7, 8);
    for (let i = 0; i < 10; i++) a.nextU32();
    const b = new Xoshiro128(1, 1, 1, 1);
    b.setState(a.getState());
    for (let i = 0; i < 50; i++) expect(b.nextU32()).toBe(a.nextU32());
  });
});
