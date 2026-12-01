import type { EntityId } from '../kernel/entity/entityId';
import type { EventId } from '../kernel/events/event';
import { ledgerOfWorld } from '../kernel/ledger/ledger';
import type { LifecycleData } from './dataSchemas';
import { DEATH_ACCESS, killPerson } from './death';
import type { DeathData } from './death';
import { EPOCH_TICKS, YEAR_TICKS } from './lineage';
import { genesisTestWorld, runInSystem } from './testWorld';

function must<T>(v: T | undefined): T {
  if (v === undefined) throw new RangeError('scenario: ran out of people or households');
  return v;
}

/** Test tick: year 10 of the simulation. */
export const TICK = 10 * YEAR_TICKS;

/**
 * A genesis test world turned into a blank slate for death/estate scenarios: every parent link and spouse
 * tie is cleared, so tests wire exactly the family they need. `hs[0]` is a dump household for unused people.
 */
export function deathScenario(patch?: (d: LifecycleData) => LifecycleData) {
  const g = genesisTestWorld(42, patch);
  const { world, wt, mt, lt } = g;
  const P = world.store(wt.person);
  const V = world.store(lt.vita);
  const L = world.store(lt.lineage);
  const K = world.store(lt.kin);
  const HH = world.store(wt.household);
  const PS = world.store(mt.psyche);
  const ledger = ledgerOfWorld(world);
  L.forEach((id) => {
    L.set(id, 'mother', 0);
    L.set(id, 'father', 0);
  });
  K.forEachIndex((i) => {
    K.columns.spouse[i] = 0;
  });
  const hs: EntityId[] = [];
  HH.forEach((id) => hs.push(id));
  const dump = must(hs[0]);
  const lid = (p: EntityId): EntityId => V.get(p, 'lineage') as EntityId;
  const hhOf = (p: EntityId): EntityId => P.get(p, 'household') as EntityId;
  const moveTo = (p: EntityId, hh: EntityId): void => {
    const old = hhOf(p);
    HH.set(old, 'members', HH.get(old, 'members') - 1);
    HH.set(hh, 'members', HH.get(hh, 'members') + 1);
    P.set(p, 'household', hh);
  };
  const membersOf = (hh: EntityId): EntityId[] => {
    const out: EntityId[] = [];
    P.forEach((id, i) => {
      if (P.columns.household[i] === hh) out.push(id);
    });
    return out;
  };
  /** Empties household `hh` into the dump and returns it. */
  const clear = (hh: EntityId): EntityId => {
    for (const p of membersOf(hh)) moveTo(p, dump);
    return hh;
  };
  let nextHh = 1;
  /** A fresh, emptied household (distinct each call). */
  const household = (): EntityId => clear(must(hs[nextHh++]));
  /** A person taken from the dump, moved into `hh` with the given age. */
  const person = (hh: EntityId, age: number, sex = 0): EntityId => {
    const p = must(membersOf(dump)[0]);
    moveTo(p, hh);
    setAge(p, age);
    L.set(lid(p), 'sex', sex);
    return p;
  };
  const setAge = (p: EntityId, years: number): void =>
    L.set(lid(p), 'birthTick', TICK + EPOCH_TICKS - years * YEAR_TICKS - 100);
  const setParents = (child: EntityId, mother: EntityId | 0, father: EntityId | 0): void => {
    L.set(lid(child), 'mother', mother === 0 ? 0 : lid(mother));
    L.set(lid(child), 'father', father === 0 ? 0 : lid(father));
  };
  const marry = (a: EntityId, b: EntityId): void => {
    K.set(a, 'spouse', b);
    K.set(b, 'spouse', a);
  };
  /** Sets a household wallet to exactly `amount` (old balance swept to the treasury, then minted). */
  const fund = (hh: EntityId, amount: number): void => {
    const treasury = world.resource(wt.economy).get('treasury') as EntityId;
    ledger.sweep(hh, treasury);
    if (amount > 0) ledger.mint(hh, amount);
  };
  const causeIndex = (id: string): number =>
    g.lifeData.mortality.causes.findIndex((c) => c.id === id);
  const kill = (
    p: EntityId,
    cause = 'old_age',
    causes: readonly EventId[] = [],
    d: DeathData = g.lifeData,
  ): EventId => {
    let ev = 0 as EventId;
    runInSystem(world, DEATH_ACCESS(lt, wt, mt), TICK, (ctx) => {
      ev = killPerson(ctx, lt, wt, mt, d, p, causeIndex(cause), causes);
    });
    return ev;
  };
  const eventsOf = (type: string) => world.events.since(0).filter((e) => e.type === type);
  return {
    ...g,
    P,
    V,
    L,
    K,
    HH,
    PS,
    ledger,
    hs,
    dump,
    lid,
    hhOf,
    moveTo,
    membersOf,
    household,
    person,
    setAge,
    setParents,
    marry,
    fund,
    causeIndex,
    kill,
    eventsOf,
  };
}
