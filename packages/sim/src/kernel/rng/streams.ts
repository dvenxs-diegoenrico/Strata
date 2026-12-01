import { Hasher } from '../hash';
import { Rng } from './rng';
import { SplitMix32 } from './splitmix32';
import { Xoshiro128 } from './xoshiro128';
import type { Xoshiro128State } from './xoshiro128';

const NAME_RE = /^[a-z][a-z0-9_.]{0,63}$/;
export const isValidStreamName = (name: string): boolean => NAME_RE.test(name);
export function assertStreamName(name: string): void {
  if (!isValidStreamName(name))
    throw new RangeError(`invalid RNG stream name '${name}' (use [a-z][a-z0-9_.]{0,63})`);
}

export interface StreamSnapshot {
  readonly name: string;
  readonly state: Xoshiro128State;
}

const TWO32 = 4294967296;

/**
 * Named, independent RNG streams split from one world seed.
 * A stream's initial state is a pure function of (seed, name) — never of creation order or of
 * other streams — so adding a stream cannot change any existing stream's rolls.
 */
export class RngStreams {
  private readonly streams = new Map<string, Rng>();
  private readonly seedLo: number;
  private readonly seedHi: number;

  constructor(readonly seed: number) {
    if (!Number.isSafeInteger(seed) || seed < 0)
      throw new RangeError('seed must be a non-negative safe integer');
    this.seedLo = seed % TWO32;
    this.seedHi = Math.floor(seed / TWO32);
  }

  stream(name: string): Rng {
    let rng = this.streams.get(name);
    if (rng === undefined) {
      assertStreamName(name);
      rng = new Rng(this.derive(name));
      this.streams.set(name, rng);
    }
    return rng;
  }

  private derive(name: string): Xoshiro128 {
    const [a, b] = new Hasher()
      .u32(0x53545241)
      .u32(this.seedLo)
      .u32(this.seedHi)
      .str(name)
      .digestParts();
    const sm = new SplitMix32(a ^ Math.imul(b, 0x9e3779b1));
    const s0 = sm.next();
    const s1 = sm.next();
    const s2 = sm.next();
    const s3 = sm.next();
    return new Xoshiro128(s0, s1, s2, (s0 | s1 | s2 | s3) === 0 ? 1 : s3);
  }

  /** All stream states, sorted by name (canonical order). */
  exportStates(): StreamSnapshot[] {
    return [...this.streams.keys()]
      .sort((x, y) => (x < y ? -1 : x > y ? 1 : 0))
      .map((name) => ({ name, state: this.stream(name).getState() }));
  }

  importStates(states: readonly StreamSnapshot[]): void {
    this.streams.clear();
    for (const s of states) {
      assertStreamName(s.name);
      const rng = new Rng(this.derive(s.name));
      rng.setState(s.state);
      this.streams.set(s.name, rng);
    }
  }
}
