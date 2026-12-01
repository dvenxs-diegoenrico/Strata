import fc from 'fast-check';
import { describe, expect, it } from 'vitest';
import type { EntityId } from '../kernel/entity/entityId';
import { ledgerOfWorld } from '../kernel/ledger/ledger';
import type { Builder } from './testWorld';
import { killPerson } from './death';
import { runOnce, testLifeData, testTokens } from './testWorld';

const t = testTokens();
const famine = t.tables.causeIndex.get('famine')!;

interface Ids {
  [k: string]: EntityId;
}

/** Builds with `setup`, then kills `victims(ids)` in order inside a system tick. */
function scenario(
  setup: (b: Builder, ids: Ids) => void,
  victims: (ids: Ids) => EntityId[],
  tokens = t,
) {
  const ids: Ids = {};
  const sim = runOnce(
    tokens,
    (b) => setup(b, ids),
    (ctx) => {
      for (const v of victims(ids)) killPerson(ctx, tokens, v, famine, []);
    },
  );
  return { sim, ids, w: sim.world };
}

describe('killPerson', () => {
  it('closes the lineage record and tallies the cause', () => {
    const { w, ids } = scenario(
      (b, ids) => {
        const hh = b.household(100);
        ids.a = b.person(hh, 40);
        ids.b = b.person(hh, 38);
        ids.linA = b.linOf(ids.a);
      },
      (ids) => [ids.a!],
    );
    expect(w.store(t.lineage).get(ids.linA!, 'cause')).toBe(famine + 1);
    expect(w.store(t.lineage).get(ids.linA!, 'deathTick')).toBe(0);
    expect(w.store(t.person).has(ids.a!)).toBe(false);
    expect(w.resource(t.lifeTally).get('died_famine')).toBe(1);
    expect(w.events.since(0).some((e) => e.type === 'person.died')).toBe(true);
  });

  it('widows the spouse and grieves by the opinion held', () => {
    const { w, ids } = scenario(
      (b, ids) => {
        const hh = b.household(100);
        ids.a = b.person(hh, 40, { sex: 1 });
        ids.b = b.person(hh, 38);
        b.marry(ids.a, ids.b);
        const psyche = b.world.store(t.psyche);
        psyche.set(ids.b, 'ow0', ids.a);
        psyche.set(ids.b, 'ov0', 80);
      },
      (ids) => [ids.a!],
    );
    expect(w.store(t.kin).get(ids.b!, 'spouse')).toBe(0);
    const lb = t.life.lifecycle.bereavement;
    expect(w.store(t.psyche).get(ids.b!, 'mood')).toBe(
      200 - Math.floor((80 * lb.moodHitPerOpinionPermille) / 1000),
    );
    expect(w.store(t.psyche).get(ids.b!, 'ow0')).toBe(0);
    expect(w.resource(t.lifeTally).get('widowed')).toBe(1);
  });

  it('conserves money and splits equally between two heir households, remainder to the eldest', () => {
    const { w, ids } = scenario(
      (b, ids) => {
        const home = b.household(101, { grain: 7 });
        ids.home = home;
        ids.old = b.person(home, 70);
        const h1 = b.household(0);
        const h2 = b.household(0);
        ids.h1 = h1;
        ids.h2 = h2;
        ids.elder = b.person(h1, 45, { mother: ids.old });
        ids.younger = b.person(h2, 40, { mother: ids.old });
      },
      (ids) => [ids.old!],
    );
    const ledger = ledgerOfWorld(w);
    expect(ledger.balance(ids.h1!)).toBe(51);
    expect(ledger.balance(ids.h2!)).toBe(50);
    expect(w.store(t.inventory).get(ids.h1!, 'grain')).toBe(4);
    expect(w.store(t.inventory).get(ids.h2!, 'grain')).toBe(3);
    expect(w.store(t.household).has(ids.home!)).toBe(false);
    ledger.assertConserved();
    w.assertConsistent();
  });

  it('primogeniture gives all to the eldest child', () => {
    const lc = testLifeData().lifecycle;
    const tp = testTokens(
      testLifeData({ lifecycle: { ...lc, estate: { ...lc.estate, rule: 'primogeniture' } } }),
    );
    const { w, ids } = scenario(
      (b, ids) => {
        const home = b.household(90);
        ids.old = b.person(home, 70);
        ids.h1 = b.household(0);
        ids.h2 = b.household(0);
        b.person(ids.h2, 40, { mother: ids.old });
        b.person(ids.h1, 45, { mother: ids.old });
      },
      (ids) => [ids.old!],
      tp,
    );
    expect(ledgerOfWorld(w).balance(ids.h1!)).toBe(90);
    expect(ledgerOfWorld(w).balance(ids.h2!)).toBe(0);
  });

  it('orphans move to a grandparent household with the estate', () => {
    const { w, ids } = scenario(
      (b, ids) => {
        const gh = b.household(5);
        ids.gh = gh;
        ids.gran = b.person(gh, 60);
        const home = b.household(40);
        ids.mum = b.person(home, 25, { mother: ids.gran });
        ids.kid1 = b.person(home, 6, { mother: ids.mum });
        ids.kid2 = b.person(home, 3, { mother: ids.mum });
      },
      (ids) => [ids.mum!],
    );
    expect(w.store(t.person).get(ids.kid1!, 'household')).toBe(ids.gh);
    expect(w.store(t.person).get(ids.kid2!, 'household')).toBe(ids.gh);
    expect(w.store(t.household).get(ids.gh!, 'members')).toBe(3);
    expect(ledgerOfWorld(w).balance(ids.gh!)).toBe(45);
    expect(w.resource(t.lifeTally).get('orphaned')).toBe(2);
    w.assertConsistent();
  });

  it('orphans with no kin go to the smallest household in town', () => {
    const { w, ids } = scenario(
      (b, ids) => {
        const big = b.household(0);
        b.person(big, 30);
        b.person(big, 30);
        ids.small = b.household(0);
        b.person(ids.small, 30);
        const home = b.household(10);
        ids.mum = b.person(home, 25);
        ids.kid = b.person(home, 2, { mother: ids.mum });
      },
      (ids) => [ids.mum!],
    );
    expect(w.store(t.person).get(ids.kid!, 'household')).toBe(ids.small);
    expect(ledgerOfWorld(w).balance(ids.small!)).toBe(10);
  });

  it('orphans in the only household of town keep it and its purse', () => {
    const { w, ids } = scenario(
      (b, ids) => {
        ids.home = b.household(10);
        ids.mum = b.person(ids.home, 25);
        ids.kid = b.person(ids.home, 2, { mother: ids.mum });
      },
      (ids) => [ids.mum!],
    );
    expect(w.store(t.household).get(ids.home!, 'members')).toBe(1);
    expect(ledgerOfWorld(w).balance(ids.home!)).toBe(10);
    w.assertConsistent();
  });

  it('a lone person dying sweeps the household into the treasury', () => {
    let treasury = 0 as EntityId;
    const { w, ids } = scenario(
      (b, ids) => {
        treasury = b.treasury;
        ids.home = b.household(33);
        ids.a = b.person(ids.home, 50);
      },
      (ids) => [ids.a!],
    );
    expect(ledgerOfWorld(w).balance(treasury)).toBe(33);
    expect(w.store(t.household).has(ids.home!)).toBe(false);
  });

  it('a pregnant mother dying logs the lost pregnancy', () => {
    const { w } = scenario(
      (b, ids) => {
        const hh = b.household(0);
        ids.m = b.person(hh, 25);
        b.person(hh, 27);
        b.world.store(t.kin).set(ids.m, 'pregnantUntil', 5000);
      },
      (ids) => [ids.m!],
    );
    expect(w.events.since(0).some((e) => e.type === 'life.birth' && e.payload.lost === true)).toBe(
      true,
    );
  });

  it('random death sequences keep members equal to the living and conserve money (property)', () => {
    fc.assert(
      fc.property(
        fc.array(fc.integer({ min: 0, max: 80 }), { minLength: 2, maxLength: 12 }),
        fc.array(fc.nat(), { maxLength: 12 }),
        (ages, picks) => {
          const { w } = scenario(
            (b, ids) => {
              let hh = b.household(97);
              let prev: EntityId | undefined;
              ages.forEach((a, k) => {
                if (k % 3 === 0) hh = b.household(13 * k);
                const p = b.person(hh, a, prev === undefined ? {} : { mother: prev });
                ids[`p${k}`] = p;
                if (a > 30) prev = p;
              });
            },
            (ids) => {
              const all = Object.values(ids);
              const out = new Set<EntityId>();
              for (const k of picks) out.add(all[k % all.length]!);
              return [...out];
            },
          );
          const persons = w.store(t.person);
          const count = new Map<number, number>();
          persons.forEach((_, i) => {
            const hh = persons.columns.household[i]!;
            count.set(hh, (count.get(hh) ?? 0) + 1);
          });
          const hhs = w.store(t.household);
          hhs.forEach((id, i) => expect(hhs.columns.members[i]).toBe(count.get(id) ?? 0));
          for (const hh of count.keys()) expect(hhs.has(hh)).toBe(true);
          w.assertConsistent();
        },
      ),
      { numRuns: 60 },
    );
  });
});
