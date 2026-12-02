import type { EntityId } from '../../kernel/entity/entityId';
import { idIndex } from '../../kernel/entity/entityId';
import type { EventId } from '../../kernel/events/event';
import type { System } from '../../kernel/pipeline/system';
import type { WorldParams } from '../../world/dataSchemas';
import type { DeathData, DeathMindTokens, DeathWorldTokens } from '../death';
import { DEATH_ACCESS, killPerson } from '../death';
import { stageOf } from '../dataSchemas';
import { EPOCH_TICKS, YEAR_TICKS } from '../lineage';
import type { LifeTokens } from '../schema';
import { rationsOf } from '../rations';
import { at, colOf } from './at';

/**
 * Daily hunger for the lineage world (replaces M3 `world.hunger`): same rules (a household's food is shared,
 * who goes unfed rotates daily; fed people recover; the first unfed day emits `person.hungry`), but a
 * person reaching the starvation threshold dies through `killPerson` with cause `famine`, so household
 * dissolution, estate and orphans are handled there. `person.starved` is still emitted (the chronicle and
 * `econ.starved` read it) and is the cause of the `person.died` event.
 *
 * Vulnerability (data: `mortality.modifiers.hunger`): hunger gained per unfed day is scaled by life stage.
 * `stageScalePermille` is keyed by stage id, so reordering stages in data cannot mis-scale it. The very young and
 * very old gain the most. (`hunger.above` and the infant/sickness scales are hazard modifiers of other systems.)
 *
 * Sharing (`life.market` writes `household.fed` as ration permille bought): members are walked in rotation
 * (start rank = -day mod members, ascending index otherwise, so an all-adult household rotates exactly like M3)
 * and each is fed while what is left covers their own ration (`stages[].rationPermille`); someone whose ration
 * does not fit is skipped, so a leftover too small for an adult still feeds a small child.
 */
export function lineageHungerSystem(
  t: LifeTokens,
  wt: DeathWorldTokens,
  mt: DeathMindTokens,
  d: DeathData,
  p: Pick<WorldParams, 'hunger'>,
): System {
  const access = DEATH_ACCESS(t, wt, mt);
  const mod = d.mortality.modifiers.hunger;
  const scale: number[] = d.lifecycle.stages.map((st) => mod.stageScalePermille[st.id]);
  return {
    name: 'life.hunger',
    cadence: 'day',
    reads: access.reads.filter((x) => x !== wt.economy),
    writes: [...access.writes, wt.economy],
    streams: [],
    mayChangeEntities: true,
    run(ctx) {
      const persons = ctx.store(wt.person);
      const households = ctx.store(wt.household);
      const econ = ctx.resource(wt.economy);
      const { household, hunger, lastEvent } = persons.columns;
      const { fed } = households.columns;
      const { lineage: link } = ctx.store(t.vita).columns;
      const birthTick = colOf(ctx.store(t.lineage).columns, 'birthTick');
      const famine = d.mortality.causes.findIndex((c) => c.id === 'famine');
      if (famine < 0) throw new RangeError("mortality data has no 'famine' cause");
      const day = Math.floor(ctx.tick / 24);
      const ration = rationsOf(ctx, t, wt, d.lifecycle, fed.length).person;
      const isFed = sharedOut(persons, household, fed, ration, day);
      const dying: number[] = [];

      persons.forEachIndex((i) => {
        if (at(isFed, i) === 1) {
          hunger[i] = Math.max(0, at(hunger, i) - p.hunger.recoverPerDayFed);
          return;
        }
        const age = Math.floor(
          (ctx.tick + EPOCH_TICKS - at(birthTick, idIndex(at(link, i)))) / YEAR_TICKS,
        );
        const gain = Math.floor(
          (p.hunger.perDayUnfed * at(scale, stageOf(age, d.lifecycle))) / 1000,
        );
        const before = at(hunger, i);
        const now = Math.min(255, before + gain);
        hunger[i] = now;
        if (before === 0) {
          lastEvent[i] = ctx.emit({
            type: 'person.hungry',
            actors: [persons.idAt(i)],
            payload: { household: at(household, i) },
          });
        }
        if (now >= p.hunger.starveAt) dying.push(i);
      });

      // Collect first, kill after the iteration: killPerson despawns entities.
      const victims = dying.map((i) => ({
        id: persons.idAt(i),
        hh: at(household, i) as EntityId,
        cause: at(lastEvent, i) as EventId,
      }));
      for (const v of victims) {
        if (!persons.has(v.id)) continue;
        const starved = ctx.emit({
          type: 'person.starved',
          actors: [v.id],
          causes: v.cause > 0 ? [v.cause] : [],
          payload: { household: v.hh },
        });
        econ.set('starved', econ.get('starved') + 1);
        killPerson(ctx, t, wt, mt, d, v.id, famine, [starved]);
      }
    },
  };
}

/** 1 for each person store index fed today: per household, rotation from rank (-day mod n), first fit. */
function sharedOut(
  persons: { forEachIndex(fn: (i: number) => void): void },
  household: ArrayLike<number>,
  fed: ArrayLike<number>,
  ration: ArrayLike<number>,
  day: number,
): Uint8Array {
  const lists = new Map<number, number[]>();
  persons.forEachIndex((i) => {
    const h = idIndex(at(household, i));
    const list = lists.get(h);
    if (list === undefined) lists.set(h, [i]);
    else list.push(i);
  });
  const out = new Uint8Array(household.length);
  const keys = [...lists.keys()].sort((a, b) => a - b);
  for (const h of keys) {
    const list = lists.get(h) ?? [];
    const n = list.length;
    const start = (n - (day % n)) % n;
    let left = at(fed, h);
    for (let k = 0; k < n; k++) {
      const i = at(list, (start + k) % n);
      const r = at(ration, i);
      if (left >= r) {
        left -= r;
        out[i] = 1;
      }
    }
  }
  return out;
}
