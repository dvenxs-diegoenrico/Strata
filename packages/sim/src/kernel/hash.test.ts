import { describe, expect, it } from 'vitest';
import { Hasher, hashBytes } from './hash';

describe('Hasher', () => {
  it('is deterministic and 16 hex chars', () => {
    const a = new Hasher().u32(1).u32(2).digest();
    const b = new Hasher().u32(1).u32(2).digest();
    expect(a).toBe(b);
    expect(a).toMatch(/^[0-9a-f]{16}$/);
  });
  it('is order and content sensitive', () => {
    const d = (...xs: number[]) => xs.reduce((h, x) => h.u32(x), new Hasher()).digest();
    expect(d(1, 2)).not.toBe(d(2, 1));
    expect(d(1, 2)).not.toBe(d(1, 3));
    expect(d(1)).not.toBe(d(1, 0));
    expect(d()).not.toBe(d(0));
  });
  it('distinguishes byte strings by content and length', () => {
    expect(hashBytes(new Uint8Array([1, 2, 3]))).not.toBe(hashBytes(new Uint8Array([1, 2, 3, 0])));
    expect(hashBytes(new Uint8Array([]))).not.toBe(hashBytes(new Uint8Array([0])));
  });
  it('normalises -0 and rejects non-finite floats', () => {
    expect(new Hasher().f64(-0).digest()).toBe(new Hasher().f64(0).digest());
    expect(() => new Hasher().f64(NaN)).toThrow();
    expect(() => new Hasher().f64(Infinity)).toThrow();
  });
  it('hashes strings with length framing', () => {
    expect(new Hasher().str('ab').str('c').digest()).not.toBe(
      new Hasher().str('a').str('bc').digest(),
    );
  });
  it('matches pinned vectors (algorithm must never drift silently)', () => {
    expect(hashBytes(new Uint8Array([]))).toBe(PINNED.empty);
    expect(hashBytes(Uint8Array.from('strata', (c) => c.charCodeAt(0)))).toBe(PINNED.strata);
    expect(new Hasher().u32(42).str('x').f64(1.5).digest()).toBe(PINNED.mixed);
  });
});

// Pinned from the first reviewed implementation. Changing the hash changes every golden value.
const PINNED = { empty: '77fef811597f1dc3', strata: '2e9b77710969bedc', mixed: 'cb6e8827a883bee3' };
