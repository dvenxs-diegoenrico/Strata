import type { EntityId } from '../../kernel/entity/entityId';
import { idIndex } from '../../kernel/entity/entityId';
import type { EventId } from '../../kernel/events/event';
import { ledgerOf, ledgerResource, walletStore } from '../../kernel/ledger/ledger';
import type { System } from '../../kernel/pipeline/system';
import { lineageCols } from '../context';
import { EPOCH_TICKS, ageYears } from '../lineage';
import type { LineageTokens } from '../tokens';

/**
 * Yearly houses (spec 5.6): live members, peak and wealth, and extinction.
 *
 * Wealth: a household's purse belongs to the houses of the people living in it, split by head count of its
 * housed members (people of no house take no share): floor(purse * members of the house / housed members),
 * the remainder of the division to the house with most members there (ties: lower house id). A home shared by
 * spouses of two houses is therefore split, never counted twice, and the wealth of all houses sums exactly to
 * the purses of the households that hold any housed person (conserved against the ledger).
 *
 * A house with no living member becomes extinct once (status 1, kept in the archive), emitting
 * `life.houseExtinct` caused by the latest member's `person.died` (recorded on the house by `killPerson`);
 * the chronicle line names that last member.
 */
export function housesYearlySystem(t: LineageTokens): System {
  const causes = t.life.mortality.causes;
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
      const lin = ctx.store(t.lineage);
      const lc = lineageCols(ctx, t);
      const ledger = ledgerOf(ctx);
      const count = new Map<number, number>();
      /** household -> (house -> housed members there) */
      const homes = new Map<number, Map<number, number>>();
      vita.forEach((id, vi) => {
        const h = lc.house[idIndex(vita.columns.lineage[vi]!)]!;
        if (h === 0) return;
        count.set(h, (count.get(h) ?? 0) + 1);
        const hh = persons.get(id, 'household');
        const byHouse = homes.get(hh) ?? new Map<number, number>();
        byHouse.set(h, (byHouse.get(h) ?? 0) + 1);
        homes.set(hh, byHouse);
      });
      const wealth = new Map<number, number>();
      for (const hh of [...homes.keys()].sort((a, b) => a - b)) {
        const byHouse = homes.get(hh)!;
        const ids = [...byHouse.keys()].sort((a, b) => a - b);
        let housed = 0;
        let lead = ids[0]!;
        for (const h of ids) {
          housed += byHouse.get(h)!;
          if (byHouse.get(h)! > byHouse.get(lead)!) lead = h;
        }
        const purse = ledger.balance(hh as EntityId);
        let given = 0;
        for (const h of ids) {
          const share = Math.floor((purse * byHouse.get(h)!) / housed);
          wealth.set(h, (wealth.get(h) ?? 0) + share);
          given += share;
        }
        wealth.set(lead, wealth.get(lead)! + purse - given);
      }
      const tally = ctx.resource(t.lifeTally);
      houses.forEach((h) => {
        const n = count.get(h) ?? 0;
        houses.set(h, 'members', n);
        if (n > houses.get(h, 'peakMembers')) houses.set(h, 'peakMembers', n);
        houses.set(h, 'wealth', wealth.get(h) ?? 0);
        if (n === 0 && houses.get(h, 'status') === 0) {
          houses.set(h, 'status', 1);
          houses.set(h, 'extinctTick', ctx.tick);
          tally.set('extinctHouses', tally.get('extinctHouses') + 1);
          const name = t.life.surnames[houses.get(h, 'name')] ?? '?';
          const died = houses.get(h, 'lastDeath');
          const last = houses.get(h, 'lastMember') as EntityId;
          ctx.emit({
            type: 'life.houseExtinct',
            actors: [h],
            causes: died > 0 ? [died as EventId] : [],
            payload: { name, peak: houses.get(h, 'peakMembers'), lastMember: last },
            label: `the House of ${name} ended${died > 0 && last !== 0 && lin.has(last) ? ` with ${lastWords(last)}` : ''}`,
          });
        }
      });

      /** "the death of #id (cause, aged N)" from the archive record of the last member. */
      function lastWords(l: EntityId): string {
        const cause = causes[lin.get(l, 'cause') - 1]?.label ?? 'unknown causes';
        const age = ageYears(lin.get(l, 'birthTick'), lin.get(l, 'deathTick') - EPOCH_TICKS);
        return `the death of #${l} (${cause}, aged ${age})`;
      }
    },
  };
}
