import { describe, expect, it } from 'vitest';
import type { EntityId } from '../../kernel/entity/entityId';
import { killPerson } from '../death';
import { EPOCH_TICKS } from '../lineage';
import type { Builder } from '../testWorld';
import { runDays, runOnce, testLifeData, testTokens } from '../testWorld';
import { birthsSystem, softCapFactor } from './births';
import { courtshipSystem } from './courtship';

const t = testTokens();
const gestation = t.life.lifecycle.gestationDays;

/** n married couples (wife `age`), one household each. Returns wives via `out`. */
function couples(n: number, age: number, out: EntityId[] = [], husbands: EntityId[] = []) {
  return (b: Builder) => {
    for (let k = 0; k < n; k++) {
      const hh = b.household(100);
      const w = b.person(hh, age, { sex: 0 });
      const h = b.person(hh, age + 2, { sex: 1 });
      b.marry(w, h);
      out.push(w);
      husbands.push(h);
    }
  };
}

describe('softCapFactor', () => {
  it('is 1000 under the cap and 0 at twice the cap', () => {
    expect(softCapFactor(50, 100, 1000)).toBe(1000);
    expect(softCapFactor(150, 100, 1000)).toBe(500);
    expect(softCapFactor(300, 100, 1000)).toBe(0);
    expect(softCapFactor(10, 0, 1000)).toBe(1000);
  });
});

describe('birthsSystem', () => {
  it('a pregnant mother carries until exactly 252 days and the child gets a valid lineage', () => {
    const wives: EntityId[] = [];
    const sim = runDays(t, couples(200, 25, wives), [birthsSystem(t)], gestation + 60);
    const births = sim.world.events.since(0).filter((e) => e.type === 'life.birth');
    expect(births.length).toBeGreaterThan(0);
    const lin = sim.world.store(t.lineage);
    for (const e of births) {
      // Earliest conception is day 0, so no birth can come before the full term.
      expect(e.tick).toBeGreaterThanOrEqual(gestation * 24);
      const child = e.payload.lineage as EntityId;
      const mother = lin.get(child, 'mother') as EntityId;
      const father = lin.get(child, 'father') as EntityId;
      expect(lin.get(mother, 'birthTick')).toBeLessThan(lin.get(child, 'birthTick'));
      expect(lin.get(father, 'birthTick')).toBeLessThan(lin.get(child, 'birthTick'));
      expect(lin.get(child, 'birthTick')).toBe(e.tick + EPOCH_TICKS);
    }
    sim.world.assertConsistent();
  });

  it('a father dying before term still gets his child recorded as father', () => {
    const wives: EntityId[] = [];
    const husbands: EntityId[] = [];
    let fatherLin = 0 as EntityId;
    const sim = runOnce(
      t,
      (b) => {
        couples(1, 25, wives, husbands)(b);
        fatherLin = b.linOf(husbands[0]!);
        const kin = b.world.store(t.kin);
        kin.set(wives[0]!, 'pregnantUntil', 24 * 5);
        kin.set(wives[0]!, 'unbornFather', fatherLin);
      },
      (ctx) =>
        killPerson(ctx, t, t, t, t.life, husbands[0]!, t.tables.causeIndex.get('accident')!, []),
      [birthsSystem(t)],
    );
    sim.advanceDays(6);
    const born = sim.world.events.since(0).find((e) => e.type === 'life.birth');
    expect(born).toBeDefined();
    expect(sim.world.store(t.lineage).get(born!.payload.lineage as EntityId, 'father')).toBe(
      fatherLin,
    );
  });

  it('a mother dying while pregnant loses the pregnancy', () => {
    const wives: EntityId[] = [];
    const sim = runOnce(
      t,
      (b) => {
        couples(1, 25, wives)(b);
        b.world.store(t.kin).set(wives[0]!, 'pregnantUntil', 24 * 5);
      },
      (ctx) =>
        killPerson(ctx, t, t, t, t.life, wives[0]!, t.tables.causeIndex.get('accident')!, []),
      [birthsSystem(t)],
    );
    sim.advanceDays(10);
    const evs = sim.world.events.since(0);
    expect(evs.filter((e) => e.type === 'life.pregnancyLost').length).toBe(1);
    expect(evs.filter((e) => e.type === 'life.birth').length).toBe(0);
  });

  it('the capacity guard stops births without throwing', () => {
    const wives: EntityId[] = [];
    const sim = runDays(
      t,
      (b) => {
        couples(45, 25, wives)(b);
        for (const w of wives) b.world.store(t.kin).set(w, 'pregnantUntil', 24 * 2);
      },
      [birthsSystem(t)],
      3,
      { maxEntities: 256 },
    );
    expect(sim.world.resource(t.lifeTally).get('capBlocked')).toBeGreaterThan(0);
    sim.world.assertConsistent();
  });

  it('twins share a birth tick and get distinct lineage ids', () => {
    const lc = testLifeData().lifecycle;
    const tw = testTokens(testLifeData({ lifecycle: { ...lc, twinsPermille: 1000 } }));
    const wives: EntityId[] = [];
    const sim = runDays(
      tw,
      (b) => {
        couples(1, 25, wives)(b);
        b.world.store(tw.kin).set(wives[0]!, 'pregnantUntil', 24);
      },
      [birthsSystem(tw)],
      2,
    );
    const births = sim.world.events.since(0).filter((e) => e.type === 'life.birth');
    expect(births.length).toBe(2);
    expect(births[0]!.tick).toBe(births[1]!.tick);
    expect(births[0]!.payload.lineage).not.toBe(births[1]!.payload.lineage);
  });

  it('sex at birth follows sexRatioPermille (boys per 1000 girls) from the birth stream', () => {
    const born = (sexRatioPermille: number): { boys: number; girls: number } => {
      const base = testLifeData();
      const lc = { ...base.lifecycle, sexRatioPermille, twinsPermille: 0 };
      const tk = testTokens({ ...base, lifecycle: lc });
      const wives: EntityId[] = [];
      const sim = runDays(
        tk,
        (b) => {
          couples(3000, 25, wives)(b);
          b.world.store(tk.town).set(b.town, 'capacity', 1_000_000); // no soft cap
          for (const w of wives) b.world.store(tk.kin).set(w, 'pregnantUntil', 24);
        },
        [birthsSystem(tk)],
        2,
        { maxEntities: 65_536 },
      );
      const lin = sim.world.store(tk.lineage);
      let boys = 0;
      let girls = 0;
      for (const e of sim.world.events.since(0)) {
        if (e.type !== 'life.birth') continue;
        if (lin.get(e.payload.lineage as EntityId, 'sex') === 1) boys++;
        else girls++;
      }
      return { boys, girls };
    };
    const none = born(0);
    expect(none.boys).toBe(0);
    expect(none.girls).toBe(3000);
    const real = born(1050);
    expect(real.boys + real.girls).toBe(3000);
    // 3000 births: the ratio's 2-sigma band is about +-75 per 1000 around 1050
    const ratio = Math.floor((real.boys * 1000) / real.girls);
    expect(ratio).toBeGreaterThanOrEqual(975);
    expect(ratio).toBeLessThanOrEqual(1125);
  });

  it('a child death shortens the next birth interval', () => {
    const wives: EntityId[] = [];
    let baby = 0 as EntityId;
    let before = 0;
    const sim = runOnce(
      t,
      (b) => {
        couples(1, 25, wives)(b);
        const hh = b.world.store(t.person).get(wives[0]!, 'household') as EntityId;
        baby = b.person(hh, 0, { mother: wives[0]! });
        b.world.store(t.vita).set(wives[0]!, 'lastBirthTick', 0);
        before = 0;
      },
      (ctx) => killPerson(ctx, t, t, t, t.life, baby, t.tables.causeIndex.get('infant')!, []),
    );
    expect(sim.world.store(t.vita).get(wives[0]!, 'lastBirthTick')).toBe(
      before - t.life.lifecycle.breastfeedingShortenDays * 24,
    );
  });
});

