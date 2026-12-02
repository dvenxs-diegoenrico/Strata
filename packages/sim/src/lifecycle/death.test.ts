import fc from 'fast-check';
import { describe, expect, it } from 'vitest';
import type { EntityId } from '../kernel/entity/entityId';
import { idIndex } from '../kernel/entity/entityId';
import type { EventId } from '../kernel/events/event';
import { adjustOpinion } from '../mind/opinions';
import { EPOCH_TICKS } from './lineage';
import { TICK, deathScenario } from './scenario.testkit';
import { genesisTestWorld, runInSystem } from './testWorld';
import { DEATH_ACCESS, killPerson } from './death';

describe('killPerson', () => {
  it('death event lists the supplied causes and records cause, age and death tick', () => {
    const s = deathScenario();
    const A = s.household();
    const d = s.person(A, 70, 1);
    s.person(A, 40, 0);
    const sick = s.world.events.emit({ type: 'life.sick', actors: [d] });
    const lid = s.lid(d);
    const died = s.kill(d, 'sickness', [sick]);
    const ev = s.world.events.get(died)!;
    expect(ev.type).toBe('person.died');
    expect(ev.causes).toEqual([sick]);
    expect(ev.payload.cause).toBe('sickness');
    expect(ev.payload.age).toBe(70);
    expect(ev.actors).toContain(d);
    expect(s.L.get(lid, 'deathTick')).toBe(TICK + EPOCH_TICKS);
    expect(s.L.get(lid, 'cause')).toBe(s.causeIndex('sickness') + 1);
    const tally = s.world.resource(s.lt.lifeTally);
    expect(tally.get('deaths')).toBe(1);
    expect(tally.get('died_sickness')).toBe(1);
    expect(s.P.has(d)).toBe(false);
    expect(s.V.has(d)).toBe(false);
  });

  it('decrements household and house members, keeps the household while an adult remains', () => {
    const s = deathScenario();
    const A = s.household();
    const d = s.person(A, 50, 1);
    const w = s.person(A, 45, 0);
    const house = s.L.get(s.lid(d), 'house') as EntityId;
    const before = s.world.store(s.lt.house).get(house, 'members');
    s.kill(d);
    expect(s.HH.get(A, 'members')).toBe(1);
    expect(s.world.store(s.lt.house).get(house, 'members')).toBe(before - 1);
    expect(s.HH.has(A)).toBe(true);
    expect(s.hhOf(w)).toBe(A);
  });

  it("clears the surviving spouse's tie and counts the widowed", () => {
    const s = deathScenario();
    const A = s.household();
    const d = s.person(A, 50, 1);
    const w = s.person(A, 45, 0);
    s.marry(d, w);
    s.kill(d);
    expect(s.K.get(w, 'spouse')).toBe(0);
    expect(s.world.resource(s.lt.lifeTally).get('widowed')).toBe(1);
  });

  it('pregnant mother dying logs the lost pregnancy', () => {
    const s = deathScenario();
    const A = s.household();
    const m = s.person(A, 25, 0);
    const f = s.person(A, 28, 1);
    s.marry(m, f);
    s.K.set(m, 'pregnantUntil', TICK + 2000);
    s.K.set(m, 'unbornFather', f);
    const died = s.kill(m, 'childbirth');
    const lost = s.eventsOf('life.pregnancyLost');
    expect(lost).toHaveLength(1);
    expect(lost[0]!.causes).toEqual([died]);
    expect(lost[0]!.actors).toContain(m);
  });

  it('an infant death pulls the mother last-birth tick earlier (breastfeeding ends)', () => {
    const s = deathScenario();
    const A = s.household();
    const m = s.person(A, 25, 0);
    const baby = s.person(A, 1, 1);
    s.setParents(baby, m, 0);
    const real = s.L.get(s.lid(baby), 'birthTick') - EPOCH_TICKS;
    s.V.set(m, 'lastBirthTick', real);
    s.kill(baby, 'infant');
    const shorten = s.lifeData.lifecycle.breastfeedingShortenDays * 24;
    expect(s.V.get(m, 'lastBirthTick')).toBe(real - shorten);
  });

  it('a death at 2+ years or of a child who is not the youngest leaves the spacing alone', () => {
    const s = deathScenario();
    const A = s.household();
    const m = s.person(A, 30, 0);
    const older = s.person(A, 3, 1);
    const infantNotYoungest = s.person(A, 1, 0);
    const youngest = s.person(A, 0, 1);
    for (const c of [older, infantNotYoungest, youngest]) s.setParents(c, m, 0);
    const real = s.L.get(s.lid(youngest), 'birthTick') - EPOCH_TICKS;
    s.V.set(m, 'lastBirthTick', real);
    s.kill(older, 'infant');
    s.kill(infantNotYoungest, 'infant');
    expect(s.V.get(m, 'lastBirthTick')).toBe(real);
  });

  it('a youngest child aged 2 or more dying does not shift the spacing (weaned)', () => {
    const s = deathScenario();
    const A = s.household();
    const m = s.person(A, 30, 0);
    const child = s.person(A, 2, 1);
    s.setParents(child, m, 0);
    const real = s.L.get(s.lid(child), 'birthTick') - EPOCH_TICKS;
    s.V.set(m, 'lastBirthTick', real);
    s.kill(child, 'infant');
    expect(s.V.get(m, 'lastBirthTick')).toBe(real);
  });

  it("a husband's death leaves the pregnant widow's unbornFather a valid lineage id", () => {
    const s = deathScenario();
    const A = s.household();
    const w = s.person(A, 25, 0);
    const h = s.person(A, 28, 1);
    s.marry(w, h);
    const fatherLid = s.lid(h);
    s.K.set(w, 'pregnantUntil', TICK + 3000);
    s.K.set(w, 'unbornFather', fatherLid);
    s.kill(h);
    expect(s.K.get(w, 'unbornFather')).toBe(fatherLid);
    expect(s.K.get(w, 'pregnantUntil')).toBe(TICK + 3000);
    expect(s.L.has(fatherLid)).toBe(true);
    expect(s.L.get(fatherLid, 'sex')).toBe(1);
    expect(s.L.get(fatherLid, 'deathTick')).toBe(TICK + EPOCH_TICKS);
    expect(s.P.has(h)).toBe(false);
  });

  it('bereavement hits mood in proportion to the opinion held and social need flat', () => {
    const s = deathScenario();
    const A = s.household();
    const d = s.person(A, 50, 1);
    const w = s.person(A, 45, 0);
    const c = s.person(A, 20, 1);
    const stranger = s.person(A, 30, 0);
    s.marry(d, w);
    s.setParents(c, w, d);
    adjustOpinion(s.PS.columns, idIndex(w), d, 50);
    for (const p of [w, c, stranger]) {
      s.PS.set(p, 'mood', 200);
      s.PS.set(p, 'social', 200);
    }
    const died = s.kill(d);
    const b = s.lifeData.lifecycle.bereavement;
    expect(s.PS.get(w, 'mood')).toBe(200 - Math.floor((50 * b.moodHitPerOpinionPermille) / 1000));
    expect(s.PS.get(w, 'social')).toBe(200 - b.socialHit);
    expect(s.PS.get(c, 'mood')).toBe(200);
    expect(s.PS.get(c, 'social')).toBe(200 - b.socialHit);
    expect(s.PS.get(stranger, 'mood')).toBe(200);
    expect(s.PS.get(stranger, 'social')).toBe(200);
    const ev = s.eventsOf('life.bereaved');
    expect(ev.map((e) => e.actors[0])).toEqual([w, c].sort((x, y) => x - y));
    for (const e of ev) expect(e.causes).toEqual([died]);
  });

  it('rejects a dead or unknown person', () => {
    const s = deathScenario();
    const A = s.household();
    const d = s.person(A, 50, 1);
    s.person(A, 45, 0);
    s.kill(d);
    expect(() => s.kill(d)).toThrow(RangeError);
  });
});

