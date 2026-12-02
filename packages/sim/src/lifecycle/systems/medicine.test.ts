import { describe, expect, it } from 'vitest';
import { idIndex, type EntityId } from '../../kernel/entity/entityId';
import type { MedicineData } from '../medicineData';
import { deathScenario, TICK } from '../scenario.testkit';
import { medicineSystem } from './medicine';
import { runSystem } from './runSystem.testkit';

const YEAR = 8064;
const STUDY = 5; // lastVerb = verb index + 1; study is appended after the 4 fixture verbs

function setup(patchMedicine?: (m: MedicineData) => void) {
  const s = deathScenario();
  const medicine: MedicineData = JSON.parse(JSON.stringify(s.lifeData.medicine)) as MedicineData;
  if (patchMedicine) patchMedicine(medicine);
  const d = { lifecycle: s.life.lifecycle, medicine };
  const verbIds = [...s.compiled.verbIds, 'study'];
  const sys = medicineSystem(s.lt, s.wt, s.mt, d, verbIds);
  const R = s.world.resource(s.lt.medicine);
  const TH = s.world.store(s.lt.townHealth);
  const townOf = (p: EntityId): EntityId =>
    s.world.store(s.wt.residence).get(s.hhOf(p), 'town') as EntityId;
  const adults = s.persons.slice();
  adults.forEach((p) => {
    s.setAge(p, 30);
    s.L.set(s.lid(p), 'intelligence', 128);
  });
  const verb = (p: EntityId, v: number) => s.PS.set(p, 'lastVerb', v);
  const year = (n: number) => runSystem(s.world, sys, TICK + n * YEAR);
  const practitioners = (): EntityId[] => {
    const out: EntityId[] = [];
    s.V.forEach((p, i) => {
      if ((s.V.columns.practice[i] ?? 0) > 0) out.push(p);
    });
    return out;
  };
  return { s, sys, R, TH, townOf, adults, verb, year, practitioners };
}

describe('medicineSystem knowledge and tier', () => {
  it('knowledge = old - decay + scholars weighted by intelligence', () => {
    const { R, adults, verb, year } = setup();
    adults.slice(0, 10).forEach((p) => verb(p, STUDY));
    R.set('knowledge', 1000);
    year(0);
    expect(R.get('knowledge')).toBe(1000 - 15 + 50);
  });

  it('intelligence weights the points (255 vs 128)', () => {
    const { s, R, adults, verb, year } = setup();
    adults.slice(0, 10).forEach((p) => {
      verb(p, STUDY);
      s.L.set(s.lid(p), 'intelligence', 255);
    });
    year(0);
    expect(R.get('knowledge')).toBe(Math.floor((5 * 2550) / 128));
  });

  it('tier rises only when knowledge crosses its threshold and can slip back when scholars vanish', () => {
    const { s, R, year } = setup();
    R.set('knowledge', 199);
    year(0);
    expect(R.get('techTier')).toBe(0);
    expect(s.eventsOf('life.techTier')).toHaveLength(0);
    R.set('knowledge', 215);
    year(1);
    expect(R.get('knowledge')).toBe(215 - 3);
    expect(R.get('techTier')).toBe(1);
    const up = s.eventsOf('life.techTier');
    expect(up).toHaveLength(1);
    expect(up[0]?.payload).toMatchObject({ from: 0, to: 1, knowledge: 212 });
    for (let y = 2; y < 8; y++) year(y);
    expect(R.get('techTier')).toBe(0);
    const all = s.eventsOf('life.techTier');
    expect(all).toHaveLength(2);
    expect(all[1]?.payload).toMatchObject({ from: 1, to: 0 });
    expect(R.get('knowledge')).toBeLessThan(200);
  });

  it('same seed same tier history', () => {
    const run = () => {
      const { R, adults, verb, year, practitioners } = setup();
      adults.slice(0, 60).forEach((p, i) => verb(p, i % 2 === 0 ? STUDY : 4));
      const hist: number[] = [];
      for (let y = 0; y < 12; y++) {
        year(y);
        hist.push(R.get('techTier'), R.get('knowledge'), practitioners().length);
      }
      return hist;
    };
    expect(run()).toEqual(run());
  });
});

