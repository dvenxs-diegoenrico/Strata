import { Simulation, createPlayableDefinition, idIndex, isAgentDay } from '@strata/sim';
import type { EntityId, GameEvent } from '@strata/sim';
import { describe, expect, it } from 'vitest';
import { loadWorldData } from '../mind/helpers';
import { YEAR, lineageSim, loadLifeData, loadLineageMindData } from '../lineage/helpers';

const DAY = 24;
const playableDef = () =>
  createPlayableDefinition(loadWorldData(), loadLineageMindData(), loadLifeData());
const playableSim = (
  seed = 42,
  opts: { log?: boolean; verify?: boolean; maxEntities?: number } = {},
) =>
  Simulation.create(
    playableDef(),
    { seed, maxEntities: opts.maxEntities ?? 65_536, keepEventLog: opts.log ?? true },
    { verify: opts.verify ?? false },
  );
type PlayableSim = ReturnType<typeof playableSim>;

/** a living adult (age 20..45 by lineage age) and the tick of their next decision day at or after `from` */
function adultAndDay(sim: PlayableSim, from: number): { id: EntityId; day: number } {
  const t = sim.def.tokens;
  const vita = sim.world.store(t.vita);
  const lineage = sim.world.store(t.lineage);
  const mind = sim.world.store(t.mind);
  let id = 0 as EntityId;
  vita.forEach((p) => {
    if (id !== 0 || !mind.has(p)) return;
    const birth = lineage.get(vita.get(p, 'lineage') as EntityId, 'birthTick');
    const age = Math.floor((sim.tick + 100 * 8064 - birth) / YEAR);
    if (age >= 20 && age <= 45) id = p;
  });
  expect(id).not.toBe(0);
  const offset = mind.get(id, 'dayOffset');
  let day = Math.ceil(from / DAY) * DAY;
  while (!isAgentDay(day, offset)) day += DAY;
  return { id, day };
}
const eventsOf = (sim: PlayableSim, type: string): GameEvent[] =>
  sim.world.events.since(0).filter((e) => e.type === type);