describe('killPerson property', () => {
  it('random death sequences keep members equal to live persons and money conserved', () => {
    let dissolved = 0;
    let fostered = 0;
    fc.assert(
      fc.property(fc.array(fc.nat(), { minLength: 1, maxLength: 40 }), (picks) => {
        const g = genesisTestWorld(7);
        const { world, wt, mt, lt, lifeData } = g;
        const P = world.store(wt.person);
        const HH = world.store(wt.household);
        const L = world.store(lt.lineage);
        const V = world.store(lt.vita);
        const H = world.store(lt.house);
        const inv = world.store(wt.inventory);
        let k = 0;
        HH.forEach((id) => {
          if (k < 16 && !inv.has(id)) inv.add(id, { grain: 3 + k });
          k++;
        });
        const goods0 = sumGoods(world);
        const money0 = sumWallets(world);
        const ncause = lifeData.mortality.causes.length;
        for (const n of picks) {
          const living: EntityId[] = [];
          P.forEach((id) => living.push(id));
          if (living.length === 0) break;
          // Deaths concentrate on the lowest ids (a few households) so estates, orphans and dissolution happen.
          const victim = living[n % Math.min(living.length, 12)]!;
          runInSystem(world, DEATH_ACCESS(lt, wt, mt), 100, (ctx) => {
            killPerson(ctx, lt, wt, mt, lifeData, victim, n % ncause, [] as EventId[]);
          });
          const perHh = new Map<number, number>();
          const perHouse = new Map<number, number>();
          P.forEach((id, i) => {
            const hh = P.columns.household[i]!;
            perHh.set(hh, (perHh.get(hh) ?? 0) + 1);
            const house = (L.columns as unknown as Record<string, Float64Array>).house![
              idIndex(V.get(id, 'lineage'))
            ]!;
            perHouse.set(house, (perHouse.get(house) ?? 0) + 1);
          });
          HH.forEach((id, i) => {
            expect(HH.columns.members[i]).toBe(perHh.get(id) ?? 0);
            expect(HH.columns.members[i]).toBeGreaterThan(0);
          });
          for (const hh of perHh.keys()) expect(HH.has(hh)).toBe(true);
          H.forEach((id, i) => expect(H.columns.members[i]).toBe(perHouse.get(id) ?? 0));
          expect(sumWallets(world)).toBe(money0);
          expect(sumGoods(world)).toEqual(goods0);
          world.assertConsistent();
        }
        dissolved += world.events.since(0).filter((e) => e.type === 'household.dissolved').length;
        fostered += world.events.since(0).filter((e) => e.type === 'life.fostered').length;
      }),
      // Fixed seed: the coverage asserts below (some households dissolve, some orphans move) must not flake.
      { numRuns: 12, seed: 2026 },
    );
    expect(dissolved).toBeGreaterThan(0);
    expect(fostered).toBeGreaterThan(0);
  });
});

/** Per good, the total held in every inventory row (households and towns). */
function sumGoods(world: ReturnType<typeof genesisTestWorld>['world']): Record<string, number> {
  const inv = world.storeList.find((x) => x.name === 'inventory')!;
  const out: Record<string, number> = {};
  for (const good of Object.keys(inv.spec)) {
    let s = 0;
    inv.forEachIndex((i) => {
      s += (inv.columns as unknown as Record<string, Float64Array>)[good]![i]!;
    });
    out[good] = s;
  }
  return out;
}

function sumWallets(world: ReturnType<typeof genesisTestWorld>['world']): number {
  let s = 0;
  const w = world.storeList.find((x) => x.name === 'wallet')!;
  w.forEachIndex((i) => {
    s += (w.columns as unknown as Record<string, Float64Array>).balance![i]!;
  });
  return s;
}
