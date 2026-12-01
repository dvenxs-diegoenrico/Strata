import type { EntityId } from '../../kernel/entity/entityId';
import { idIndex } from '../../kernel/entity/entityId';
import type { EventId } from '../../kernel/events/event';
import type { System } from '../../kernel/pipeline/system';
import type { WorldParams } from '../../world/dataSchemas';
import { DEATH_ACCESS, killPerson } from '../death';
import type { LineageTokens } from '../tokens';

/**
 * The M3 hunger rules for the lineage world: rations rotate inside a household, the unfed get hungrier, and
 * reaching the starvation threshold kills through `killPerson` (cause famine, caused by the first hunger event),
 * so lineage, estate and kin all follow. Collect-then-kill in ascending order.
 */
export function lineageHungerSystem(t: LineageTokens, p: Pick<WorldParams, 'hunger'>): System {
  const death = DEATH_ACCESS(t, t, t);
  const famine = t.tables.causeIndex.get('famine')!;
  return {
    name: 'life.hunger',
    cadence: 'day',
    reads: death.reads,
    writes: death.writes,
    streams: [],
    mayChangeEntities: true,
    run(ctx) {
      const persons = ctx.store(t.person);
      const households = ctx.store(t.household);
      const econ = ctx.resource(t.economy);
      const { household, hunger, lastEvent } = persons.columns;
      const { fed, members } = households.columns;
      const day = Math.floor(ctx.tick / 24);
      const rank = new Map<number, number>();
      const dying: EntityId[] = [];
      persons.forEachIndex((i) => {
        const hh = idIndex(household[i]!);
        const r = rank.get(hh) ?? 0;
        rank.set(hh, r + 1);
        if ((r + day) % Math.max(1, members[hh]!) < fed[hh]!) {
          hunger[i] = Math.max(0, hunger[i]! - p.hunger.recoverPerDayFed);
          return;
        }
        const before = hunger[i]!;
        const now = Math.min(255, before + p.hunger.perDayUnfed);
        hunger[i] = now;
        if (before === 0)
          lastEvent[i] = ctx.emit({
            type: 'person.hungry',
            actors: [persons.idAt(i)],
            payload: { household: household[i]! },
          });
        if (now >= p.hunger.starveAt) dying.push(persons.idAt(i));
      });
      for (const id of dying) {
        if (!persons.has(id)) continue;
        const cause = persons.get(id, 'lastEvent') as EventId;
        econ.set('starved', econ.get('starved') + 1);
        killPerson(ctx, t, t, t, t.life, id, famine, cause > 0 ? [cause] : []);
      }
    },
  };
}
