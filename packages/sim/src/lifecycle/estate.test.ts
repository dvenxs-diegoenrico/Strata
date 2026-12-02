import { describe, expect, it } from 'vitest';
import type { EntityId } from '../kernel/entity/entityId';
import { deathScenario } from './scenario.testkit';

const GRAIN = 'grain';

describe('settleEstate (via killPerson)', () => {
  it('conserves money when a head with heirs dies', () => {
    const s = deathScenario();
    const A = s.household();
    const d = s.person(A, 60, 1);
    const B = s.household();
    const c = s.person(B, 35, 0);
    s.setParents(c, 0, d);
    s.fund(A, 12_345);
    const total = s.ledger.total();
    s.kill(d);
    expect(s.ledger.total()).toBe(total);
    s.world.assertConsistent();
  });

  it('splits equally between two heir households with the remainder to the eldest', () => {
    const s = deathScenario();
    const A = s.household();
    const d = s.person(A, 65, 1);
    const B1 = s.household();
    const B2 = s.household();
    const younger = s.person(B2, 30, 1);
    const elder = s.person(B1, 40, 0);
    s.setParents(elder, 0, d);
    s.setParents(younger, 0, d);
    s.fund(A, 101);
    const inv = s.world.store(s.wt.inventory);
    inv.add(A, { [GRAIN]: 7 });
    const b1 = s.ledger.balance(B1);
    const b2 = s.ledger.balance(B2);
    s.kill(d);
    expect(s.ledger.balance(B1) - b1).toBe(51);
    expect(s.ledger.balance(B2) - b2).toBe(50);
    expect(inv.get(B1, GRAIN)).toBe(4);
    expect(inv.get(B2, GRAIN)).toBe(3);
    expect(s.HH.has(A)).toBe(false);
    expect(s.ledger.has(A)).toBe(false);
    const dissolved = s.eventsOf('household.dissolved');
    expect(dissolved).toHaveLength(1);
    expect(dissolved[0]!.actors).toEqual([A]);
  });

  it('the surviving spouse keeps the data share first, children divide the rest', () => {
    const s = deathScenario();
    const A = s.household();
    const d = s.person(A, 60, 1);
    const B = s.household();
    const w = s.person(B, 55, 0);
    s.marry(d, w);
    const C = s.household();
    const c = s.person(C, 30, 0);
    s.setParents(c, w, d);
    s.fund(A, 1000);
    const b = s.ledger.balance(B);
    const cc = s.ledger.balance(C);
    s.kill(d);
    const cut = s.lifeData.lifecycle.estate.spouseSharePermille;
    expect(s.ledger.balance(B) - b).toBe(cut);
    expect(s.ledger.balance(C) - cc).toBe(1000 - cut);
  });

  it('primogeniture gives all to the eldest (sons first under a patrilineal house line)', () => {
    const s = deathScenario((l) => ({
      ...l,
      lifecycle: { ...l.lifecycle, estate: { ...l.lifecycle.estate, rule: 'primogeniture' } },
    }));
    const A = s.household();
    const d = s.person(A, 70, 1);
    const hs = [s.household(), s.household(), s.household()];
    const daughter = s.person(hs[0]!, 45, 0);
    const elderSon = s.person(hs[1]!, 40, 1);
    const youngerSon = s.person(hs[2]!, 35, 1);
    for (const c of [daughter, elderSon, youngerSon]) s.setParents(c, 0, d);
    s.fund(A, 500);
    const before = hs.map((h) => s.ledger.balance(h));
    s.kill(d);
    expect(hs.map((h, i) => s.ledger.balance(h) - before[i]!)).toEqual([0, 500, 0]);
  });

  it('primogeniture with daughters only gives all to the eldest daughter', () => {
    const s = deathScenario((l) => ({
      ...l,
      lifecycle: { ...l.lifecycle, estate: { ...l.lifecycle.estate, rule: 'primogeniture' } },
    }));
    const A = s.household();
    const d = s.person(A, 70, 0);
    const hs = [s.household(), s.household()];
    const younger = s.person(hs[0]!, 35, 0);
    const elder = s.person(hs[1]!, 45, 0);
    for (const c of [younger, elder]) s.setParents(c, d, 0);
    s.fund(A, 77);
    const before = hs.map((h) => s.ledger.balance(h));
    s.kill(d);
    expect(hs.map((h, i) => s.ledger.balance(h) - before[i]!)).toEqual([0, 77]);
  });

  it('with no children or spouse, siblings inherit', () => {
    const s = deathScenario();
    const A = s.household();
    const d = s.person(A, 40, 1);
    const B = s.household();
    const sib = s.person(B, 38, 0);
    const mother = s.person(s.dump, 80, 0);
    const parentRecord = s.lid(mother);
    s.kill(mother);
    s.L.set(s.lid(d), 'mother', parentRecord);
    s.L.set(s.lid(sib), 'mother', parentRecord);
    s.fund(A, 300);
    const b = s.ledger.balance(B);
    s.kill(d);
    expect(s.ledger.balance(B) - b).toBe(300);
  });

  it('with no children or spouse, living parents inherit equally, remainder to the eldest', () => {
    const s = deathScenario();
    const A = s.household();
    const d = s.person(A, 30, 1);
    const M = s.household();
    const F = s.household();
    const mother = s.person(M, 50, 0);
    const father = s.person(F, 55, 1);
    s.setParents(d, mother, father);
    s.fund(A, 101);
    s.world.store(s.wt.inventory).add(A, { [GRAIN]: 5 });
    const m0 = s.ledger.balance(M);
    const f0 = s.ledger.balance(F);
    s.kill(d);
    expect(s.ledger.balance(F) - f0).toBe(51);
    expect(s.ledger.balance(M) - m0).toBe(50);
    expect(s.world.store(s.wt.inventory).get(F, GRAIN)).toBe(3);
    expect(s.world.store(s.wt.inventory).get(M, GRAIN)).toBe(2);
    expect(s.eventsOf('household.dissolved')[0]!.payload.heirClass).toBe('parents');
  });

  it('a living parent inherits before a sibling', () => {
    const s = deathScenario();
    const A = s.household();
    const d = s.person(A, 30, 1);
    const M = s.household();
    const mother = s.person(M, 55, 0);
    const B = s.household();
    const sib = s.person(B, 28, 0);
    s.setParents(d, mother, 0);
    s.setParents(sib, mother, 0);
    s.fund(A, 400);
    const m0 = s.ledger.balance(M);
    const b0 = s.ledger.balance(B);
    s.kill(d);
    expect(s.ledger.balance(M) - m0).toBe(400);
    expect(s.ledger.balance(B) - b0).toBe(0);
  });

  it('primogeniture among parents prefers the father under a patrilineal line', () => {
    const s = deathScenario((l) => ({
      ...l,
      lifecycle: { ...l.lifecycle, estate: { ...l.lifecycle.estate, rule: 'primogeniture' } },
    }));
    const A = s.household();
    const d = s.person(A, 30, 0);
    const M = s.household();
    const F = s.household();
    const mother = s.person(M, 60, 0);
    const father = s.person(F, 55, 1);
    s.setParents(d, mother, father);
    s.fund(A, 90);
    const f0 = s.ledger.balance(F);
    s.kill(d);
    expect(s.ledger.balance(F) - f0).toBe(90);
  });

  it('goods with no heir and nowhere to escheat throw instead of vanishing', () => {
    const s = deathScenario();
    const A = s.household();
    const d = s.person(A, 50, 1);
    s.world.store(s.wt.inventory).add(A, { [GRAIN]: 5 });
    s.world.store(s.wt.residence).remove(A);
    expect(() => s.kill(d)).toThrow(RangeError);
  });

  it('goods with no heir escheat to the town inventory', () => {
    const s = deathScenario();
    const A = s.household();
    const d = s.person(A, 50, 1);
    const inv = s.world.store(s.wt.inventory);
    inv.add(A, { [GRAIN]: 5 });
    const town = s.world.store(s.wt.residence).get(A, 'town') as EntityId;
    const t0 = inv.get(town, GRAIN);
    s.kill(d);
    expect(inv.get(town, GRAIN) - t0).toBe(5);
  });

  it('a lone person dying sweeps the household into the treasury and despawns it', () => {
    const s = deathScenario();
    const A = s.household();
    const d = s.person(A, 50, 1);
    s.fund(A, 999);
    const treasury = s.world.resource(s.wt.economy).get('treasury') as EntityId;
    const t0 = s.ledger.balance(treasury);
    const died = s.kill(d);
    expect(s.ledger.balance(treasury) - t0).toBe(999);
    expect(s.HH.has(A)).toBe(false);
    expect(s.world.entities.isAlive(A)).toBe(false);
    expect(s.world.store(s.wt.residence).has(A)).toBe(false);
    const ev = s.eventsOf('household.dissolved');
    expect(ev).toHaveLength(1);
    expect(ev[0]!.causes).toEqual([died]);
    s.world.assertConsistent();
  });

  it('orphans move to a grandparent household, and take their estate share there', () => {
    const s = deathScenario();
    const A = s.household();
    const d = s.person(A, 30, 1);
    const m = s.person(A, 6, 0);
    s.setParents(m, 0, d);
    const G = s.household();
    const gran = s.person(G, 60, 0);
    s.setParents(d, gran, 0);
    s.fund(A, 250);
    const g0 = s.ledger.balance(G);
    const gm = s.HH.get(G, 'members');
    const died = s.kill(d);
    expect(s.hhOf(m)).toBe(G);
    expect(s.HH.get(G, 'members')).toBe(gm + 1);
    expect(s.ledger.balance(G) - g0).toBe(250);
    expect(s.HH.has(A)).toBe(false);
    const fostered = s.eventsOf('life.fostered');
    expect(fostered).toHaveLength(1);
    expect(fostered[0]!.causes).toEqual([died]);
    expect(s.world.resource(s.lt.lifeTally).get('orphaned')).toBe(1);
  });

  it('kin order: grandparent, then adult sibling, then aunt or uncle', () => {
    const build = (withGran: boolean, withSib: boolean) => {
      const s = deathScenario();
      const A = s.household();
      const d = s.person(A, 35, 1);
      const m = s.person(A, 8, 0);
      s.setParents(m, 0, d);
      // a dead grandmother links the father to his sister (the aunt)
      const grandmother = s.person(s.dump, 70, 0);
      const gmRecord = s.lid(grandmother);
      s.kill(grandmother);
      s.L.set(s.lid(d), 'mother', gmRecord);
      const E = s.household();
      const aunt = s.person(E, 33, 0);
      s.L.set(s.lid(aunt), 'mother', gmRecord);
      const C = s.household();
      if (withSib) s.setParents(s.person(C, 19, 1), 0, d);
      const G = s.household();
      if (withGran) s.L.set(s.lid(d), 'father', s.lid(s.person(G, 62, 1)));
      s.kill(d);
      return { at: s.hhOf(m), C, E, G };
    };
    const r1 = build(true, true);
    expect(r1.at).toBe(r1.G);
    const r2 = build(false, true);
    expect(r2.at).toBe(r2.C);
    const r3 = build(false, false);
    expect(r3.at).toBe(r3.E);
  });

  it('orphans without kin go to the household of the same town with the fewest members', () => {
    const s = deathScenario();
    const A = s.household();
    const d = s.person(A, 30, 1);
    const m1 = s.person(A, 4, 0);
    const m2 = s.person(A, 7, 1);
    s.setParents(m1, 0, d);
    s.setParents(m2, 0, d);
    const R = s.world.store(s.wt.residence);
    const town = R.get(A, 'town');
    let best: EntityId | 0 = 0;
    s.HH.forEach((id, i) => {
      if (id === A || R.get(id, 'town') !== town) return;
      if (best === 0 || s.HH.columns.members[i]! < s.HH.get(best, 'members')) best = id;
    });
    expect(best).not.toBe(0);
    s.kill(d);
    expect(s.hhOf(m1)).toBe(best);
    expect(s.hhOf(m2)).toBe(best);
    expect(s.HH.has(A)).toBe(false);
    s.world.assertConsistent();
  });
});
