import { describe, expect, it } from 'vitest';
import type { EntityId } from '../../kernel/entity/entityId';
import { YEAR_TICKS } from '../lineage';
import { deathScenario } from '../scenario.testkit';
import { lineageHungerSystem } from './lineageHunger';
import { runSystem } from './runSystem.testkit';
import { worldFixture } from '../../world/fixtures';
import { parseWorldData } from '../../world/dataSchemas';
import { goodsFixture, namesFixture, terrainFixture } from '../../world/fixtures';

const hungerParams = parseWorldData(goodsFixture, terrainFixture, worldFixture, namesFixture).world;
const T = 10 * YEAR_TICKS; // day number multiple of 336: rank offset 0

function setup() {
  const s = deathScenario();
  const sys = lineageHungerSystem(s.lt, s.wt, s.mt, s.lifeData, hungerParams);
  const hh = s.household();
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
    s.HH.set(hh, 'fed', 2);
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
    const level = hungerParams.hunger.starveAt - 8;
    for (const p of [infant, child, prime, old]) s.P.set(p, 'hunger', level);
    runSystem(s.world, sys, T);
    expect(s.P.has(prime)).toBe(true);
    expect(s.P.has(infant)).toBe(false);
    expect(s.P.has(old)).toBe(false);
    expect(s.P.has(child)).toBe(false);
    // order of vulnerability: infant gains most per unfed day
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
    expect(gain(child)).toBeGreaterThan(gain(prime));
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
    s.HH.set(hh, 'fed', 1);
    s.P.set(a, 'hunger', 50);
    s.P.set(b, 'hunger', 50);
    runSystem(s.world, sys, T);
    const first = [s.P.get(a, 'hunger'), s.P.get(b, 'hunger')].sort((x, y) => x - y);
    expect(first).toEqual([45, 55]);
  });
});
