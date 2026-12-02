import { describe, expect, it } from 'vitest';
import type { EntityId } from '../../kernel/entity/entityId';
import { expressed } from '../genes';
import { EPOCH_TICKS, YEAR_TICKS } from '../lineage';
import { deathScenario } from '../scenario.testkit';
import { agingSystem } from './aging';
import { runSystem } from './runSystem.testkit';

const DAY = 24;
const T0 = 10 * YEAR_TICKS;

function setup() {
  const s = deathScenario();
  const sys = agingSystem(s.lt, s.wt, s.life);
  const hh = s.household();
  /** Born `ageYears` years and `offset` ticks before `tick` (offset < 24: the birthday just passed). */
  const person = (age: number, tick: number, offset = 10): EntityId => {
    const p = s.person(hh, age, 0);
    s.L.set(s.lid(p), 'birthTick', tick + EPOCH_TICKS - age * YEAR_TICKS - offset);
    return p;
  };
  const stageEvents = (p: EntityId) => s.eventsOf('life.stage').filter((e) => e.actors.includes(p));
  return { s, sys, hh, person, stageEvents };
}

describe('agingSystem', () => {
  it('stage events fire exactly once per stage', () => {
    const { s, sys, person, stageEvents } = setup();
    const p = person(4, T0);
    // age 4 at the start (born 4y + 100d + 10 ticks before T0): turns 5 about 236 days later
    s.L.set(s.lid(p), 'birthTick', T0 + EPOCH_TICKS - 4 * YEAR_TICKS - 100 * DAY - 10);
    for (let tick = T0; tick < T0 + 3 * YEAR_TICKS; tick += DAY) runSystem(s.world, sys, tick);
    const evs = stageEvents(p);
    const stages = evs.map((e) => e.payload.stage);
    expect(stages).toEqual(['child']);
    expect(evs[0]?.payload.age).toBe(5);
  });

  it('emits each later stage once as the person ages through youth and young', () => {
    const { s, sys, person, stageEvents } = setup();
    const p = person(12, T0 - 5 * DAY);
    for (let tick = T0; tick < T0 + 7 * YEAR_TICKS; tick += DAY) runSystem(s.world, sys, tick);
    expect(stageEvents(p).map((e) => [e.payload.stage, e.payload.age])).toEqual([
      ['youth', 13],
      ['young', 18],
    ]);
  });

  it('no stage event at genesis (tick 0) or on non-stage birthdays', () => {
    const { s, sys, person, stageEvents } = setup();
    const p = person(5, 0, 10);
    runSystem(s.world, sys, 0);
    expect(stageEvents(p)).toHaveLength(0);
    const q = person(7, T0, 10);
    runSystem(s.world, sys, T0);
    expect(stageEvents(q)).toHaveLength(0);
  });

  it('a person reaching a stage on the day gets the event on that day only', () => {
    const { s, sys, person, stageEvents } = setup();
    const p = person(13, T0, 10);
    runSystem(s.world, sys, T0 - DAY);
    expect(stageEvents(p)).toHaveLength(0);
    runSystem(s.world, sys, T0);
    expect(stageEvents(p)).toHaveLength(1);
    runSystem(s.world, sys, T0 + DAY);
    expect(stageEvents(p)).toHaveLength(1);
  });

  it('sustained hunger in childhood lowers expressed genes but not stored genes', () => {
    const { s, sys, person } = setup();
    const kid = person(8, T0, 100);
    const adult = person(30, T0, 100);
    const lid = s.lid(kid);
    const geneBefore = s.L.get(lid, 'athleticism');
    s.P.set(kid, 'hunger', 200);
    s.P.set(adult, 'hunger', 200);
    for (let d = 0; d < 100; d++) runSystem(s.world, sys, T0 + d * DAY);
    const stunting = s.V.get(kid, 'stunting');
    expect(stunting).toBe(s.life.genes.stunting.maxPenalty);
    expect(s.L.get(lid, 'athleticism')).toBe(geneBefore);
    expect(expressed(geneBefore, stunting)).toBe(geneBefore - stunting);
    expect(s.V.get(adult, 'stunting')).toBe(0);
  });

  it('stunting accrues one point per day above the threshold, and not at or below it', () => {
    const { s, sys, person } = setup();
    const kid = person(2, T0, 100);
    const ok = person(2, T0, 100);
    s.P.set(kid, 'hunger', s.life.genes.stunting.hungerAbove + 1);
    s.P.set(ok, 'hunger', s.life.genes.stunting.hungerAbove);
    for (let d = 0; d < 7; d++) runSystem(s.world, sys, T0 + d * DAY);
    expect(s.V.get(kid, 'stunting')).toBe(7);
    expect(s.V.get(ok, 'stunting')).toBe(0);
  });

  it('does not touch employment', () => {
    const { s, sys, person } = setup();
    const p = person(13, T0, 10);
    s.P.set(p, 'employed', 1);
    runSystem(s.world, sys, T0);
    expect(s.P.get(p, 'employed')).toBe(1);
  });
});
