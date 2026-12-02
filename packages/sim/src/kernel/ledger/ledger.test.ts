import fc from 'fast-check';
import { describe, expect, it } from 'vitest';
import type { EntityId } from '../entity/entityId';
import { World } from '../world/world';
import { LEDGER_EVENT_TYPES, ledgerOfWorld, ledgerSchemaPart, walletStore } from './ledger';
import type { WorldSchema } from '../world/world';

const schema: WorldSchema = {
  commands: [],
  ...ledgerSchemaPart,
  eventTypes: [...LEDGER_EVENT_TYPES],
};
const setup = (n = 3) => {
  const w = new World({ seed: 1, maxEntities: 64 }, schema);
  const L = ledgerOfWorld(w);
  const ids: EntityId[] = [];
  for (let i = 0; i < n; i++) {
    const id = w.spawn();
    L.open(id);
    ids.push(id);
  }
  return { w, L, ids };
};

describe('Ledger', () => {
  it('mint creates money, post moves it exactly, burn destroys it', () => {
    const { w, L, ids } = setup();
    L.mint(ids[0]!, 1000);
    L.post(ids[0]!, ids[1]!, 250);
    L.burn(ids[1]!, 50);
    expect([L.balance(ids[0]!), L.balance(ids[1]!), L.balance(ids[2]!)]).toEqual([750, 200, 0]);
    expect(L.total()).toBe(950);
    expect([L.created, L.destroyed]).toEqual([1000, 50]);
    expect(() => w.assertConsistent()).not.toThrow();
  });
  it('rejects overdrafts atomically and bad amounts', () => {
    const { L, ids } = setup();
    L.mint(ids[0]!, 10);
    expect(() => L.post(ids[0]!, ids[1]!, 11)).toThrow(/insufficient/i);
    expect(L.balance(ids[0]!)).toBe(10);
    expect(L.tryPost(ids[0]!, ids[1]!, 11)).toBe(false);
    expect(L.tryPost(ids[0]!, ids[1]!, 10)).toBe(true);
    for (const bad of [0, -5, 1.5, NaN, Infinity, 2 ** 53]) {
      expect(() => L.post(ids[1]!, ids[2]!, bad)).toThrow();
      expect(() => L.mint(ids[1]!, bad)).toThrow();
    }
    expect(() => L.post(ids[1]!, ids[1]!, 1)).toThrow(/itself/i);
  });
  it('rejects accounts that were never opened or are dead', () => {
    const { w, L, ids } = setup();
    const stranger = w.spawn();
    L.mint(ids[0]!, 5);
    expect(() => L.post(ids[0]!, stranger, 1)).toThrow();
    expect(() => L.open(ids[0]!)).toThrow();
  });
  it('sweep moves a whole balance (estate transfer)', () => {
    const { L, ids } = setup();
    L.mint(ids[0]!, 77);
    expect(L.sweep(ids[0]!, ids[2]!)).toBe(77);
    expect(L.sweep(ids[0]!, ids[2]!)).toBe(0);
    expect(L.balance(ids[2]!)).toBe(77);
  });
  it('invariant detects tampering and money lost by despawning a funded account', () => {
    const { w, L, ids } = setup();
    L.mint(ids[0]!, 100);
    w.store(walletStore).columns.balance[0]! += 1;
    expect(() => w.assertConsistent()).toThrow(/conserv/i);
    w.store(walletStore).columns.balance[0]! -= 1;
    w.assertConsistent();
    w.despawn(ids[0]!); // funded account removed without sweeping
    expect(() => w.assertConsistent()).toThrow(/conserv/i);
  });
  it('emits events for mint/burn with causes', () => {
    const { w, L, ids } = setup();
    const a = L.mint(ids[0]!, 10, undefined, 'initial endowment');
    const b = L.burn(ids[0]!, 3, a);
    expect(w.events.get(a)).toMatchObject({ type: 'ledger.minted', label: 'initial endowment' });
    expect(w.events.get(b)?.causes).toEqual([a]);
  });
  it('PROPERTY: random mint/post/burn/sweep sequences always conserve money', () => {
    const op = fc.oneof(
      fc.record({
        k: fc.constant('mint' as const),
        a: fc.nat(4),
        n: fc.integer({ min: 1, max: 1e6 }),
      }),
      fc.record({
        k: fc.constant('burn' as const),
        a: fc.nat(4),
        n: fc.integer({ min: 1, max: 1e6 }),
      }),
      fc.record({
        k: fc.constant('post' as const),
        a: fc.nat(4),
        b: fc.nat(4),
        n: fc.integer({ min: 1, max: 1e6 }),
      }),
      fc.record({ k: fc.constant('sweep' as const), a: fc.nat(4), b: fc.nat(4) }),
    );
    fc.assert(
      fc.property(fc.array(op, { maxLength: 150 }), (ops) => {
        const { w, L, ids } = setup(5);
        for (const o of ops) {
          const a = ids[o.a]!;
          if (o.k === 'mint') L.mint(a, o.n);
          else if (o.k === 'burn') L.tryBurn(a, o.n);
          else if (o.k === 'post') {
            if (o.a !== o.b) L.tryPost(a, ids[o.b]!, o.n);
          } else if (o.a !== o.b) L.sweep(a, ids[o.b]!);
          expect(L.total()).toBe(L.created - L.destroyed);
          for (const id of ids) expect(L.balance(id)).toBeGreaterThanOrEqual(0);
        }
        w.assertConsistent();
      }),
      { numRuns: 200 },
    );
  });
});
