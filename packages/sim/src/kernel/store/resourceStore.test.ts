import { describe, expect, it } from 'vitest';
import { BinaryReader, BinaryWriter } from '../snapshot/binary';
import { ResourceStore } from './resourceStore';

describe('ResourceStore', () => {
  it('holds typed singletons and round-trips', () => {
    const r = new ResourceStore('r', { n: 'u32', f: 'f64' } as const);
    r.set('n', 5);
    r.set('f', 2.5);
    const w = new BinaryWriter();
    r.write(w);
    const r2 = new ResourceStore('r', { n: 'u32', f: 'f64' } as const);
    r2.read(new BinaryReader(w.finish()));
    expect([r2.get('n'), r2.get('f')]).toEqual([5, 2.5]);
  });
  it('u32 wraps are not silent: set rejects out-of-range values', () => {
    const r = new ResourceStore('r', { n: 'u8' } as const);
    expect(() => r.set('n', 256)).toThrow();
    expect(() => r.set('n', 1.5)).toThrow();
  });
});
