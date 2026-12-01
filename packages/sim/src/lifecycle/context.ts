import type { EntityId } from '../kernel/entity/entityId';
import { idIndex } from '../kernel/entity/entityId';
import { ledgerOf } from '../kernel/ledger/ledger';
import type { SystemContext } from '../kernel/pipeline/system';
import { seasonOfMonth } from '../world/climate';
import { toCalendar } from '../kernel/clock/calendar';
import { ageYears } from './lineage';
import type { LineageTokens } from './tokens';

/** Columns of the lineage archive the life systems read (the spec is dynamic, so they are named here). */
export type LineageCols = Record<
  | 'mother'
  | 'father'
  | 'birthTick'
  | 'deathTick'
  | 'house'
  | 'intelligence'
  | 'athleticism'
  | 'constitution',
  Float64Array | Uint8Array
> & { sex: Uint8Array; cause: Uint8Array };

export const lineageCols = (ctx: SystemContext, t: LineageTokens): LineageCols =>
  ctx.store(t.lineage).columns as unknown as LineageCols;

export const seasonAt = (tick: number): number => seasonOfMonth(toCalendar(tick).month);

/** Age in whole years of a living person (via its lineage record). */
export function personAge(ctx: SystemContext, t: LineageTokens, person: EntityId): number {
  const lin = ctx.store(t.vita).get(person, 'lineage');
  return ageYears(lineageCols(ctx, t).birthTick[idIndex(lin)]!, ctx.tick);
}

/**
 * Wealth rank of every household in permille (0 poorest .. 1000 richest), by wallet balance, ties by id.
 * Keyed by entity index. One sort per call: callers run it once per day, not per person.
 */
export function wealthRanks(ctx: SystemContext, t: LineageTokens): Map<number, number> {
  const ledger = ledgerOf(ctx);
  const rows: { idx: number; id: number; bal: number }[] = [];
  ctx
    .store(t.household)
    .forEach((id) => rows.push({ idx: idIndex(id), id, bal: ledger.balance(id) }));
  rows.sort((a, b) => a.bal - b.bal || a.id - b.id);
  const out = new Map<number, number>();
  const n = rows.length;
  rows.forEach((r, k) => out.set(r.idx, n <= 1 ? 500 : Math.floor((k * 1000) / (n - 1))));
  return out;
}

/** Head count a town can feed (from its grain capacity), at least 1. */
export const carryingPeople = (t: LineageTokens, capacity: number): number =>
  Math.max(1, Math.floor((capacity * t.peoplePerCapacityPermille) / 1000));
