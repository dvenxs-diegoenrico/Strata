import { idIndex } from '@strata/sim';
import type { EntityId } from '@strata/sim';
import { describe, expect, it } from 'vitest';
import { lineageSim } from './helpers';
import type { LineageSim } from './helpers';

/** Structural invariants of a lineage world at any tick (spec 6). */
export function checkInvariants(s: LineageSim): void {
  const t = s.def.tokens;
  const w = s.world;
  const persons = w.store(t.person);
  const vita = w.store(t.vita);
  const kin = w.store(t.kin);
  const lin = w.store(t.lineage);
  const hhs = w.store(t.household);
  const linOwners = new Map<number, number>();
  const members = new Map<number, number>();
  persons.forEach((id) => {
    expect(vita.has(id)).toBe(true);
    const l = vita.get(id, 'lineage');
    expect(lin.has(l)).toBe(true);
    expect(linOwners.has(l)).toBe(false);
    linOwners.set(l, id);
    expect(lin.get(l as EntityId, 'deathTick')).toBe(0);
    const hh = persons.get(id, 'household');
    members.set(hh, (members.get(hh) ?? 0) + 1);
    const sp = kin.get(id, 'spouse');
    if (sp !== 0) {
      expect(persons.has(sp)).toBe(true);
      expect(kin.get(sp as EntityId, 'spouse')).toBe(id);
    }
    if (kin.get(id, 'pregnantUntil') > 0) expect(lin.get(l as EntityId, 'sex')).toBe(0);
  });
  hhs.forEach((id, i) => expect(hhs.columns.members[i]).toBe(members.get(id) ?? 0));
  for (const hh of members.keys()) expect(hhs.has(hh)).toBe(true);
  lin.forEach((id) => {
    const born = lin.get(id, 'birthTick');
    for (const p of [lin.get(id, 'mother'), lin.get(id, 'father')])
      if (p !== 0) expect(lin.get(p as EntityId, 'birthTick')).toBeLessThan(born);
    const died = lin.get(id, 'deathTick');
    if (lin.get(id, 'cause') !== 0) expect(died).toBeGreaterThanOrEqual(born);
    for (const g of ['intelligence', 'athleticism', 'constitution'] as const) {
      const v = lin.get(id, g);
      expect(Number.isInteger(v) && v >= 0 && v <= 255).toBe(true);
    }
    expect(idIndex(id)).toBeGreaterThan(0);
  });
  w.assertConsistent();
}

describe('lineage invariants', () => {
  for (const seed of [1, 2, 3])
    it(`hold every 10 years for 60 years (seed ${seed})`, () => {
      const s = lineageSim(seed);
      for (let y = 0; y < 6; y++) {
        s.advanceYears(10);
        checkInvariants(s);
      }
    }, 300_000);
});
