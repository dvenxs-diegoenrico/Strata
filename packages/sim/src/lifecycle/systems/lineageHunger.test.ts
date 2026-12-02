import { describe, expect, it } from 'vitest';
import type { EntityId } from '../../kernel/entity/entityId';
import { YEAR_TICKS } from '../lineage';
import { deathScenario } from '../scenario.testkit';
import { lineageHungerSystem } from './lineageHunger';
import { runSystem } from './runSystem.testkit';
import { parseWorldData } from '../../world/dataSchemas';
import { goodsFixture, namesFixture, terrainFixture, worldFixture } from '../../world/fixtures';

const hungerParams = parseWorldData(goodsFixture, terrainFixture, worldFixture, namesFixture).world;
const T = 10 * YEAR_TICKS; // day number multiple of 336: rank offset 0

function setup() {
  const s = deathScenario();
  const sys = lineageHungerSystem(s.lt, s.wt, s.mt, s.lifeData, hungerParams);
  const hh = s.household();
  for (let i = 0; i < 6; i++) s.household(); // spare people for the dump
  const adults = [s.person(hh, 35, 1), s.person(hh, 33, 0)];
  const unfed = (id: EntityId = hh): void => {
    s.HH.set(id, 'fed', 0);
  };
  return { s, sys, hh, adults, unfed };
}