describe('medicineSystem practitioners', () => {
  const rich = (m: MedicineData) => {
    m.practitioners.perTownPermille = 100;
  };

  it('practitioner count never exceeds the data share, and each gets a staffed role and a job', () => {
    const { s, adults, verb, townOf, year, practitioners } = setup(rich);
    adults.forEach((p) => verb(p, 4)); // help
    for (let y = 0; y < 3; y++) year(y);
    const byTown = new Map<number, number>();
    const pop = new Map<number, number>();
    adults.forEach((p) => {
      const t = idIndex(townOf(p));
      pop.set(t, (pop.get(t) ?? 0) + 1);
    });
    for (const p of practitioners()) {
      const t = idIndex(townOf(p));
      byTown.set(t, (byTown.get(t) ?? 0) + 1);
      expect(s.V.get(p, 'practice')).toBeGreaterThanOrEqual(1);
      expect(s.V.get(p, 'practice')).toBeLessThanOrEqual(2); // physician needs tier 2
      expect(s.P.get(p, 'employed')).toBe(1);
    }
    expect(byTown.size).toBeGreaterThan(0);
    for (const [t, n] of byTown) expect(n).toBe(Math.floor(((pop.get(t) ?? 0) * 100) / 1000));
  });

  it('only qualified people become practitioners', () => {
    const { s, adults, verb, year, practitioners } = setup(rich);
    const [dull, idle, kid, ok] = adults;
    if (!dull || !idle || !kid || !ok) throw new Error('need people');
    s.L.set(s.lid(dull), 'intelligence', 100);
    verb(dull, 4);
    verb(idle, 1);
    verb(kid, 4);
    s.setAge(kid, 9);
    // everyone else is idle, so only `ok` can qualify
    adults.forEach((p) => {
      if (p !== ok && p !== dull && p !== kid) verb(p, 1);
    });
    verb(ok, STUDY);
    for (let y = 0; y < 3; y++) year(y);
    expect(practitioners()).toEqual([ok]);
  });

  it('records careCapacity (practitioner count) and sanitation per town', () => {
    const { s, R, TH, adults, verb, townOf, year, practitioners } = setup(rich);
    adults.forEach((p) => verb(p, 4));
    R.set('knowledge', 900); // tier 2: sanitation -100
    year(0);
    expect(R.get('techTier')).toBe(2);
    const counts = new Map<number, number>();
    for (const p of practitioners()) {
      const t = townOf(p);
      counts.set(t, (counts.get(t) ?? 0) + 1);
    }
    expect(counts.size).toBeGreaterThan(0);
    for (const [t, n] of counts) {
      expect(TH.get(t as EntityId, 'careCapacity')).toBe(n);
      expect(TH.get(t as EntityId, 'sanitation')).toBe(-100);
    }
    expect(s.world.store(s.wt.town).count).toBeGreaterThan(0);
  });

  it('a dead practitioner leaves the census and an aged-out one loses the slot', () => {
    const { s, TH, adults, verb, townOf, year, practitioners } = setup(rich);
    adults.forEach((p) => verb(p, 4));
    year(0);
    const before = practitioners();
    expect(before.length).toBeGreaterThan(1);
    const [a, b] = before;
    if (!a || !b) throw new Error('need two');
    const ta = townOf(a);
    const capA = TH.get(ta, 'careCapacity');
    s.kill(a);
    s.setAge(b, 90);
    year(1);
    expect(practitioners()).not.toContain(a);
    expect(s.V.get(b, 'practice')).toBe(0);
    expect(TH.get(ta, 'careCapacity')).toBeLessThanOrEqual(capA);
  });
});

describe('medicine minimum per town (real data ratio, no patching)', () => {
  /** Puts `n` adults into one town and everyone else into a different town; returns the first town's people. */
  function townOf(n: number) {
    const x = setup();
    const { s, adults, townOf: tOf } = x;
    const hhs = s.hs.slice(1);
    const a = hhs[0];
    const b = hhs.find(
      (h) =>
        s.world.store(s.wt.residence).get(h, 'town') !==
        s.world.store(s.wt.residence).get(a as EntityId, 'town'),
    );
    if (!a || !b) throw new Error('need two towns');
    adults.forEach((p, i) => s.moveTo(p, i < n ? a : b));
    const inTown = adults.slice(0, n);
    return { ...x, inTown, a, tOf };
  }
  const real = (pop: number) => Math.floor((pop * 8) / 1000);

  it('a town of 40 gets no practitioner, 60 gets the minimum of 1', () => {
    for (const [n, want] of [
      [40, 0],
      [60, 1],
    ] as const) {
      const { adults, verb, year, practitioners, inTown, townOf: tOf } = townOf(n);
      adults.forEach((p) => verb(p, 4));
      year(0);
      const mine = practitioners().filter((p) => inTown.includes(p));
      expect(mine.length).toBe(want);
      expect(tOf(inTown[0] as EntityId)).toBeDefined();
    }
  });

  it('a town of 200 gets the larger of the two terms', () => {
    const { adults, verb, year, practitioners, inTown } = townOf(200);
    adults.forEach((p) => verb(p, 4));
    year(0);
    expect(Math.max(real(200), 1)).toBe(1);
    expect(practitioners().filter((p) => inTown.includes(p))).toHaveLength(1);
  });

  it('a town of 500 follows the ratio when it exceeds the minimum', () => {
    const { adults, verb, year, practitioners, inTown } = townOf(500);
    adults.forEach((p) => verb(p, 4));
    year(0);
    expect(real(500)).toBe(4);
    expect(practitioners().filter((p) => inTown.includes(p))).toHaveLength(4);
  });

  it('the minimum applies only when a qualified candidate exists', () => {
    const { adults, verb, year, practitioners } = townOf(60);
    adults.forEach((p) => verb(p, 1)); // nobody helps or studies
    year(0);
    expect(practitioners()).toHaveLength(0);
  });
});
