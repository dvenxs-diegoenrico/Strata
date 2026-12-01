import { describe, expect, it } from 'vitest';
import { BinaryReader, BinaryWriter } from '../snapshot/binary';
import { GridStore } from './gridStore';

const spec = { h: 'u8', t: 'i16', f: 'f32' } as const;

describe('GridStore', () => {
  it('is a dense typed-array grid with named columns', () => {
    const g = new GridStore('tiles', spec, 12);
    expect(g.size).toBe(12);
    expect(g.columns.h.length).toBe(12);
    g.set(3, 'h', 200);
    g.set(3, 't', -40);
    expect([g.get(3, 'h'), g.get(3, 't'), g.get(4, 'h')]).toEqual([200, -40, 0]);
  });
  it('validates indexes and values', () => {
    const g = new GridStore('tiles', spec, 4);
    expect(() => g.set(4, 'h', 1)).toThrow();
    expect(() => g.set(-1, 'h', 1)).toThrow();
    expect(() => g.get(9, 'h')).toThrow();
    expect(() => g.set(0, 'h', 256)).toThrow();
    expect(() => g.set(0, 'f', NaN)).toThrow();
  });
  it('round-trips through the binary codec and rejects shape mismatches', () => {
    const g = new GridStore('tiles', spec, 5);
    for (let i = 0; i < 5; i++) g.set(i, 'h', i * 50);
    g.set(2, 'f', 1.5);
    const w = new BinaryWriter();
    g.write(w);
    const h = new GridStore('tiles', spec, 5);
    h.read(new BinaryReader(w.finish()));
    expect(Array.from(h.columns.h)).toEqual([0, 50, 100, 150, 200]);
    expect(h.get(2, 'f')).toBe(1.5);
    expect(() => new GridStore('tiles', spec, 6).read(new BinaryReader(w.finish()))).toThrow();
    expect(() => new GridStore('other', spec, 5).read(new BinaryReader(w.finish()))).toThrow();
  });
  it('refuses to serialise non-finite floats', () => {
    const g = new GridStore('tiles', spec, 2);
    g.columns.f[1] = Infinity;
    expect(() => g.write(new BinaryWriter())).toThrow();
  });
});
