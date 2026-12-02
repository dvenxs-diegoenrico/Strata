import { describe, expect, it } from 'vitest';
import type { EntityId } from '../../kernel/entity/entityId';
import { TICK, deathScenario } from '../scenario.testkit';
import { lineageCensusSystem } from './lineageCensus';
import { runSystem } from './runSystem.testkit';

function setup() {
  const s = deathScenario();
  const sys = lineageCensusSystem(s.lt, s.wt, s.lifeData);
  const hh = s.household();
  for (let i = 0; i < 14; i++) s.household(); // empty households feed the dump with spare people
  const T = s.world.store(s.wt.town);
  const add = (age: number, athl = 128, employed = 1): EntityId => {
    const p = s.person(hh, age, 0);
    s.L.set(s.lid(p), 'athleticism', athl);
    s.P.set(p, 'employed', employed);
    return p;
  };
  const run = (): { workers: number; population: number } => {
    runSystem(s.world, sys, TICK);
    let workers = 0;
    let population = 0;
    T.forEach((id) => {
      workers += T.get(id, 'workers');
      population += T.get(id, 'population');
    });
    return { workers, population };
  };
  return { s, add, run, hh, T };
}

describe('lineageCensusSystem', () => {
  it('a child never counts as a worker, even if flagged employed', () => {
    const { add, run, s } = setup();
    s.world.store(s.wt.person).forEachIndex((i) => {
      s.world.store(s.wt.person).columns.employed[i] = 0;
    });
    const base = run();
    add(3);
    add(9);
    add(30);
    const r = run();
    expect(r.population).toBe(s.world.store(s.wt.person).count);
    expect(r.population).toBe(base.population);
    expect(r.workers).toBe(base.workers + 1);
  });

  it('only employed people of working stages count; elders count, twilight does not', () => {
    const { add, run, s } = setup();
    s.world.store(s.wt.person).forEachIndex((i) => {
      s.world.store(s.wt.person).columns.employed[i] = 0;
    });
    const base = run();
    add(30, 128, 0);
    add(55);
    add(70);
    const r = run();
    expect(r.workers - base.workers).toBe(1);
    expect(r.population).toBe(base.population);
  });

  it('a sick person who cannot work is excluded; one who can still counts', () => {
    const { add, run, s } = setup();
    s.world.store(s.wt.person).forEachIndex((i) => {
      s.world.store(s.wt.person).columns.employed[i] = 0;
    });
    const base = run();
    const a = add(30);
    const b = add(30);
    add(30);
    const ill = s.lifeData.mortality.illnesses;
    const cant = ill.findIndex((i) => !i.canWork);
    const can = ill.findIndex((i) => i.canWork);
    const C = s.world.store(s.lt.condition);
    C.add(a, { illness: cant + 1, severity: 100, since: 0 });
    C.add(b, { illness: can + 1, severity: 100, since: 0 });
    expect(run().workers - base.workers).toBe(2);
  });

  it('a high-athleticism town produces measurably more workers than a low one with equal headcount', () => {
    const lo = setup();
    const hi = setup();
    for (const x of [lo, hi]) {
      x.s.world.store(x.s.wt.person).forEachIndex((i) => {
        x.s.world.store(x.s.wt.person).columns.employed[i] = 0;
      });
    }
    const baseLo = lo.run().workers;
    const baseHi = hi.run().workers;
    for (let i = 0; i < 20; i++) {
      lo.add(30, 20);
      hi.add(30, 235);
    }
    const a = lo.run().workers - baseLo;
    const b = hi.run().workers - baseHi;
    expect(b).toBeGreaterThan(a + 3);
    // exact: weight = 1000 + 150*(athl-128)/128 floored
    expect(a).toBe(Math.floor((20 * (1000 + Math.floor((150 * (20 - 128)) / 128))) / 1000));
    expect(b).toBe(Math.floor((20 * (1000 + Math.floor((150 * (235 - 128)) / 128))) / 1000));
  });

  it('stunting lowers expressed athleticism and so the weight', () => {
    const { add, run, s } = setup();
    s.world.store(s.wt.person).forEachIndex((i) => {
      s.world.store(s.wt.person).columns.employed[i] = 0;
    });
    const base = run().workers;
    for (let i = 0; i < 20; i++) {
      const p = add(30, 128);
      s.V.set(p, 'stunting', 40);
    }
    // expressed = 88: weight = 1000 + floor(150*(88-128)/128) = 953
    expect(run().workers - base).toBe(Math.floor((20 * 953) / 1000));
  });

  it('replaces M3: population counts everyone', () => {
    const { run, s } = setup();
    expect(run().population).toBeGreaterThan(0);
    expect(s.world.store(s.wt.person).count).toBeGreaterThan(0);
  });
});
