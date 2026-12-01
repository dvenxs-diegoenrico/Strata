import { describe, expect, it } from 'vitest';
import { idIndex } from '../kernel/entity/entityId';
import { GENE_IDS } from './dataSchemas';
import { NO_BIRTH_TICK } from './genesis';
import { EPOCH_TICKS, ageYears } from './lineage';
import { col, genesisTestWorld } from './testWorld';

const world0 = genesisTestWorld(42);

function summary(w: ReturnType<typeof genesisTestWorld>) {
  const { world, wt, lt } = w;
  const lin = world.store(lt.lineage);
  const vita = world.store(lt.vita);
  const kin = world.store(lt.kin);
  const person = world.store(wt.person);
  return { lin, vita, kin, person, house: world.store(lt.house) };
}

describe('seedLineage: founder genesis', () => {
  it('every person has exactly one lineage record and the link round-trips', () => {
    const { lin, vita, person } = summary(world0);
    expect(vita.count).toBe(person.count);
    const seen = new Set<number>();
    person.forEach((pid) => {
      expect(vita.has(pid)).toBe(true);
      const lid = col(vita, 'lineage')[idIndex(pid)]!;
      expect(lin.has(lid)).toBe(true);
      expect(lid).not.toBe(0);
      expect(seen.has(lid)).toBe(false);
      seen.add(lid);
    });
    expect(lin.count).toBe(person.count);
  });

  it('spouse is symmetric and the pair are adults of opposite sex', () => {
    const { lin, vita, kin, person } = summary(world0);
    let pairs = 0;
    person.forEach((pid) => {
      const sp = col(kin, 'spouse')[idIndex(pid)]!;
      if (sp === 0) return;
      pairs++;
      expect(col(kin, 'spouse')[idIndex(sp)]).toBe(pid);
      const a = { sex: col(lin, 'sex'), birthTick: col(lin, 'birthTick') };
      const la = col(vita, 'lineage')[idIndex(pid)]!;
      const lb = col(vita, 'lineage')[idIndex(sp)]!;
      expect(a.sex[idIndex(la)]).not.toBe(a.sex[idIndex(lb)]);
      for (const l of [la, lb])
        expect(ageYears(a.birthTick[idIndex(l)]!, 0)).toBeGreaterThanOrEqual(18);
    });
    expect(pairs).toBe(person.count / 2);
  });

  it('founder ages cover several stages (pyramid, not a cohort)', () => {
    const { lin } = summary(world0);
    const ages: number[] = [];
    lin.forEach((_id, i) => {
      const a = ageYears(col(lin, 'birthTick')[i]!, 0);
      ages.push(a);
    });
    expect(Math.min(...ages)).toBeLessThan(5);
    expect(Math.max(...ages)).toBeGreaterThanOrEqual(30);
    const children = ages.filter((a) => a < 18).length;
    expect(children / ages.length).toBeGreaterThan(0.25);
    const old = ages.filter((a) => a >= 50).length;
    expect(old).toBeLessThan(children);
    // Every record stores real birth <= 0 plus the epoch.
    lin.forEach((_id, i) => {
      expect(col(lin, 'birthTick')[i]!).toBeGreaterThan(0);
      expect(col(lin, 'birthTick')[i]!).toBeLessThanOrEqual(EPOCH_TICKS);
    });
  });

  it('children of a founding couple carry the couple as parents, all others are founders', () => {
    const { lin, vita, kin, person } = summary(world0);
    let withParents = 0;
    person.forEach((pid) => {
      const li = idIndex(col(vita, 'lineage')[idIndex(pid)]!);
      const m = col(lin, 'mother')[li]!;
      const f = col(lin, 'father')[li]!;
      if (m === 0 && f === 0) return;
      withParents++;
      expect(lin.has(m) && lin.has(f)).toBe(true);
      expect(col(lin, 'sex')[idIndex(m)]).toBe(0);
      expect(col(lin, 'sex')[idIndex(f)]).toBe(1);
      expect(ageYears(col(lin, 'birthTick')[li]!, 0)).toBeLessThan(18);
      expect(ageYears(col(lin, 'birthTick')[idIndex(m)]!, 0)).toBeGreaterThanOrEqual(
        ageYears(col(lin, 'birthTick')[li]!, 0) + 16,
      );
      const fa = ageYears(col(lin, 'birthTick')[idIndex(f)]!, 0);
      expect(fa).toBeGreaterThanOrEqual(ageYears(col(lin, 'birthTick')[li]!, 0) + 16);
      expect(col(kin, 'spouse')[idIndex(pid)]).toBe(0);
    });
    expect(withParents).toBeGreaterThan(0);
  });

  it('houses: members and peakMembers equal the live member count, founder is the husband line', () => {
    const { lin, house, person, vita } = summary(world0);
    const count = new Map<number, number>();
    person.forEach((pid) => {
      const h = col(lin, 'house')[idIndex(col(vita, 'lineage')[idIndex(pid)]!)]!;
      expect(house.has(h)).toBe(true);
      count.set(h, (count.get(h) ?? 0) + 1);
    });
    expect(house.count).toBeGreaterThan(0);
    house.forEach((hid, i) => {
      expect(col(house, 'members')[i]).toBe(count.get(hid));
      expect(col(house, 'peakMembers')[i]).toBe(count.get(hid));
      expect(col(house, 'status')[i]).toBe(0);
      const fl = col(house, 'founder')[i]!;
      expect(col(lin, 'sex')[idIndex(fl)]).toBe(1);
      expect(col(lin, 'house')[idIndex(fl)]).toBe(hid);
    });
    const names = new Set<number>();
    house.forEach((_h, i) => names.add(col(house, 'name')[i]!));
    expect(names.size).toBe(Math.min(house.count, world0.life.surnames.length)); // surnames are distinct while there are enough
  });

  it('matrilineal rule makes the wife the house founder', () => {
    const w = genesisTestWorld(42, (d) => ({
      ...d,
      lifecycle: { ...d.lifecycle, houseLine: 'matrilineal' },
    }));
    const { lin, house } = summary(w);
    house.forEach((_h, i) => expect(col(lin, 'sex')[idIndex(col(house, 'founder')[i]!)]).toBe(0));
  });

  it('genes are 0..255 and vary; same seed same genesis, other seed differs', () => {
    const snap = (w: ReturnType<typeof genesisTestWorld>) => {
      const { lin } = summary(w);
      const out: number[] = [];
      lin.forEach((_id, i) => {
        out.push(col(lin, 'birthTick')[i]!, col(lin, 'sex')[i]!, col(lin, 'mother')[i]!);
        for (const g of GENE_IDS) out.push(col(lin, g)[i]!);
      });
      return out;
    };
    const a = snap(world0);
    expect(snap(genesisTestWorld(42))).toEqual(a);
    expect(snap(genesisTestWorld(43))).not.toEqual(a);
    expect(new Set(a).size).toBeGreaterThan(20);
  });

  it('world stays consistent', () => {
    expect(() => world0.world.assertConsistent()).not.toThrow();
  });

  it('couple age gap stays within the data-derived bound (wife -2..2*gap+2 years younger/older)', () => {
    const { lin, vita, kin, person } = summary(world0);
    const m = world0.life.lifecycle.marriage;
    const gap = m.meanFirstMarriageMen - m.meanFirstMarriageWomen;
    let pairs = 0;
    person.forEach((pid) => {
      const sp = col(kin, 'spouse')[idIndex(pid)]!;
      if (sp === 0) return;
      const age = (p: number) =>
        ageYears(col(lin, 'birthTick')[idIndex(col(vita, 'lineage')[idIndex(p)]!)]!, 0);
      const sex = col(lin, 'sex')[idIndex(col(vita, 'lineage')[idIndex(pid)]!)]!;
      if (sex !== 1) return;
      pairs++;
      const d = age(pid) - age(sp); // husband minus wife
      expect(d).toBeGreaterThanOrEqual(-2);
      expect(d).toBeLessThanOrEqual(2 * gap + 2);
      expect(age(sp)).toBeLessThanOrEqual(40);
    });
    expect(pairs).toBeGreaterThan(0);
  });

  it('lastBirthTick: real tick of the youngest child for mothers, NO_BIRTH_TICK for everyone else', () => {
    const { lin, vita, person } = summary(world0);
    const youngest = new Map<number, number>(); // mother lineage id -> real tick of latest child
    lin.forEach((_id, i) => {
      const m = col(lin, 'mother')[i]!;
      if (m === 0) return;
      const real = col(lin, 'birthTick')[i]! - EPOCH_TICKS;
      expect(real).toBeLessThanOrEqual(0);
      youngest.set(m, Math.max(youngest.get(m) ?? -Infinity, real));
    });
    let mothers = 0;
    let fathers = 0;
    const fatherIds = new Set<number>();
    lin.forEach((_id, i) => fatherIds.add(col(lin, 'father')[i]!));
    person.forEach((pid) => {
      const lid = col(vita, 'lineage')[idIndex(pid)]!;
      const last = col(vita, 'lastBirthTick')[idIndex(pid)]!;
      if (youngest.has(lid)) {
        mothers++;
        expect(last).toBe(youngest.get(lid));
        expect(last).toBeLessThanOrEqual(0);
      } else expect(last).toBe(NO_BIRTH_TICK);
      if (fatherIds.has(lid)) {
        fathers++;
        expect(last).toBe(NO_BIRTH_TICK);
      }
    });
    expect(mothers).toBeGreaterThan(0);
    expect(fathers).toBeGreaterThan(0);
  });
});
