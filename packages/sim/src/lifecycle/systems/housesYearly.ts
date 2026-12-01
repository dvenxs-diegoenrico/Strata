import type { EntityId } from '../../kernel/entity/entityId';
import { idIndex } from '../../kernel/entity/entityId';
import { ledgerOf, ledgerResource, walletStore } from '../../kernel/ledger/ledger';
import type { System } from '../../kernel/pipeline/system';
import { lineageCols } from '../context';
import type { LineageTokens } from '../tokens';

/**
 * Yearly houses (spec 5.6): live members, peak, wealth (sum of the wallets of households where members live,
 * each household counted once per house), and extinction: a house with no living member becomes extinct once,
 * emitting `life.houseExtinct`.
 */
export function housesYearlySystem(t: LineageTokens): System {
  return {
    name: 'life.houses',
    cadence: 'year',
    reads: [t.person, t.vita, t.lineage, walletStore, ledgerResource],
    writes: [t.house, t.lifeTally],
    streams: [],
    run(ctx) {
      const houses = ctx.store(t.house);
      const persons = ctx.store(t.person);
      const vita = ctx.store(t.vita);
      const lc = lineageCols(ctx, t);
      const ledger = ledgerOf(ctx);
      const count = new Map<number, number>();
      const homes = new Map<number, Set<number>>();
      vita.forEach((id, vi) => {
        const h = lc.house[idIndex(vita.columns.lineage[vi]!)]!;
        if (h === 0) return;
        count.set(h, (count.get(h) ?? 0) + 1);
        const hh = persons.get(id, 'household');
        const set = homes.get(h);
        if (set) set.add(hh);
        else homes.set(h, new Set([hh]));
      });
      const tally = ctx.resource(t.lifeTally);
      houses.forEach((h) => {
        const n = count.get(h) ?? 0;
        houses.set(h, 'members', n);
        if (n > houses.get(h, 'peakMembers')) houses.set(h, 'peakMembers', n);
        let wealth = 0;
        for (const hh of [...(homes.get(h) ?? [])].sort((a, b) => a - b))
          wealth += ledger.balance(hh as EntityId);
        houses.set(h, 'wealth', wealth);
        if (n === 0 && houses.get(h, 'status') === 0) {
          houses.set(h, 'status', 1);
          houses.set(h, 'extinctTick', ctx.tick);
          tally.set('extinctHouses', tally.get('extinctHouses') + 1);
          ctx.emit({
            type: 'life.houseExtinct',
            actors: [h],
            payload: {
              name: t.life.surnames[houses.get(h, 'name')] ?? '?',
              peak: houses.get(h, 'peakMembers'),
            },
            label: `the House of ${t.life.surnames[houses.get(h, 'name')] ?? '?'} ended`,
          });
        }
      });
    },
  };
}
