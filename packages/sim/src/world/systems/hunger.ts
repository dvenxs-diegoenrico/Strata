import type { EntityId } from '../../kernel/entity/entityId';
import { idIndex } from '../../kernel/entity/entityId';
import type { EventId } from '../../kernel/events/event';
import { ledgerOf, ledgerResource, walletStore } from '../../kernel/ledger/ledger';
import type { System } from '../../kernel/pipeline/system';
import type { WorldParams } from '../dataSchemas';
import type { WorldTokens } from '../schema';

/**
 * People eat if their household's ration covers them, otherwise get hungrier; reaching the starvation threshold
 * removes them and settles their estate into the treasury. A household's shortfall is shared: who goes unfed
 * rotates daily, so nobody is permanently first or last in line.
 */
export function hungerSystem(t: WorldTokens, p: Pick<WorldParams, 'hunger'>): System {
  return {
    name: 'world.hunger',
    cadence: 'day',
    reads: [],
    writes: [t.person, t.household, t.economy, walletStore, ledgerResource],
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
      const dying: number[] = [];

      persons.forEachIndex((i) => {
        const hh = idIndex(household[i]!);
        const r = rank.get(hh) ?? 0;
        rank.set(hh, r + 1);
        if ((r + day) % members[hh]! < fed[hh]!) {
          hunger[i] = Math.max(0, hunger[i]! - p.hunger.recoverPerDayFed);
          return;
        }
        const before = hunger[i]!;
        const now = Math.min(255, before + p.hunger.perDayUnfed);
        hunger[i] = now;
        if (before === 0) {
          lastEvent[i] = ctx.emit({
            type: 'person.hungry',
            actors: [persons.idAt(i)],
            payload: { household: household[i]! },
          });
        }
        if (now >= p.hunger.starveAt) dying.push(i);
      });

      const ledger = ledgerOf(ctx, (s) => ctx.emit(s));
      const treasury = econ.get('treasury') as EntityId;
      for (const i of dying) {
        const personId = persons.idAt(i);
        const hhId = household[i]! as EntityId;
        const cause = lastEvent[i]! as EventId;
        const died = ctx.emit({
          type: 'person.starved',
          actors: [personId],
          causes: cause > 0 ? [cause] : [],
          payload: { household: hhId },
        });
        econ.set('starved', econ.get('starved') + 1);
        const hh = idIndex(hhId);
        members[hh]!--;
        if (members[hh] === 0) {
          const estate = ledger.sweep(hhId, treasury);
          ctx.emit({
            type: 'household.dissolved',
            actors: [hhId],
            causes: [died],
            payload: { estate },
          });
          ctx.despawn(hhId);
        }
        ctx.despawn(personId);
      }
    },
  };
}
