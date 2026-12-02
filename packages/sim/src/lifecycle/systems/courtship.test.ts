import { describe, expect, it } from 'vitest';
import type { EntityId } from '../../kernel/entity/entityId';
import { ledgerOfWorld } from '../../kernel/ledger/ledger';
import { EPOCH_TICKS, ageYears } from '../lineage';
import type { LifeData } from '../lifeData';
import type { Builder } from '../testWorld';
import { runDays, testLifeData, testTokens } from '../testWorld';
import { attraction, courtshipSystem } from './courtship';

type Courtship = LifeData['lifecycle']['courtship'];

/** Tokens where every eligible single woman seeks each week (mean first marriage = min age + 1). */
function eagerTokens(court: Partial<Courtship> = {}) {
  const lc = testLifeData().lifecycle;
  return testTokens(
    testLifeData({
      lifecycle: {
        ...lc,
        marriage: { ...lc.marriage, meanFirstMarriageWomen: lc.marriage.minMarryAge + 1 },
        courtship: { ...lc.courtship, ...court },
      },
    }),
  );
}

/** A second town like the builder's (opened wallet, residence target). */
function secondTown(b: Builder): EntityId {
  const town = b.world.spawn();
  ledgerOfWorld(b.world).open(town);
  b.world.store(b.t.town).add(town, { capacity: 100, yield: 1000, lever: 1000, price: 10 });
  b.world.store(b.t.inventory).add(town);
  return town;
}

