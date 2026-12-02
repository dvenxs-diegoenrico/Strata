import { describe, expect, it } from 'vitest';
import type { EntityId } from '../../kernel/entity/entityId';
import { killPerson } from '../death';
import { EPOCH_TICKS } from '../lineage';
import type { Builder } from '../testWorld';
import { runDays, runOnce, testLifeData, testTokens } from '../testWorld';
import type { Simulation } from '../../kernel/simulation';
import { GENE_IDS } from '../dataSchemas';
import type { GeneRow } from '../genes';
import type { LineageTokens } from '../tokens';
import { birthsSystem, softCapFactor } from './births';

const t = testTokens();
const gestation = t.life.lifecycle.gestationDays;

const flat = (v: number): GeneRow => {
  const row = {} as GeneRow;
  for (const g of GENE_IDS) row[g] = v;
  return row;
};

function kinPregnant(sim: Simulation<LineageTokens>): number {
  let n = 0;
  const kin = sim.world.store(sim.def.tokens.kin);
  kin.forEach((id) => {
    if (kin.get(id, 'pregnantUntil') > 0) n++;
  });
  return n;
}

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
  it('conception emits life.conceived (caused by the marriage) and the birth comes exactly 252 days later', () => {
    const wives: EntityId[] = [];
    const marriages = new Map<EntityId, number>();
    const sim = runDays(
      t,
      (b) => {
        couples(200, 25, wives)(b);
        b.world.store(t.town).set(b.town, 'capacity', 1_000_000); // no soft cap
        for (const w of wives) {
          const ev = b.world.events.emit({ type: 'life.marriage', actors: [w] });
          b.world.store(t.kin).set(w, 'marriage', ev);
          marriages.set(w, ev);
        }
      },
      [birthsSystem(t)],
      gestation + 40,
    );
    const evs = sim.world.events.since(0);
    const conceived = evs.filter((e) => e.type === 'life.conceived');
    const births = evs.filter((e) => e.type === 'life.birth');
    expect(conceived.length).toBeGreaterThan(100); // fecundability ~150 per month at 25: most within 40 days
    expect(births.length).toBeGreaterThan(0);
    const lin = sim.world.store(t.lineage);
    for (const c of conceived) {
      const mother = c.actors[0]!;
      expect(c.causes).toEqual([marriages.get(mother)]);
      expect(c.payload.dueTick).toBe(c.tick + gestation * 24);
    }
    for (const e of births) {
      const c = conceived.find((x) => x.id === e.causes[0])!;
      expect(c).toBeDefined(); // the birth is caused by its conception
      expect(e.tick).toBe(c.tick + gestation * 24); // exactly 252 days
      const child = e.payload.lineage as EntityId;
      const mother = lin.get(child, 'mother') as EntityId;
      const father = lin.get(child, 'father') as EntityId;
      expect(lin.get(mother, 'birthTick')).toBeLessThan(lin.get(child, 'birthTick'));
      expect(lin.get(father, 'birthTick')).toBeLessThan(lin.get(child, 'birthTick'));
      expect(lin.get(child, 'birthTick')).toBe(e.tick + EPOCH_TICKS);
      if (sim.world.store(t.kin).has(c.actors[0]!))
        expect(sim.world.store(t.kin).get(c.actors[0]!, 'conceived')).toBe(0); // cleared at birth
    }
    sim.world.assertConsistent();
  });

  it('newborn genes lie between the inheritance bounds, always 0..255', () => {
    const lc = testLifeData().lifecycle;
    const tg = testTokens(testLifeData({ lifecycle: { ...lc, twinsPermille: 0 } }));
    const h = tg.life.genes.heredity;
    const mean = tg.life.genes.founder.mean;
    const wives: EntityId[] = [];
    const parents: [number, number][] = [
      [4, 30],
      [250, 200],
      [0, 255],
      [128, 128],
    ];
    const sim = runDays(
      tg,
      (b) => {
        b.world.store(tg.town).set(b.town, 'capacity', 1_000_000);
        for (let k = 0; k < 400; k++) {
          const [gm, gf] = parents[k % parents.length]!;
          const hh = b.household(10);
          const w = b.person(hh, 25, { sex: 0, genes: flat(gm) });
          const f = b.person(hh, 27, { sex: 1, genes: flat(gf) });
          b.marry(w, f);
          b.world.store(tg.kin).set(w, 'pregnantUntil', 24);
          b.world.store(tg.kin).set(w, 'unbornFather', b.linOf(f));
          wives.push(w);
        }
      },
      [birthsSystem(tg)],
      2,
    );
    const lin = sim.world.store(tg.lineage);
    const births = sim.world.events.since(0).filter((e) => e.type === 'life.birth');
    expect(births.length).toBe(400);
    for (const e of births) {
      const c = e.payload.lineage as EntityId;
      for (const g of GENE_IDS) {
        const m = lin.get(lin.get(c, 'mother') as EntityId, g);
        const f = lin.get(lin.get(c, 'father') as EntityId, g);
        // blend of two segregated copies, pulled toward the founder mean, plus an occasional mutation step
        const lo = Math.max(0, Math.min(Math.min(m, f) - h.segregation, mean) - h.mutationStep);
        const hi = Math.min(255, Math.max(Math.max(m, f) + h.segregation, mean) + h.mutationStep);
        const v = lin.get(c, g);
        expect(Number.isInteger(v)).toBe(true);
        expect(v).toBeGreaterThanOrEqual(lo);
        expect(v).toBeLessThanOrEqual(hi);
      }
    }
  });

  it('a child born into a house already marked extinct revives it', () => {
    const wives: EntityId[] = [];
    const husbands: EntityId[] = [];
    let house = 0 as EntityId;
    const sim = runDays(
      t,
      (b) => {
        house = b.world.spawn();
        b.world.store(t.house).add(house, { name: 2, status: 1, extinctTick: 5 });
        couples(1, 25, wives, husbands)(b);
        b.world.store(t.lineage).set(b.linOf(husbands[0]!), 'house', house);
        b.world.store(t.kin).set(wives[0]!, 'pregnantUntil', 24);
        b.world.store(t.kin).set(wives[0]!, 'unbornFather', b.linOf(husbands[0]!));
      },
      [birthsSystem(t)],
      2,
    );
    const houses = sim.world.store(t.house);
    expect(houses.get(house, 'status')).toBe(0);
    expect(houses.get(house, 'extinctTick')).toBe(0);
    expect(houses.get(house, 'members')).toBeGreaterThanOrEqual(1);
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

  it('conceptions stop at 90% of entity capacity with one life.capBlocked per episode', () => {
    // capacity 256: a conception needs room for twins (4 entities) under 90%: (alive + 4) * 1000 < 256 * 900
    const run = (alive: number) => {
      const wives: EntityId[] = [];
      return runDays(
        t,
        (b) => {
          b.world.store(t.town).set(b.town, 'capacity', 1_000_000);
          couples(20, 25, wives)(b); // 2 + 20 * 5 = 102 entities
          while (b.world.entities.aliveCount < alive) b.world.spawn();
        },
        [birthsSystem(t)],
        60,
        { maxEntities: 256 },
      );
    };
    const open = run(226);
    expect(
      open.world.events.since(0).filter((e) => e.type === 'life.conceived').length,
    ).toBeGreaterThan(0);
    expect(open.world.events.since(0).filter((e) => e.type === 'life.capBlocked').length).toBe(0);
    const shut = run(227);
    const evs = shut.world.events.since(0);
    expect(evs.filter((e) => e.type === 'life.conceived').length).toBe(0);
    const blocked = evs.filter((e) => e.type === 'life.capBlocked');
    expect(blocked.length).toBe(1);
    expect(blocked[0]!.payload).toMatchObject({ capPermille: 900, alive: 227, capacity: 256 });
    const tally = shut.world.resource(t.lifeTally);
    expect(tally.get('capBlocked')).toBeGreaterThan(1); // every blocked conception is counted
    expect(tally.get('capBlockedSince')).toBe(blocked[0]!.tick + 1);
    expect(kinPregnant(shut)).toBe(0);
    shut.world.assertConsistent();
  });

  it('a delivery never spawns past the hard capacity: it is cancelled with the event instead of throwing', () => {
    const wives: EntityId[] = [];
    const sim = runDays(
      t,
      (b) => {
        couples(45, 25, wives)(b); // 2 + 45 * 5 = 227 of 256: each birth adds 2
        for (const w of wives) b.world.store(t.kin).set(w, 'pregnantUntil', 24 * 2);
      },
      [birthsSystem(t)],
      3,
      { maxEntities: 256 },
    );
    expect(sim.world.entities.aliveCount).toBeLessThanOrEqual(256);
    expect(sim.world.resource(t.lifeTally).get('capBlocked')).toBeGreaterThan(0);
    expect(sim.world.events.since(0).filter((e) => e.type === 'life.capBlocked').length).toBe(1);
    expect(kinPregnant(sim)).toBe(0);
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