describe('lineageHungerSystem', () => {
  it('fed people recover hunger, unfed gain it and the first unfed day emits person.hungry', () => {
    const { s, sys, hh, adults } = setup();
    const [a, b] = adults as [EntityId, EntityId];
    s.P.set(a, 'hunger', 20);
    s.HH.set(hh, 'fed', 2000); // two adult rations (permille)
    runSystem(s.world, sys, T);
    expect(s.P.get(a, 'hunger')).toBe(15);
    s.HH.set(hh, 'fed', 0);
    s.P.set(b, 'hunger', 0);
    runSystem(s.world, sys, T + 24);
    expect(s.P.get(b, 'hunger')).toBe(hungerParams.hunger.perDayUnfed);
    expect(s.eventsOf('person.hungry').some((e) => e.actors.includes(b))).toBe(true);
  });

  it('starvation kills via killPerson and writes a lineage cause of famine', () => {
    const { s, sys, hh, adults, unfed } = setup();
    const [a] = adults as [EntityId, EntityId];
    const lid = s.lid(a);
    unfed(hh);
    s.P.set(a, 'hunger', 0);
    runSystem(s.world, sys, T - 24); // first unfed day: person.hungry
    s.P.set(a, 'hunger', hungerParams.hunger.starveAt - 1);
    const starvedBefore = s.world.resource(s.wt.economy).get('starved');
    runSystem(s.world, sys, T);
    expect(s.P.has(a)).toBe(false);
    expect(s.L.get(lid, 'cause')).toBe(s.causeIndex('famine') + 1);
    const tally = s.world.resource(s.lt.lifeTally);
    expect(tally.get('died_famine')).toBe(1);
    expect(s.world.resource(s.wt.economy).get('starved')).toBe(starvedBefore + 1);
    const died = s.eventsOf('person.died').find((e) => e.actors.includes(a));
    expect(died).toBeDefined();
    const starved = s.eventsOf('person.starved').find((e) => e.actors.includes(a));
    expect(starved).toBeDefined();
    expect(died?.causes).toContain(starved?.id);
    expect(starved?.causes.length).toBeGreaterThan(0);
  });

  it('infants and the very old starve before prime adults at the same hunger level', () => {
    const { s, sys, hh, unfed } = setup();
    const infant = s.person(hh, 1, 0);
    const child = s.person(hh, 8, 0);
    const prime = s.person(hh, 35, 0);
    const old = s.person(hh, 70, 0);
    unfed(hh);
    // 6 below the line: infant (+6) and twilight (+6) cross it in one unfed day, a prime adult or child (+5) does not.
    const level = hungerParams.hunger.starveAt - 6;
    for (const p of [infant, child, prime, old]) s.P.set(p, 'hunger', level);
    runSystem(s.world, sys, T);
    expect(s.P.has(prime)).toBe(true);
    expect(s.P.has(infant)).toBe(false);
    expect(s.P.has(old)).toBe(false);
    // a child (scale 1000) gains like a prime adult: calibration showed child starvation emptied the world
    expect(s.P.has(child)).toBe(true);
  });

  it('hunger gain per unfed day is scaled by stage from the mortality hunger data', () => {
    const { s, sys, hh, unfed } = setup();
    const infant = s.person(hh, 1, 0);
    const child = s.person(hh, 8, 0);
    const prime = s.person(hh, 35, 0);
    unfed(hh);
    for (const p of [infant, child, prime]) s.P.set(p, 'hunger', 10);
    runSystem(s.world, sys, T);
    const base = hungerParams.hunger.perDayUnfed;
    const gain = (p: EntityId) => s.P.get(p, 'hunger') - 10;
    expect(gain(prime)).toBe(base);
    expect(gain(infant)).toBeGreaterThan(gain(child));
    expect(gain(child)).toBe(gain(prime));
  });

  it('a lone starving person dissolves the household and the estate is swept, conserving money', () => {
    const { s, sys } = setup();
    const lone = s.household();
    const p = s.person(lone, 40, 0);
    s.fund(lone, 500);
    s.HH.set(lone, 'fed', 0);
    s.P.set(p, 'hunger', hungerParams.hunger.starveAt - 1);
    runSystem(s.world, sys, T);
    expect(s.HH.has(lone)).toBe(false);
    s.world.assertConsistent();
  });

  it('rotates who goes unfed with the day like M3', () => {
    const { s, sys, hh, adults } = setup();
    const [a, b] = adults as [EntityId, EntityId];
    s.HH.set(hh, 'fed', 1000); // one adult ration
    s.P.set(a, 'hunger', 50);
    s.P.set(b, 'hunger', 50);
    runSystem(s.world, sys, T);
    const first = [s.P.get(a, 'hunger'), s.P.get(b, 'hunger')].sort((x, y) => x - y);
    expect(first).toEqual([45, 55]);
  });

  it('person.hungry fires only on the first unfed day', () => {
    const { s, sys, hh, adults } = setup();
    const [a] = adults as [EntityId, EntityId];
    s.HH.set(hh, 'fed', 0);
    s.P.set(a, 'hunger', 0);
    for (let d = 0; d < 3; d++) runSystem(s.world, sys, T + d * 24);
    expect(s.eventsOf('person.hungry').filter((e) => e.actors.includes(a))).toHaveLength(1);
  });

  it('exact hunger gain per stage comes from the stageScalePermille data', () => {
    const { s, sys, hh } = setup();
    const base = hungerParams.hunger.perDayUnfed;
    const scale = s.lifeData.mortality.modifiers.hunger.stageScalePermille;
    const ages: [keyof typeof scale, number][] = [
      ['infant', 1],
      ['child', 8],
      ['youth', 15],
      ['young', 25],
      ['prime', 35],
      ['elder', 55],
      ['twilight', 70],
    ];
    const ps = ages.map(([, a]) => s.person(hh, a, 0));
    s.HH.set(hh, 'fed', 0);
    for (const p of ps) s.P.set(p, 'hunger', 10);
    runSystem(s.world, sys, T);
    ages.forEach(([stage], i) => {
      expect(s.P.get(ps[i]!, 'hunger') - 10).toBe(Math.floor((base * scale[stage]) / 1000));
    });
    // data: infant 1200 -> 6, child 1000 -> 5, elder 1000 -> 5, twilight 1200 -> 6 (perDayUnfed 5, floored)
    expect(s.P.get(ps[0]!, 'hunger') - 10).toBe(6);
    expect(s.P.get(ps[1]!, 'hunger') - 10).toBe(5);
    expect(s.P.get(ps[5]!, 'hunger') - 10).toBe(5);
    expect(s.P.get(ps[6]!, 'hunger') - 10).toBe(6);
  });

  it('a lone starving person: the whole estate goes to the treasury, none to anyone else', () => {
    const { s, sys } = setup();
    const lone = s.household();
    const p = s.person(lone, 40, 0);
    s.fund(lone, 500);
    s.HH.set(lone, 'fed', 0);
    s.P.set(p, 'hunger', 0);
    runSystem(s.world, sys, T - 24);
    s.P.set(p, 'hunger', hungerParams.hunger.starveAt - 1);
    const econ = s.world.resource(s.wt.economy);
    const treasury = econ.get('treasury') as EntityId;
    const before = s.ledger.balance(treasury);
    const total = (): number => {
      let sum = 0;
      s.HH.forEach((id) => (sum += s.ledger.balance(id)));
      return sum;
    };
    const hhBefore = total();
    runSystem(s.world, sys, T);
    expect(s.ledger.balance(treasury)).toBe(before + 500);
    expect(total()).toBe(hhBefore - 500);
    const dissolved = s.eventsOf('household.dissolved');
    expect(dissolved.some((e) => e.payload.estate === 500)).toBe(true);
  });

  it('every member of a household starving in the same tick dies; household dissolves, orphans-free', () => {
    const { s, sys } = setup();
    const doomed = s.household();
    const ms = [s.person(doomed, 40, 1), s.person(doomed, 38, 0), s.person(doomed, 10, 0)];
    s.fund(doomed, 90);
    s.HH.set(doomed, 'fed', 0);
    for (const m of ms) s.P.set(m, 'hunger', 0);
    runSystem(s.world, sys, T - 24);
    for (const m of ms) s.P.set(m, 'hunger', hungerParams.hunger.starveAt - 1);
    runSystem(s.world, sys, T);
    for (const m of ms) expect(s.P.has(m)).toBe(false);
    expect(s.HH.has(doomed)).toBe(false);
    expect(s.world.resource(s.lt.lifeTally).get('died_famine')).toBe(3);
    expect(s.eventsOf('person.starved')).toHaveLength(3);
    s.world.assertConsistent();
  });

  it('fed is ration permille: an adult, a child and an infant (1000 + 600 + 300) are all fed by 1900', () => {
    const { s, sys, hh, adults } = setup();
    const child = s.person(hh, 8, 0);
    const infant = s.person(hh, 2, 0);
    const all = [...adults, child, infant];
    for (const p of all) s.P.set(p, 'hunger', 10);
    s.HH.set(hh, 'fed', 2900);
    runSystem(s.world, sys, T);
    for (const p of all) expect(s.P.get(p, 'hunger')).toBe(5);
  });

  it('what is left after the adult rations feeds a small child: 1300 feeds one adult and the infant', () => {
    for (const day of [0, 1, 2]) {
      const { s, sys, hh, adults } = setup();
      const [a, b] = adults as [EntityId, EntityId];
      const infant = s.person(hh, 2, 0);
      for (const p of [a, b, infant]) s.P.set(p, 'hunger', 10);
      s.HH.set(hh, 'fed', 1300);
      runSystem(s.world, sys, T + day * 24);
      expect(s.P.get(infant, 'hunger')).toBe(5);
      const adultsAfter = [s.P.get(a, 'hunger'), s.P.get(b, 'hunger')].sort((x, y) => x - y);
      expect(adultsAfter).toEqual([5, 15]);
    }
  });

  it('a ration short of a whole adult feeds no adult', () => {
    const { s, sys, hh, adults } = setup();
    for (const p of adults) s.P.set(p, 'hunger', 10);
    s.HH.set(hh, 'fed', 999);
    runSystem(s.world, sys, T);
    for (const p of adults) expect(s.P.get(p, 'hunger')).toBe(15);
  });
});
