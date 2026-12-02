import { describe, expect, it } from 'vitest';
import type { EntityId } from '../../kernel/entity/entityId';
import type { GameEvent } from '../../kernel/events/event';
import type { LifeData } from '../lifeData';
import type { Builder } from '../testWorld';
import { runDays, testLifeData, testTokens } from '../testWorld';
import { birthsSystem } from './births';

type Childbirth = LifeData['mortality']['childbirth'];

/** Tokens whose childbirth data is patched (twins off so every delivery is one child). */
function tokensWith(cb: Partial<Childbirth>) {
  const base = testLifeData();
  return testTokens(
    testLifeData({
      lifecycle: { ...base.lifecycle, twinsPermille: 0 },
      mortality: { ...base.mortality, childbirth: { ...base.mortality.childbirth, ...cb } },
    }),
  );
}

/** One married couple per entry, the wife due tomorrow; `prev[k]` earlier children of wife k (distinct ages). */
function dueWives(t: ReturnType<typeof testTokens>, prev: readonly number[], wives: EntityId[]) {
  return (b: Builder) => {
    for (const n of prev) {
      const hh = b.household(100);
      const w = b.person(hh, 30, { sex: 0 });
      const h = b.person(hh, 32, { sex: 1 });
      b.marry(w, h);
      for (let k = 0; k < n; k++) b.person(hh, 2 + 2 * k, { mother: w, father: h });
      b.world.store(t.kin).set(w, 'pregnantUntil', 24);
      b.world.store(t.kin).set(w, 'unbornFather', b.linOf(h));
      wives.push(w);
    }
  };
}

const ofType = (evs: readonly GameEvent[], type: string) => evs.filter((e) => e.type === type);

describe('birthsSystem: risks at birth', () => {
  it('a newborn can die at birth: cause infant, through killPerson, caused by its birth event', () => {
    const t = tokensWith({ infantPerBirthPermille: 1000, ageBands: zeroBands() });
    const wives: EntityId[] = [];
    const sim = runDays(t, dueWives(t, [0, 1], wives), [birthsSystem(t)], 2, { verify: true });
    const evs = sim.world.events.since(0);
    const births = ofType(evs, 'life.birth');
    const deaths = ofType(evs, 'person.died');
    expect(births.length).toBe(2);
    expect(deaths.length).toBe(2);
    const lin = sim.world.store(t.lineage);
    const infant = t.tables.causeIndex.get('infant')!;
    for (const b of births) {
      const d = deaths.find((e) => e.payload.lineage === b.payload.lineage)!;
      expect(d.payload.causeId).toBe('infant');
      expect(d.causes).toEqual([b.id]);
      expect(lin.get(b.payload.lineage as EntityId, 'cause')).toBe(infant + 1);
      expect(lin.get(b.payload.lineage as EntityId, 'deathTick')).toBe(
        lin.get(b.payload.lineage as EntityId, 'birthTick'),
      );
    }
    sim.world.assertConsistent();
  });

  it('no newborn dies at birth when the risk is 0', () => {
    const t = tokensWith({ infantPerBirthPermille: 0, ageBands: zeroBands() });
    const sim = runDays(t, dueWives(t, [0, 0, 0], []), [birthsSystem(t)], 2);
    expect(ofType(sim.world.events.since(0), 'person.died').length).toBe(0);
  });

  it('a child whose mother dies in childbirth faces the motherless risk, caused by both events', () => {
    const certain = zeroBands(1000);
    const lost = tokensWith({
      ageBands: certain,
      parityFactorPermille: [1000, 1000, 1000],
      infantPerBirthPermille: 0,
      infantMotherLostPermille: 1000,
    });
    const sim = runDays(lost, dueWives(lost, [0], []), [birthsSystem(lost)], 2, { verify: true });
    const evs = sim.world.events.since(0);
    const birth = ofType(evs, 'life.birth')[0]!;
    const deaths = ofType(evs, 'person.died');
    expect(deaths.map((d) => d.payload.causeId)).toEqual(['childbirth', 'infant']);
    expect(deaths[0]!.causes).toEqual([birth.id]);
    expect(deaths[1]!.causes).toEqual([birth.id, deaths[0]!.id]);
    sim.world.assertConsistent();

    const kept = tokensWith({
      ageBands: certain,
      parityFactorPermille: [1000, 1000, 1000],
      infantPerBirthPermille: 1000,
      infantMotherLostPermille: 0,
    });
    const s2 = runDays(kept, dueWives(kept, [0], []), [birthsSystem(kept)], 2);
    expect(ofType(s2.world.events.since(0), 'person.died').map((d) => d.payload.causeId)).toEqual([
      'childbirth',
    ]);
  });

  it('parity factors apply by previous deliveries: first, second to third, fourth and later', () => {
    const died = (parity: [number, number, number]): number[] => {
      const t = tokensWith({
        ageBands: zeroBands(1000),
        parityFactorPermille: parity,
        infantPerBirthPermille: 0,
      });
      const wives: EntityId[] = [];
      const sim = runDays(t, dueWives(t, [0, 1, 2, 3, 5], wives), [birthsSystem(t)], 2);
      const persons = sim.world.store(t.person);
      return wives.map((w) => (persons.has(w) ? 0 : 1));
    };
    expect(died([1000, 0, 0])).toEqual([1, 0, 0, 0, 0]);
    expect(died([0, 1000, 0])).toEqual([0, 1, 1, 0, 0]);
    expect(died([0, 0, 1000])).toEqual([0, 0, 0, 1, 1]);
  });
});

/** The childbirth age bands with every band at `perBirth` permille. */
function zeroBands(perBirth = 0): Childbirth['ageBands'] {
  return testLifeData().mortality.childbirth.ageBands.map((b) => ({
    ...b,
    perBirthPermille: perBirth,
  }));
}
