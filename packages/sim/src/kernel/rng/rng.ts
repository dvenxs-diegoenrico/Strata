import type { Xoshiro128, Xoshiro128State } from './xoshiro128';

const TWO32 = 4294967296;

/** Convenience sampling API over one xoshiro128** generator (one stream). */
export class Rng {
  constructor(private readonly gen: Xoshiro128) {}

  nextU32(): number {
    return this.gen.nextU32();
  }

  /** Uniform float in [0, 1) with 32 bits of resolution. */
  nextFloat(): number {
    return this.gen.nextU32() / TWO32;
  }

  /** Unbiased integer in [0, bound) for 1 <= bound <= 2^32 (rejection sampling). */
  nextInt(bound: number): number {
    if (!Number.isInteger(bound) || bound < 1 || bound > TWO32) {
      throw new RangeError(`nextInt: bound must be an integer in [1, 2^32], got ${String(bound)}`);
    }
    if (bound === TWO32) return this.gen.nextU32();
    const limit = TWO32 - (TWO32 % bound); // accept values below the largest multiple of bound
    for (;;) {
      const v = this.gen.nextU32();
      if (v < limit) return v % bound;
    }
  }

  /** Unbiased integer in [lo, hi], inclusive. */
  nextRange(lo: number, hi: number): number {
    if (!Number.isInteger(lo) || !Number.isInteger(hi) || hi < lo)
      throw new RangeError('nextRange: bad bounds');
    return lo + this.nextInt(hi - lo + 1);
  }

  /** True with probability p (0 never, 1 always). */
  chance(p: number): boolean {
    if (!(p >= 0 && p <= 1)) throw new RangeError('chance: p must be within [0, 1]');
    if (p === 0) return false;
    if (p === 1) return true;
    return this.nextFloat() < p;
  }

  getState(): Xoshiro128State {
    return this.gen.getState();
  }
  setState(s: Xoshiro128State): void {
    this.gen.setState(s);
  }
}
