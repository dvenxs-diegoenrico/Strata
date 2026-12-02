import { describe, expect, it } from 'vitest';
import { BinaryReader, BinaryWriter } from '../snapshot/binary';
import { EntityAllocator } from './allocator';
import { idGen, idIndex } from './entityId';

describe('EntityAllocator', () => {
  it('allocates ascending indices with generation 0', () => {
    const a = new EntityAllocator(8);
    const ids = [a.allocate(), a.allocate(), a.allocate()];
    expect(ids.map(idIndex)).toEqual([0, 1, 2]);
    expect(ids.map(idGen)).toEqual([0, 0, 0]);
    expect(a.aliveCount).toBe(3);
  });
  it('reuses a freed slot with generation+1; stale id is dead', () => {
    const a = new EntityAllocator(8);
    const first = a.allocate();
    a.allocate();
    a.free(first);
    expect(a.isAlive(first)).toBe(false);
    const again = a.allocate();
    expect(idIndex(again)).toBe(idIndex(first));
    expect(idGen(again)).toBe(1);
    expect(a.isAlive(again)).toBe(true);
    expect(a.isAlive(first)).toBe(false);
  });
  it('reuses freed slots in FIFO order', () => {
    const a = new EntityAllocator(8);
    const ids = [a.allocate(), a.allocate(), a.allocate()];
    a.free(ids[2]!);
    a.free(ids[0]!);
    expect(idIndex(a.allocate())).toBe(2);
    expect(idIndex(a.allocate())).toBe(0);
  });
  it('double free, stale free and exhaustion throw', () => {
    const a = new EntityAllocator(2);
    const x = a.allocate();
    a.free(x);
    expect(() => a.free(x)).toThrow();
    a.allocate();
    a.allocate();
    expect(() => a.allocate()).toThrow(/capacity/i);
  });
  it('forEachAlive visits ascending index', () => {
    const a = new EntityAllocator(8);
    const ids = [0, 1, 2, 3].map(() => a.allocate());
    a.free(ids[1]!);
    const seen: number[] = [];
    a.forEachAlive((id) => seen.push(idIndex(id)));
    expect(seen).toEqual([0, 2, 3]);
  });
  it('serialises and restores exactly (including free queue order)', () => {
    const a = new EntityAllocator(16);
    const ids = Array.from({ length: 6 }, () => a.allocate());
    a.free(ids[4]!);
    a.free(ids[1]!);
    const w = new BinaryWriter();
    a.write(w);
    const b = new EntityAllocator(16);
    b.read(new BinaryReader(w.finish()));
    expect(b.aliveCount).toBe(a.aliveCount);
    expect(b.allocate()).toBe(a.allocate());
    expect(b.allocate()).toBe(a.allocate());
    expect(b.allocate()).toBe(a.allocate());
    expect(() => new EntityAllocator(8).read(new BinaryReader(w.finish()))).toThrow();
  });
});
