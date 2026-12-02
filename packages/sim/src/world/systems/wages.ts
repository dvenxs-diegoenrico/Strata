import type { EntityId } from '../../kernel/entity/entityId';
import { idIndex } from '../../kernel/entity/entityId';
import { ledgerOf, ledgerResource, walletStore } from '../../kernel/ledger/ledger';
import type { System } from '../../kernel/pipeline/system';
import type { WorldParams } from '../dataSchemas';
import type { WorldTokens } from '../schema';

/** Each town's firm pays out its cash above the reserve (1/payoutDivisor of the excess per day) to its workers' households. */
export function wagesSystem(t: WorldTokens, p: WorldParams): System {
  return {
    name: 'world.wages',
    cadence: 'day',
    reads: [t.person, t.residence, t.town],
    writes: [t.household, walletStore, ledgerResource],
    streams: [],
    run(ctx) {
      const ledger = ledgerOf(ctx);
      const towns = ctx.store(t.town);
      const persons = ctx.store(t.person);
      const households = ctx.store(t.household);
      const { town: home } = ctx.store(t.residence).columns;
      const { workers } = towns.columns;
      const { wageDue } = households.columns;
      const { household, employed } = persons.columns;

      const share = new Map<number, number>();
      towns.forEachIndex((i) => {
        const pool = Math.floor(
          Math.max(0, ledger.balance(towns.idAt(i)) - p.wages.firmReserve) / p.wages.payoutDivisor,
        );
        const w = workers[i]!;
        share.set(i, w === 0 ? 0 : Math.floor(pool / w));
      });
      const state = { any: false };
      persons.forEachIndex((i) => {
        if (employed[i] !== 1) return;
        const hh = idIndex(household[i]!);
        const s = share.get(idIndex(home[hh]!)) ?? 0;
        if (s > 0) {
          wageDue[hh]! += s;
          state.any = true;
        }
      });
      if (!state.any) return;
      households.forEachIndex((h) => {
        const due = wageDue[h]!;
        if (due > 0) {
          ledger.post(home[h]! as EntityId, households.idAt(h), due);
          wageDue[h] = 0;
        }
      });
    },
  };
}
