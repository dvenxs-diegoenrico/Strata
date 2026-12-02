import { describe, expect, it } from 'vitest';
import type { EntityId } from '../../kernel/entity/entityId';
import { ledgerOfWorld } from '../../kernel/ledger/ledger';
import type { World } from '../../kernel/world/world';
import { killPerson } from '../death';
import type { System, SystemContext } from '../../kernel/pipeline/system';
import type { Builder } from '../testWorld';
import { lineageSchema, runDays, runOnce, testTokens } from '../testWorld';
import { housesYearlySystem } from './housesYearly';

const t = testTokens();
const YEAR_DAYS = 336;

/** A yearly probe with full access (runs before the houses at each year start), then the houses system. */
function withProbe(fn: (ctx: SystemContext) => void): System[] {
  const schema = lineageSchema(t);
  const probe: System = {
    name: 'test.probe',
    cadence: 'year',
    reads: [...schema.stores, ...schema.resources, ...schema.grids],
    writes: [...schema.stores, ...schema.resources],
    streams: [],
    mayChangeEntities: true,
    run: fn,
  };
  return [probe, housesYearlySystem(t)];
}

/** A house entity named after surname `name` (no members yet: the builder's persons are counted by the system). */
function house(b: Builder, name: number): EntityId {
  const h = b.world.spawn();
  b.world.store(t.house).add(h, { name, members: 0, peakMembers: 0 });
  return h;
}

function houseEvents(w: World) {
  return w.events.since(0).filter((e) => e.type === 'life.houseExtinct');
}

describe('housesYearlySystem', () => {
  it('an extinct house stays in the archive, is flagged once and cites the last death', () => {
    let h = 0 as EntityId;
    let last = 0 as EntityId;
    let lastLin = 0 as EntityId;
    const accident = t.tables.causeIndex.get('accident')!;
    const sim = runDays(
      t,
      (b) => {
        h = house(b, 3);
        last = b.person(b.household(10), 40, { sex: 1, house: h });
        lastLin = b.linOf(last);
      },
      withProbe((ctx) => {
        if (ctx.tick === 0) killPerson(ctx, t, t, t, t.life, last, accident, []);
      }),
      YEAR_DAYS * 2 + 1,
    );
    const houses = sim.world.store(t.house);
    expect(houses.has(h)).toBe(true); // archive: never despawned
    expect(houses.get(h, 'status')).toBe(1);
    expect(houses.get(h, 'extinctTick')).toBe(0);
    expect(houses.get(h, 'members')).toBe(0);
    const ended = houseEvents(sim.world);
    expect(ended.length).toBe(1); // three yearly runs, one event
    const died = sim.world.events.since(0).find((e) => e.type === 'person.died')!;
    expect(ended[0]!.causes).toEqual([died.id]);
    expect(houses.get(h, 'lastDeath')).toBe(died.id);
    expect(houses.get(h, 'lastMember')).toBe(lastLin);
    const name = t.life.surnames[3]!;
    expect(ended[0]!.label).toBe(
      `the House of ${name} ended with the death of #${lastLin} (accident, aged 40)`,
    );
    expect(sim.world.resource(t.lifeTally).get('extinctHouses')).toBe(1);
    sim.world.assertConsistent();
  });

  it('members equals living persons by house; peak keeps the maximum', () => {
    const hs: EntityId[] = [];
    let doomed = 0 as EntityId;
    const sim = runDays(
      t,
      (b) => {
        hs.push(house(b, 1), house(b, 2));
        const hh = b.household(0);
        for (let k = 0; k < 3; k++) b.person(hh, 20 + k, { house: hs[0]! });
        doomed = b.person(hh, 30, { house: hs[0]! });
        b.person(b.household(0), 25, { house: hs[1]! });
        b.person(b.household(0), 25); // no house
      },
      withProbe((ctx) => {
        if (ctx.tick === YEAR_DAYS * 24)
          killPerson(ctx, t, t, t, t.life, doomed, t.tables.causeIndex.get('accident')!, []);
      }),
      1,
    );
    const houses = sim.world.store(t.house);
    expect([houses.get(hs[0]!, 'members'), houses.get(hs[1]!, 'members')]).toEqual([4, 1]);
    sim.advanceDays(YEAR_DAYS); // the probe kills one member at the start of year 2, then the houses run
    expect([houses.get(hs[0]!, 'members'), houses.get(hs[1]!, 'members')]).toEqual([3, 1]);
    expect(houses.get(hs[0]!, 'peakMembers')).toBe(4);
    expect(houseEvents(sim.world).length).toBe(0);
  });

  it('wealth splits each household purse by housed members, so house wealth sums exactly to the ledger', () => {
    const hs: EntityId[] = [];
    const homes: EntityId[] = [];
    const sim = runOnce(
      t,
      (b) => {
        hs.push(house(b, 1), house(b, 2));
        // a couple of two houses with a child of the father's house: 1000 by members 2:1 -> 666 + 333,
        // remainder 1 to the house with more members here (h0)
        const shared = b.household(1000);
        const dad = b.person(shared, 30, { sex: 1, house: hs[0]! });
        const mum = b.person(shared, 28, { sex: 0, house: hs[1]! });
        b.marry(dad, mum);
        b.person(shared, 3, { house: hs[0]!, mother: mum, father: dad });
        const solo = b.household(500); // one member of h1
        b.person(solo, 50, { house: hs[1]! });
        const mixed = b.household(301); // a housed member and a lodger without a house: all to h0
        b.person(mixed, 40, { house: hs[0]! });
        b.person(mixed, 40);
        const nobody = b.household(77); // no housed member: belongs to no house
        b.person(nobody, 33);
        homes.push(shared, solo, mixed, nobody);
      },
      () => undefined,
      [housesYearlySystem(t)],
    );
    const houses = sim.world.store(t.house);
    expect(houses.get(hs[0]!, 'wealth')).toBe(667 + 301);
    expect(houses.get(hs[1]!, 'wealth')).toBe(333 + 500);
    const ledger = ledgerOfWorld(sim.world);
    const housed = homes.slice(0, 3).reduce((s, hh) => s + ledger.balance(hh), 0);
    expect(houses.get(hs[0]!, 'wealth') + houses.get(hs[1]!, 'wealth')).toBe(housed);
    sim.world.assertConsistent();
  });
});
