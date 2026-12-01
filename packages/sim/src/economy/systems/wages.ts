import type { EntityId } from '../../kernel/entity/entityId';
import { idIndex } from '../../kernel/entity/entityId';
import { ledgerOf, ledgerResource, walletStore } from '../../kernel/ledger/ledger';
import type { System } from '../../kernel/pipeline/system';
import type { EconomyParams } from '../dataSchemas';
import type { EconomyTokens } from '../schema';

/** The firm pays out cash above its reserve (1/payoutDivisor of the excess per day), split per working person. */
export function wagesSystem(t: EconomyTokens, p: EconomyParams): System {
  return {
    name: 'econ.wages',
    cadence: 'day',
    reads: [t.person, t.economy],
    writes: [t.household, walletStore, ledgerResource],
    streams: [],
    run(ctx) {
      const ledger = ledgerOf(ctx);
      const firm = ctx.resource(t.economy).get('firm') as EntityId;
      const pool = Math.floor(
        Math.max(0, ledger.balance(firm) - p.wages.firmReserve) / p.wages.payoutDivisor,
      );
      if (pool === 0) return;
      const persons = ctx.store(t.person);
      const households = ctx.store(t.household);
      const { employed, household } = persons.columns;
      const { wageDue } = households.columns;
      let workers = 0;
      persons.forEachIndex((i) => {
        if (employed[i] === 1) workers++;
      });
      const share = workers === 0 ? 0 : Math.floor(pool / workers);
      if (share === 0) return;
      persons.forEachIndex((i) => {
        if (employed[i] === 1) wageDue[idIndex(household[i]!)]! += share;
      });
      households.forEachIndex((i) => {
        const due = wageDue[i]!;
        if (due > 0) {
          ledger.post(firm, households.idAt(i), due);
          wageDue[i] = 0;
        }
      });
    },
  };
}
