import { idIndex } from '../../kernel/entity/entityId';
import type { System } from '../../kernel/pipeline/system';
import type { WorldTokens } from '../../world/schema';
import type { LifecycleData } from '../dataSchemas';
import { stageOf } from '../dataSchemas';
import { expressed } from '../genes';
import type { MortalityData } from '../mortalityData';
import { EPOCH_TICKS, YEAR_TICKS } from '../lineage';
import type { LifeTokens } from '../schema';
import { at, colOf } from './at';

/**
 * Daily head count per town for the lineage world (replaces M3 `world.census`).
 * `town.population` counts everyone. `town.workers` = floor(sum of worker weights / 1000) over people who
 * work: their stage's `works` flag, `employed === 1` (set by decide) and not currently too sick to work
 * (condition illness whose data has `canWork: false`). A worker weighs
 * 1000 + athleticismYieldPermille * (athl - 128) / 128 (floored), athl being the EXPRESSED athleticism
 * (stored gene minus childhood stunting). The weight is then scaled by the stage's `workPermille` (youth,
 * elders and twilight work less than adults) and reduced by `impairmentYieldPermille * impairment / 255`;
 * each step floors and the result is clamped at 0, per person, before summing. Children never count.
 */
export function lineageCensusSystem(
  t: LifeTokens,
  wt: Pick<WorldTokens, 'person' | 'residence' | 'town'>,
  d: Pick<LifecycleData, 'lifecycle' | 'genes'> & {
    readonly mortality: Pick<MortalityData, 'illnesses'>;
  },
): System {
  const yieldPermille = d.genes.effects.athleticismYieldPermille;
  /** Per stage index: labour factor (permille), 0 when the stage does not work. */
  const stageFactor = d.lifecycle.stages.map((st) => (st.works ? st.workPermille : 0));
  const impairYield = d.genes.effects.impairmentYieldPermille;
  const canWork = d.mortality.illnesses.map((ill) => ill.canWork);
  return {
    name: 'life.census',
    cadence: 'day',
    reads: [wt.person, wt.residence, t.vita, t.lineage, t.condition],
    writes: [wt.town],
    streams: [],
    run(ctx) {
      const towns = ctx.store(wt.town);
      const persons = ctx.store(wt.person);
      const condition = ctx.store(t.condition);
      const { workers, population } = towns.columns;
      const { household, employed } = persons.columns;
      const { town: home } = ctx.store(wt.residence).columns;
      const { lineage: link, stunting, impairment } = ctx.store(t.vita).columns;
      const lineageCols = ctx.store(t.lineage).columns;
      const birthTick = colOf(lineageCols, 'birthTick');
      const athleticism = colOf(lineageCols, 'athleticism');
      const weight = new Float64Array(towns.columns.workers.length);
      towns.forEachIndex((i) => {
        workers[i] = 0;
        population[i] = 0;
      });
      persons.forEachIndex((i) => {
        const ti = idIndex(at(home, idIndex(at(household, i))));
        population[ti] = at(population, ti) + 1;
        if (employed[i] !== 1) return;
        const li = idIndex(at(link, i));
        const age = Math.floor((ctx.tick + EPOCH_TICKS - at(birthTick, li)) / YEAR_TICKS);
        const factor = at(stageFactor, stageOf(age, d.lifecycle));
        if (factor === 0) return;
        if (condition.hasIndex(i)) {
          const ill = at(condition.columns.illness, i);
          if (ill > 0 && canWork[ill - 1] === false) return;
        }
        const athl = expressed(at(athleticism, li), at(stunting, i));
        const raw = 1000 + Math.floor((yieldPermille * (athl - 128)) / 128);
        const staged = Math.floor((Math.max(0, raw) * factor) / 1000);
        const lost = Math.floor((staged * impairYield * at(impairment, i)) / (1000 * 255));
        weight[ti] = at(weight, ti) + Math.max(0, staged - lost);
      });
      towns.forEachIndex((i) => {
        workers[i] = Math.floor(at(weight, i) / 1000);
      });
    },
  };
}
