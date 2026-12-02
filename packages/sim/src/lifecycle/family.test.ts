import { describe, expect, it } from 'vitest';
import type { EntityId } from '../kernel/entity/entityId';
import { ledgerOfWorld } from '../kernel/ledger/ledger';
import { settleCouple } from './family';
import { courtshipSystem } from './systems/courtship';
import { runInSystem, runOnce, testTokens } from './testWorld';

const t = testTokens();

interface Cast {
  [name: string]: EntityId;
}

/** Builds households and people with `build`, then settles the couple (woman, man) inside courtship's access. */
function wed(build: (b: Parameters<Parameters<typeof runOnce>[1]>[0], c: Cast) => void) {
  const c: Cast = {};
  let home = 0 as EntityId;
  const sim = runOnce(
    t,
    (b) => {
      c.town = b.town;
      build(b, c);
    },
    () => undefined,
  );
  // Run with exactly the access courtship declares, in verify mode: undeclared reads or writes throw.
  runInSystem(sim.world, courtshipSystem(t), sim.tick, (ctx) => {
    home = settleCouple(ctx, t, c.wife!, c.husband!, c.town!);
  });
  const P = sim.world.store(t.person);
  const HH = sim.world.store(t.household);
  const hhOf = (p: EntityId) => P.get(p, 'household') as EntityId;
  let money = 0;
  HH.forEach((id) => (money += ledgerOfWorld(sim.world).balance(id)));
  return { sim, c, home, hhOf, HH, money };
}

describe('settleCouple (marriage household move)', () => {
  it('a widow with two children marries a bachelor: the children come along, none is left without an adult', () => {
    const { c, home, hhOf, HH, money, sim } = wed((b, c) => {
      c.old = b.household(900);
      c.wife = b.person(c.old, 30, { sex: 0 });
      c.k1 = b.person(c.old, 6, { mother: c.wife });
      c.k2 = b.person(c.old, 3, { mother: c.wife });
      c.bach = b.household(100);
      c.husband = b.person(c.bach, 28, { sex: 1 });
    });
    expect(home).toBe(c.bach);
    for (const p of [c.wife!, c.k1!, c.k2!, c.husband!]) expect(hhOf(p)).toBe(c.bach);
    expect(HH.get(c.bach!, 'members')).toBe(4);
    expect(HH.has(c.old!)).toBe(false); // emptied, swept into the new home, despawned
    expect(money).toBe(1000);
    sim.world.assertConsistent();
  });

  it('her own minor children follow her; her mother stays in the old household with her share', () => {
    const { c, hhOf, HH, sim } = wed((b, c) => {
      c.old = b.household(1000);
      c.gran = b.person(c.old, 55, { sex: 0 });
      c.wife = b.person(c.old, 30, { sex: 0, mother: c.gran });
      c.k1 = b.person(c.old, 6, { mother: c.wife });
      c.k2 = b.person(c.old, 3, { mother: c.wife });
      c.bach = b.household(0);
      c.husband = b.person(c.bach, 28, { sex: 1 });
    });
    for (const p of [c.wife!, c.k1!, c.k2!]) expect(hhOf(p)).toBe(c.bach);
    expect(hhOf(c.gran!)).toBe(c.old);
    expect(HH.get(c.old!, 'members')).toBe(1);
    // the old purse is shared per head as each leaves: 1000 / 4 = 250, then 750 / 3, then 500 / 2
    expect(ledgerOfWorld(sim.world).balance(c.old!)).toBe(250);
    sim.world.assertConsistent();
  });

  it('her youth (a working stage) stays and keeps the foster child; her small child follows her', () => {
    const { c, hhOf } = wed((b, c) => {
      c.old = b.household(0);
      c.wife = b.person(c.old, 33, { sex: 0 });
      c.youth = b.person(c.old, 15, { mother: c.wife });
      c.small = b.person(c.old, 7, { mother: c.wife });
      c.foster = b.person(c.old, 4);
      c.bach = b.household(0);
      c.husband = b.person(c.bach, 30, { sex: 1 });
    });
    expect(hhOf(c.small!)).toBe(c.bach);
    expect(hhOf(c.youth!)).toBe(c.old);
    expect(hhOf(c.foster!)).toBe(c.old);
  });

  it('a foster child who would be left with no one of working age comes along too', () => {
    const { c, hhOf, HH } = wed((b, c) => {
      c.old = b.household(0);
      c.wife = b.person(c.old, 33, { sex: 0 });
      c.foster = b.person(c.old, 4);
      c.bach = b.household(0);
      c.husband = b.person(c.bach, 30, { sex: 1 });
    });
    expect(hhOf(c.foster!)).toBe(c.bach);
    expect(HH.has(c.old!)).toBe(false);
  });

  it('a widower with a child marries a woman living alone: they move into her household, child included', () => {
    const { c, home, hhOf } = wed((b, c) => {
      c.hers = b.household(0);
      c.wife = b.person(c.hers, 29, { sex: 0 });
      c.his = b.household(0);
      c.husband = b.person(c.his, 35, { sex: 1 });
      c.kid = b.person(c.his, 5, { father: c.husband });
    });
    expect(home).toBe(c.hers);
    expect(hhOf(c.kid!)).toBe(c.hers);
    expect(hhOf(c.husband!)).toBe(c.hers);
  });
});
