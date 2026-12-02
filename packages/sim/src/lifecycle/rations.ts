import { idIndex } from '../kernel/entity/entityId';
import type { SystemContext } from '../kernel/pipeline/system';
import type { WorldTokens } from '../world/schema';
import type { LifecycleParams } from './dataSchemas';
import { stageOf } from './dataSchemas';
import { EPOCH_TICKS, YEAR_TICKS } from './lineage';
import type { LifeTokens } from './schema';
import { at, colOf } from './systems/at';

/** Stores a system reads to compute rations (declare them in `reads`). */
export const RATION_READS = (t: LifeTokens, wt: Pick<WorldTokens, 'person'>) => [
  wt.person,
  t.vita,
  t.lineage,
];

export interface Rations {
  /** Ration (permille of an adult) by person store index. */
  readonly person: Uint16Array;
  /** Sum of member rations by household store index. */
  readonly household: Float64Array;
}

/**
 * Each living person's daily food need in adult equivalents (data: `stages[].rationPermille`, by age stage at
 * `ctx.tick`) and the sum per household. `householdSlots` is the household store's column length.
 */
export function rationsOf(
  ctx: SystemContext,
  t: LifeTokens,
  wt: Pick<WorldTokens, 'person'>,
  lc: LifecycleParams,
  householdSlots: number,
): Rations {
  const byStage = lc.stages.map((s) => s.rationPermille);
  const persons = ctx.store(wt.person);
  const { household } = persons.columns;
  const { lineage: link } = ctx.store(t.vita).columns;
  const birthTick = colOf(ctx.store(t.lineage).columns, 'birthTick');
  const person = new Uint16Array(household.length);
  const sums = new Float64Array(householdSlots);
  persons.forEachIndex((i) => {
    const age = Math.floor(
      (ctx.tick + EPOCH_TICKS - at(birthTick, idIndex(at(link, i)))) / YEAR_TICKS,
    );
    const r = at(byStage, stageOf(age, lc));
    person[i] = r;
    const h = idIndex(at(household, i));
    sums[h] = at(sums, h) + r;
  });
  return { person, household: sums };
}
