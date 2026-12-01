/**
 * 64-bit non-cryptographic hash built from two independent 32-bit murmur-style lanes.
 * Pure integer arithmetic (Math.imul), identical on every JS engine.
 * Used for state hashes, snapshot trailers, event chain and signatures.
 * NOTE: changing this changes every golden value; pinned vectors live in hash.test.ts.
 */
const C1 = 0xcc9e2d51;
const C2 = 0x1b873593;

const rotl = (x: number, r: number): number => (x << r) | (x >>> (32 - r));

function fmix(input: number): number {
  let h = input;
  h ^= h >>> 16;
  h = Math.imul(h, 0x85ebca6b);
  h ^= h >>> 13;
  h = Math.imul(h, 0xc2b2ae35);
  h ^= h >>> 16;
  return h >>> 0;
}

const hex8 = (n: number): string => n.toString(16).padStart(8, '0');

export type HasherState = readonly [number, number, number];

export class Hasher {
  private h1 = 0x9747b28c | 0;
  private h2 = 0x2545f491 | 0;
  private n = 0;
  private readonly scratch = new DataView(new ArrayBuffer(8));

  u32(x: number): this {
    const w = x | 0;
    let k1 = Math.imul(w, C1);
    k1 = rotl(k1, 15);
    k1 = Math.imul(k1, C2);
    this.h1 ^= k1;
    this.h1 = rotl(this.h1, 13);
    this.h1 = (Math.imul(this.h1, 5) + 0xe6546b64) | 0;

    let k2 = Math.imul(w, C2);
    k2 = rotl(k2, 16);
    k2 = Math.imul(k2, C1);
    this.h2 ^= k2;
    this.h2 = rotl(this.h2, 17);
    this.h2 = (Math.imul(this.h2, 5) + 0x52dce729) | 0;

    this.n = (this.n + 1) >>> 0;
    return this;
  }

  /** Hashes a finite float canonically (-0 hashes as 0). Throws on NaN/Infinity. */
  f64(x: number): this {
    if (!Number.isFinite(x)) throw new RangeError(`Hasher.f64: non-finite value ${String(x)}`);
    this.scratch.setFloat64(0, x === 0 ? 0 : x, true);
    this.u32(this.scratch.getUint32(0, true));
    return this.u32(this.scratch.getUint32(4, true));
  }

  /** Length-framed UTF-16 string. */
  str(s: string): this {
    this.u32(s.length);
    for (let i = 0; i < s.length; i++) this.u32(s.charCodeAt(i));
    return this;
  }

  /** Length-framed bytes, consumed as little-endian 32-bit words. */
  bytes(b: Uint8Array): this {
    this.u32(b.length);
    const full = b.length & ~3;
    for (let i = 0; i < full; i += 4) {
      this.u32(b[i]! | (b[i + 1]! << 8) | (b[i + 2]! << 16) | (b[i + 3]! << 24));
    }
    let tail = 0;
    for (let i = full, s = 0; i < b.length; i++, s += 8) tail |= b[i]! << s;
    if (full !== b.length) this.u32(tail);
    return this;
  }

  digestParts(): readonly [number, number] {
    let a = this.h1 ^ this.n;
    let b = this.h2 ^ this.n;
    a = (a + b) | 0;
    b = (b + a) | 0;
    a = fmix(a);
    b = fmix(b);
    a = (a + b) | 0;
    b = (b + a) | 0;
    return [a >>> 0, b >>> 0];
  }

  digest(): string {
    const [a, b] = this.digestParts();
    return hex8(a) + hex8(b);
  }

  getState(): HasherState {
    return [this.h1 >>> 0, this.h2 >>> 0, this.n];
  }

  setState(s: HasherState): void {
    this.h1 = s[0] | 0;
    this.h2 = s[1] | 0;
    this.n = s[2] >>> 0;
  }
}

export const hashBytes = (bytes: Uint8Array): string => new Hasher().bytes(bytes).digest();