describe('courtshipSystem', () => {
  it('marriages are symmetric, same-town, within the age gap and recorded (verify mode)', () => {
    const tk = eagerTokens({ acceptBasePermille: 1000 });
    const homeTown = new Map<EntityId, number>();
    const sim = runDays(
      tk,
      (b) => {
        const other = secondTown(b);
        for (let k = 0; k < 120; k++) {
          const hh = b.household(60);
          if (k % 2 === 1) b.world.store(tk.residence).set(hh, 'town', other);
          // ages 16..60 in a fixed scramble, both sexes in both towns
          const p = b.person(hh, 16 + ((k * 7) % 45), { sex: (k >> 1) % 2 });
          homeTown.set(p, k % 2 === 1 ? other : b.town);
        }
      },
      [courtshipSystem(tk)],
      29,
      { verify: true },
    );
    const w = sim.world;
    const kin = w.store(tk.kin);
    const persons = w.store(tk.person);
    const res = w.store(tk.residence);
    const vita = w.store(tk.vita);
    const lin = w.store(tk.lineage);
    const marriages = w.events.since(0).filter((e) => e.type === 'life.marriage');
    expect(marriages.length).toBeGreaterThan(10);
    expect(w.resource(tk.lifeTally).get('marriages')).toBe(marriages.length);
    for (const e of marriages) {
      const [wife, man] = e.actors as [EntityId, EntityId];
      expect(kin.get(wife, 'spouse')).toBe(man);
      expect(kin.get(man, 'spouse')).toBe(wife);
      expect(kin.get(wife, 'marriage')).toBe(e.id);
      expect(kin.get(man, 'marriage')).toBe(e.id);
      const hh = persons.get(wife, 'household') as EntityId;
      expect(persons.get(man, 'household')).toBe(hh);
      expect(e.payload.household).toBe(hh);
      const lw = vita.get(wife, 'lineage') as EntityId;
      const lm = vita.get(man, 'lineage') as EntityId;
      expect(lin.get(lw, 'sex')).toBe(0);
      expect(lin.get(lm, 'sex')).toBe(1);
      const gap =
        ageYears(lin.get(lw, 'birthTick'), e.tick) - ageYears(lin.get(lm, 'birthTick'), e.tick);
      expect(Math.abs(gap)).toBeLessThanOrEqual(tk.life.lifecycle.courtship.maxAgeGap);
      expect(lin.get(lw, 'firstMarriage')).toBe(e.tick + EPOCH_TICKS);
      expect(lin.get(lm, 'firstMarriage')).toBe(e.tick + EPOCH_TICKS);
      // same town: they lived in the same town before, and their home is there
      expect(homeTown.get(man)).toBe(homeTown.get(wife));
      expect(res.get(hh, 'town')).toBe(homeTown.get(wife));
    }
    // both towns married
    const towns = new Set(marriages.map((e) => res.get(e.payload.household as EntityId, 'town')));
    expect(towns.size).toBe(2);
    w.assertConsistent();
  });

  it('nobody marries a parent, a child or a (half-)sibling', () => {
    const tk = eagerTokens({ acceptBasePermille: 1000 });
    const p: Record<string, EntityId> = {};
    const sim = runDays(
      tk,
      (b) => {
        const hh = () => b.household(50);
        p.mum = b.person(hh(), 32, { sex: 0 });
        p.dad = b.person(hh(), 31, { sex: 1 });
        p.son = b.person(hh(), 20, { sex: 1, mother: p.mum, father: p.dad });
        p.d1 = b.person(hh(), 19, { sex: 0, father: p.dad }); // paternal half-sister of son
        p.d2 = b.person(hh(), 21, { sex: 0, mother: p.mum }); // maternal half-sister of son
      },
      [courtshipSystem(tk)],
      336,
    );
    const kin = sim.world.store(tk.kin);
    const spouse = (x: EntityId) => kin.get(x, 'spouse');
    // forbidden: mother-son, father-daughter, both half-sibling pairs
    expect(spouse(p.son!)).toBe(0);
    expect(spouse(p.d1!)).toBe(0);
    // the unrelated pairs (mum-dad or d2-dad) do marry, so the filter is what kept the others apart
    expect([p.mum, p.d2]).toContain(spouse(p.dad!));
  });

  it('a woman never marries her own father even when he is her only choice', () => {
    const tk = eagerTokens({ acceptBasePermille: 1000 });
    let dad = 0 as EntityId;
    const sim = runDays(
      tk,
      (b) => {
        dad = b.person(b.household(50), 30, { sex: 1 });
        b.person(b.household(50), 18, { sex: 0, father: dad });
      },
      [courtshipSystem(tk)],
      336,
    );
    expect(sim.world.resource(tk.lifeTally).get('marriages')).toBe(0);
    expect(sim.world.store(tk.kin).get(dad, 'spouse')).toBe(0);
  });

  it('a refused proposal emits life.rejected and lowers her opinion of him', () => {
    const tk = eagerTokens({ acceptBasePermille: 0 });
    const sim = runDays(
      tk,
      (b) => {
        b.person(b.household(50), 22, { sex: 0 });
        b.person(b.household(50), 24, { sex: 1 });
      },
      [courtshipSystem(tk)],
      29,
      { verify: true },
    );
    const evs = sim.world.events.since(0);
    expect(evs.filter((e) => e.type === 'life.marriage').length).toBe(0);
    const rejected = evs.filter((e) => e.type === 'life.rejected');
    expect(rejected.length).toBeGreaterThan(0);
    expect(rejected[0]!.payload.opinion).toBeLessThan(0);
  });

  it('a remarriage keeps the first-marriage date; a first marriage records it', () => {
    const tk = eagerTokens({ acceptBasePermille: 1000 });
    let widow = 0 as EntityId;
    let groom = 0 as EntityId;
    const earlier = EPOCH_TICKS - 10 * 8064;
    const sim = runDays(
      tk,
      (b) => {
        widow = b.person(b.household(50), 35, { sex: 0 });
        b.world.store(tk.lineage).set(b.linOf(widow), 'firstMarriage', earlier);
        groom = b.person(b.household(50), 37, { sex: 1 });
      },
      [courtshipSystem(tk)],
      336,
    );
    const lin = sim.world.store(tk.lineage);
    const vita = sim.world.store(tk.vita);
    const wed = sim.world.events.since(0).find((e) => e.type === 'life.marriage')!;
    expect(wed).toBeDefined();
    expect(lin.get(vita.get(widow, 'lineage') as EntityId, 'firstMarriage')).toBe(earlier);
    expect(lin.get(vita.get(groom, 'lineage') as EntityId, 'firstMarriage')).toBe(
      wed.tick + EPOCH_TICKS,
    );
  });

  it('husbands are older on average: the data age gap tilts attraction toward older men', () => {
    const tk = eagerTokens();
    const sim = runDays(
      tk,
      (b) => {
        // fewer women than men, so who is chosen (not who is left) sets the gap
        for (let k = 0; k < 50; k++) b.person(b.household(50), 23, { sex: 0 });
        // men 17..29, symmetric around the women's age: without a preference the mean gap would be ~0
        for (let k = 0; k < 160; k++) b.person(b.household(50), 17 + (k % 13), { sex: 1 });
      },
      [courtshipSystem(tk)],
      336,
    );
    const lin = sim.world.store(tk.lineage);
    const vita = sim.world.store(tk.vita);
    let gap = 0;
    let n = 0;
    for (const e of sim.world.events.since(0)) {
      if (e.type !== 'life.marriage') continue;
      const [w, m] = e.actors as [EntityId, EntityId];
      const age = (p: EntityId) =>
        ageYears(lin.get(vita.get(p, 'lineage') as EntityId, 'birthTick'), e.tick);
      gap += age(m) - age(w);
      n++;
    }
    expect(n).toBeGreaterThan(30);
    expect(gap / n).toBeGreaterThanOrEqual(1);
  });

  it('runs in verify mode with household moves and conserves money', () => {
    const tk = eagerTokens();
    const sim = runDays(
      tk,
      (b) => {
        for (let k = 0; k < 30; k++) b.person(b.household(60), 24, { sex: k % 2 });
      },
      [courtshipSystem(tk)],
      15,
      { verify: true },
    );
    expect(sim.world.resource(tk.lifeTally).get('marriages')).toBeGreaterThan(3);
    sim.world.assertConsistent();
  });
});

describe('attraction', () => {
  it('is the weighted mean of its parts, 500 without weights', () => {
    const w = { personalityFit: 30, sharedValues: 25, proximity: 20, wealth: 25, ageGap: 0 };
    const parts = { fit: 1000, values: 0, proximity: 500, wealth: 1000, age: 0 };
    expect(attraction(w, parts)).toBe(Math.floor((30_000 + 10_000 + 25_000) / 100));
    expect(
      attraction({ ...w, personalityFit: 0, sharedValues: 0, proximity: 0, wealth: 0 }, parts),
    ).toBe(500);
    expect(attraction({ ...w, ageGap: 100 }, { ...parts, age: 1000 })).toBe(
      Math.floor((30_000 + 10_000 + 25_000 + 100_000) / 200),
    );
  });
});
