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
import { at, colOf } from './at';

/**
 * Daily hunger for the lineage world (replaces M3 `world.hunger`): same rules (a household's fed ration is
 * shared, who goes unfed rotates daily; fed people recover; the first unfed day emits `person.hungry`), but a
 * person reaching the starvation threshold dies through `killPerson` with cause `famine`, so household
 * dissolution, estate and orphans are handled there. `person.starved` is still emitted (the chronicle and
 * `econ.starved` read it) and is the cause of the `person.died` event.
 *
 * Vulnerability (data: `mortality.modifiers.hunger`): hunger gained per unfed day is scaled by life stage.
 * Infants use `infantScalePermille`, children the midpoint between 1000 and that, the last (twilight) stage
 * `sicknessScalePermille` (frailty); everyone else 1000. So the very young and very old starve first.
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
  const nStages = d.lifecycle.stages.length;
  const scale: number[] = d.lifecycle.stages.map((_, i) =>
    i === 0
      ? mod.infantScalePermille
      : i === 1
        ? 1000 + Math.floor((mod.infantScalePermille - 1000) / 2)
        : i === nStages - 1
          ? mod.sicknessScalePermille
          : 1000,
  );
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
      const { fed, members } = households.columns;
      const { lineage: link } = ctx.store(t.vita).columns;
      const birthTick = colOf(ctx.store(t.lineage).columns, 'birthTick');
      const famine = d.mortality.causes.findIndex((c) => c.id === 'famine');
      if (famine < 0) throw new RangeError("mortality data has no 'famine' cause");
      const day = Math.floor(ctx.tick / 24);
      const rank = new Map<number, number>();
      const dying: number[] = [];

      persons.forEachIndex((i) => {
        const hh = idIndex(at(household, i));
        const r = rank.get(hh) ?? 0;
        rank.set(hh, r + 1);
        if ((r + day) % at(members, hh) < at(fed, hh)) {
          hunger[i] = Math.max(0, at(hunger, i) - p.hunger.recoverPerDayFed);
          return;
        }
        const age = Math.floor(
          (ctx.tick + EPOCH_TICKS - at(birthTick, idIndex(at(link, i)))) / YEAR_TICKS,
        );
        const gain = Math.floor(
          (p.hunger.perDayUnfed * (scale[stageOf(age, d.lifecycle)] ?? 1000)) / 1000,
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