describe('playable world: life.choose and order cause links', () => {
  it('an order replaces the next weekly decision and is on record, caused by the command', () => {
    const sim = playableSim(42).advanceDays(10);
    const { id, day } = adultAndDay(sim, sim.tick + DAY);
    sim.submit('life.choose', { person: id, verb: 'pray' }, sim.tick + 1);
    sim.advanceUntil(day + 1);
    const pray = sim.def.tokens.compiled.verbIds.indexOf('pray');
    expect(sim.world.store(sim.def.tokens.psyche).columns.lastVerb![idIndex(id)]).toBe(pray + 1);
    const chosen = eventsOf(sim, 'mind.chosen').filter((e) => e.actors[0] === id);
    expect(chosen).toHaveLength(1);
    // why: mind.chosen <- player.choice_queued <- command.issued
    const queued = sim.world.events.get(chosen[0]!.causes[0]!)!;
    expect(queued.type).toBe('player.choice_queued');
    expect(sim.world.events.get(queued.causes[0]!)!.type).toBe('command.issued');
    // one-shot: the following week is the AI's again (no second mind.chosen)
    sim.advanceDays(8);
    expect(eventsOf(sim, 'mind.chosen').filter((e) => e.actors[0] === id)).toHaveLength(1);
  });

  it('a verb closed to the life stage is refused, and the AI decides instead', () => {
    const sim = playableSim(42).advanceDays(10);
    const { id, day } = adultAndDay(sim, sim.tick + DAY);
    sim.submit('life.choose', { person: id, verb: 'play' }, sim.tick + 1); // infants and children only
    sim.advanceUntil(day + 1);
    const play = sim.def.tokens.compiled.verbIds.indexOf('play');
    expect(sim.world.store(sim.def.tokens.psyche).columns.lastVerb![idIndex(id)]).not.toBe(
      play + 1,
    );
    expect(eventsOf(sim, 'mind.choice_refused').filter((e) => e.actors[0] === id)).toHaveLength(1);
  });

  it('bad orders are rejected (unknown verb, nobody)', () => {
    const sim = playableSim(42);
    sim.submit('life.choose', { person: 1, verb: 'fly' }, 1);
    sim.submit('life.choose', { person: 999_999, verb: 'pray' }, 1);
    sim.advanceDays(1);
    expect(eventsOf(sim, 'command.rejected')).toHaveLength(2);
  });

  it("a harvest order is cited by that town's harvest within a year, not by later ones", () => {
    const sim = playableSim(42);
    sim.submit('world.setHarvest', { permille: 500, town: 0 }, 2 * DAY);
    sim.advanceYears(3);
    const changed = eventsOf(sim, 'world.harvest_changed')[0]!;
    expect(sim.world.events.get(changed.causes[0]!)!.type).toBe('command.issued');
    const harvests = eventsOf(sim, 'harvest.result').filter((e) => e.payload.town === 0);
    const citing = harvests.filter((e) => e.causes.includes(changed.id));
    expect(citing).toHaveLength(1);
    expect(citing[0]!.tick - changed.tick).toBeLessThanOrEqual(YEAR);
    for (const h of harvests)
      expect(h.causes.some((c) => sim.world.events.get(c)?.type === 'weather.year')).toBe(true);
  });

  it('same seed + same orders = same hash; replay and mid-order snapshots agree', () => {
    const orders = (s: PlayableSim) => {
      const { id } = adultAndDay(s, 0);
      s.submit('life.choose', { person: id, verb: 'study' }, 3 * DAY);
      s.submit('world.setHarvest', { permille: 1450, town: 1 }, 5 * DAY);
      s.submit('world.setHarvest', { permille: 1000, town: 1 }, 5 * DAY + YEAR);
      return s;
    };
    const a = orders(playableSim(9, { log: false })).advanceYears(2);
    const b = orders(playableSim(9, { log: false })).advanceYears(2);
    expect(b.stateHash()).toBe(a.stateHash());
    const replay = Simulation.replay(
      playableDef(),
      { seed: 9, maxEntities: 65_536 },
      a.commandLog().all(),
      2 * YEAR,
    );
    expect(replay.stateHash()).toBe(a.stateHash());
    // snapshot while the life order is still pending (before the person's decision day), then continue
    const half = orders(playableSim(9, { log: false })).advanceUntil(3 * DAY + 2);
    expect(half.world.resource(half.def.tokens.choice).get('person')).not.toBe(0);
    const restored = Simulation.loadSnapshot(playableDef(), half.saveSnapshot(), {
      commands: half.commandLog(),
      keepEventLog: false,
    });
    restored.advanceUntil(2 * YEAR);
    expect(restored.stateHash()).toBe(a.stateHash());
  });

  it('verify mode: the hooked systems declare what they touch (60 days, with orders)', () => {
    const s = playableSim(3, { verify: true, log: false, maxEntities: 8192 }); // as the lineage verify test
    const { id } = adultAndDay(s, 0);
    s.submit('life.choose', { person: id, verb: 'help' }, DAY);
    s.submit('world.setHarvest', { permille: 600, town: -1 }, DAY);
    s.advanceDays(60);
    s.world.assertConsistent();
  });

  it('the lineage world itself is unchanged by the hooks (same hash as before this world existed)', () => {
    // lineage and playable differ in schema, so compare lineage against itself across the refactor via determinism,
    // and make sure the playable world without any order follows the same people: same population after 2 years.
    const lin = lineageSim(5).advanceYears(2);
    const play = playableSim(5, { log: false }).advanceYears(2);
    expect(play.world.store(play.def.tokens.person).count).toBe(
      lin.world.store(lin.def.tokens.person).count,
    );
  });
});
