import type { EntityId } from '../../kernel/entity/entityId';
import { idIndex } from '../../kernel/entity/entityId';
import { ledgerOf, ledgerResource, walletStore } from '../../kernel/ledger/ledger';
import type { System } from '../../kernel/pipeline/system';
import type { WorldParams } from '../../world/dataSchemas';
import type { WorldTokens } from '../../world/schema';
import type { LifecycleParams } from '../dataSchemas';
import { stageOf } from '../dataSchemas';
import { EPOCH_TICKS, YEAR_TICKS } from '../lineage';
import { RATION_READS, rationsOf } from '../rations';
import type { LifeTokens } from '../schema';
import { at, colOf } from './at';

/**
 * Daily town payout for the lineage world (replaces `world.wages`). Each town's firm pays out
 * 1/payoutDivisor of its cash above the reserve (as M3). `provision.eaterSharePermille` of that pool goes to
 * households in proportion to their members' rations (the family's in-kind share of the harvest: land held per
 * household, gleaning, food as part of pay), floored per household; the rest is split equally among employed
 * people of working stages (a child flagged employed by a chore verb is not paid as a worker). Without workers
 * the worker part stays with the firm. M3 paid every employed person `pool / census workers`, which left
 * households of young children with nothing in weeks no adult worked while the children still ate.
 */
export function lineageWagesSystem(
  t: LifeTokens,
  wt: WorldTokens,
  lc: LifecycleParams,
  p: Pick<WorldParams, 'wages'>,
): System {
  const works = lc.stages.map((s) => (s.works ? 1 : 0));
  const eaterShare = lc.provision.eaterSharePermille;
  return {
    name: 'life.wages',
    cadence: 'day',
    reads: [wt.residence, wt.town, ...RATION_READS(t, wt)],
    writes: [wt.household, walletStore, ledgerResource],
    streams: [],
    run(ctx) {
      const ledger = ledgerOf(ctx);
      const towns = ctx.store(wt.town);
      const persons = ctx.store(wt.person);
      const households = ctx.store(wt.household);
      const { town: home } = ctx.store(wt.residence).columns;
      const { wageDue } = households.columns;
      const { household, employed } = persons.columns;
      const { lineage: link } = ctx.store(t.vita).columns;
      const birthTick = colOf(ctx.store(t.lineage).columns, 'birthTick');
      const rations = rationsOf(ctx, t, wt, lc, wageDue.length).household;
      const slots = towns.columns.workers.length;
      const mouths = new Float64Array(slots);
      const workers = new Float64Array(slots);
      const paid = new Uint8Array(household.length);

      households.forEachIndex((h) => {
        const ti = idIndex(at(home, h));
        mouths[ti] = at(mouths, ti) + at(rations, h);
      });
      persons.forEachIndex((i) => {
        if (at(employed, i) !== 1) return;
        const age = Math.floor(
          (ctx.tick + EPOCH_TICKS - at(birthTick, idIndex(at(link, i)))) / YEAR_TICKS,
        );
        if (at(works, stageOf(age, lc)) === 0) return;
        paid[i] = 1;
        const ti = idIndex(at(home, idIndex(at(household, i))));
        workers[ti] = at(workers, ti) + 1;
      });
      const eaterPool = new Float64Array(slots);
      const perWorker = new Float64Array(slots);
      towns.forEachIndex((i) => {
        const pool = Math.floor(
          Math.max(0, ledger.balance(towns.idAt(i)) - p.wages.firmReserve) / p.wages.payoutDivisor,
        );
        const eaters = at(mouths, i) > 0 ? Math.floor((pool * eaterShare) / 1000) : 0;
        eaterPool[i] = eaters;
        const w = at(workers, i);
        perWorker[i] = w > 0 ? Math.floor((pool - eaters) / w) : 0;
      });
      persons.forEachIndex((i) => {
        if (at(paid, i) === 0) return;
        const h = idIndex(at(household, i));
        wageDue[h] = at(wageDue, h) + at(perWorker, idIndex(at(home, h)));
      });
      households.forEachIndex((h) => {
        const ti = idIndex(at(home, h));
        const m = at(mouths, ti);
        const share = m > 0 ? Math.floor((at(eaterPool, ti) * at(rations, h)) / m) : 0;
        const due = at(wageDue, h) + share;
        wageDue[h] = 0;
        if (due > 0) ledger.post(at(home, h) as EntityId, households.idAt(h), due);
      });
    },
  };
}
