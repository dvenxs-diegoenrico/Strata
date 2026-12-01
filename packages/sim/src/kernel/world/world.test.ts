import { describe, expect, it } from 'vitest';
import { defineResource, defineStore } from './tokens';
import { World } from './world';
import type { WorldSchema } from './world';

const A = defineStore('a', { v: 'i32' } as const);
const B = defineStore('b', { w: 'u8' } as const);
const R = defineResource('r', { n: 'u32' } as const);
const schema: WorldSchema = { stores: [A, B], resources: [R], eventTypes: ['e'], commands: [] };
const mk = (cfg = {}) => new World({ seed: 5, maxEntities: 8, keepEventLog: true, ...cfg }, schema);

describe('World', () => {
  it('despawn cascades to every store and frees the id', () => {
    const w = mk();
    const e = w.spawn();
    w.store(A).add(e);
    w.store(B).add(e);
    expect(w.despawn(e)).toBe(true);
    expect(w.store(A).count + w.store(B).count).toBe(0);
    expect(w.entities.isAlive(e)).toBe(false);
    expect(w.despawn(e)).toBe(false);
    w.assertConsistent();
  });
  it('assertConsistent detects a store entry for a dead entity', () => {
    const w = mk();
    const e = w.spawn();
    w.store(A).add(e);
    w.entities.free(e); // bypass cascade on purpose
    expect(() => w.assertConsistent()).toThrow();
  });
  it('rejects tokens that are not part of the schema', () => {
    const w = mk();
    expect(() => w.store(defineStore('zzz', { q: 'u8' } as const))).toThrow(/unknown/i);
  });
  it('schema signature changes with names, dtypes and order', () => {
    const sig = (s: WorldSchema) =>
      new World({ seed: 1, maxEntities: 4, keepEventLog: true }, s).schemaSignature;
    expect(sig(schema)).toBe(sig({ ...schema }));
    expect(sig(schema)).not.toBe(sig({ ...schema, stores: [B, A] }));
    expect(sig(schema)).not.toBe(
      sig({ ...schema, stores: [defineStore('a', { v: 'u32' } as const), B] }),
    );
    expect(sig(schema)).not.toBe(sig({ ...schema, eventTypes: ['e', 'f'] }));
  });
  it('validates config', () => {
    expect(() => mk({ seed: -1 })).toThrow();
    expect(() => mk({ maxEntities: 0 })).toThrow();
    expect(() => mk({ maxEntities: 2 ** 24 + 1 })).toThrow();
  });
});