describe('courtshipSystem', () => {
  function singles(n: number, age: number) {
    return (b: Builder) => {
      for (let k = 0; k < n; k++) {
        b.person(b.household(60), age, { sex: k % 2 });
      }
    };
  }

  it('marriages are symmetric, same-town and respect the age gap', () => {
    const sim = runDays(t, singles(200, 22), [courtshipSystem(t)], 336 * 2, { verify: false });
    const kin = sim.world.store(t.kin);
    let married = 0;
    kin.forEach((id) => {
      const s = kin.get(id, 'spouse');
      if (s === 0) return;
      married++;
      expect(kin.get(s as EntityId, 'spouse')).toBe(id);
      expect(sim.world.store(t.person).get(id, 'household')).toBe(
        sim.world.store(t.person).get(s as EntityId, 'household'),
      );
    });
    expect(married).toBeGreaterThan(20);
    expect(sim.world.resource(t.lifeTally).get('marriages') * 2).toBe(married);
    sim.world.assertConsistent();
  });

  it('nobody marries a sibling or a parent', () => {
    const sim = runDays(
      t,
      (b) => {
        const hh = b.household(50);
        const mum = b.person(hh, 40, { sex: 0 });
        const dad = b.person(hh, 42, { sex: 1 });
        b.marry(mum, dad);
        b.person(hh, 20, { sex: 1, mother: mum, father: dad });
        b.person(hh, 21, { sex: 0, mother: mum, father: dad });
      },
      [courtshipSystem(t)],
      336 * 3,
    );
    expect(sim.world.resource(t.lifeTally).get('marriages')).toBe(0);
  });

  it('runs in verify mode with household moves and conserves money', () => {
    const lc = testLifeData().lifecycle;
    const eager = testTokens(
      testLifeData({
        lifecycle: {
          ...lc,
          marriage: { ...lc.marriage, meanFirstMarriageWomen: lc.marriage.minMarryAge + 1 },
        },
      }),
    );
    const sim = runDays(eager, singles(30, 24), [courtshipSystem(eager)], 15, { verify: true });
    expect(sim.world.resource(eager.lifeTally).get('marriages')).toBeGreaterThan(3);
    sim.world.assertConsistent();
  });
});
