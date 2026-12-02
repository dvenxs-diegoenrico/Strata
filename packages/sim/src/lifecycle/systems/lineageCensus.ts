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
 * (stored gene minus childhood stunting). The lifecycle data gives no elder or impairment factor, so elders
 * and impaired workers weigh like anyone else; children (works: false) never count.
 */
export function lineageCensusSystem(
  t: LifeTokens,
  wt: Pick<WorldTokens, 'person' | 'residence' | 'town'>,
  d: Pick<LifecycleData, 'lifecycle' | 'genes'> & {
    readonly mortality: Pick<MortalityData, 'illnesses'>;
  },
): System {
  const yieldPermille = d.genes.effects.athleticismYieldPermille;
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
      const { lineage: link, stunting } = ctx.store(t.vita).columns;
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
        if (d.lifecycle.stages[stageOf(age, d.lifecycle)]?.works !== true) return;
        if (condition.hasIndex(i)) {
          const ill = at(condition.columns.illness, i);
          if (ill > 0 && canWork[ill - 1] === false) return;
        }
        const athl = expressed(at(athleticism, li), at(stunting, i));
        weight[ti] = at(weight, ti) + 1000 + Math.floor((yieldPermille * (athl - 128)) / 128);
      });
      towns.forEachIndex((i) => {
        workers[i] = Math.floor(at(weight, i) / 1000);
      });
    },
  };
}
