import type { EntityId } from '../../kernel/entity/entityId';
import { idIndex } from '../../kernel/entity/entityId';
import type { System } from '../../kernel/pipeline/system';
import { lineageCols } from '../context';
import { expressed } from '../genes';
import { ageYears } from '../lineage';
import { geneBonus } from '../modifiers';
import { atAge } from '../tables';
import type { LineageTokens } from '../tokens';

/** Expressed-athleticism points lost per impairment level. */
export const IMPAIRMENT_STEP = 24;

/**
 * Replaces the M3 census for the lineage world: population counts everyone; workers count only people in a
 * working stage who chose work this week and are not bedridden (an illness with canWork false), each weighted by
 * expressed athleticism (minus stunting and impairment): workers = floor(sum of (1000 +- yield bonus) / 1000).
 */
export function lineageCensusSystem(t: LineageTokens): System {
  const works = t.life.lifecycle.stages.map((s) => s.works);
  const canWork = t.life.mortality.illnesses.map((il) => il.canWork);
  const yieldPermille = t.life.genes.effects.athleticismYieldPermille;
  return {
    name: 'life.census',
    cadence: 'day',
    reads: [t.person, t.residence, t.vita, t.lineage, t.condition],
    writes: [t.town],
    streams: [],
    run(ctx) {
      const towns = ctx.store(t.town);
      const persons = ctx.store(t.person);
      const vita = ctx.store(t.vita);
      const cond = ctx.store(t.condition);
      const res = ctx.store(t.residence);
      const lc = lineageCols(ctx, t);
      const { workers, population } = towns.columns;
      const labour = new Map<number, number>();
      towns.forEachIndex((i) => {
        workers[i] = 0;
        population[i] = 0;
      });
      persons.forEach((id, i) => {
        const town = res.get(persons.columns.household[i]! as EntityId, 'town');
        const ti = idIndex(town);
        population[ti]!++;
        if (persons.columns.employed[i] !== 1 || !vita.has(id)) return;
        const li = idIndex(vita.get(id, 'lineage'));
        if (!works[atAge(t.tables.stageOfAge, ageYears(lc.birthTick[li]!, ctx.tick))]) return;
        const ill = cond.has(id) ? cond.get(id, 'illness') : 0;
        if (ill > 0 && !canWork[ill - 1]) return;
        const athl = Math.max(
          0,
          expressed(lc.athleticism[li]!, vita.get(id, 'stunting')) -
            vita.get(id, 'impairment') * IMPAIRMENT_STEP,
        );
        labour.set(ti, (labour.get(ti) ?? 0) + geneBonus(athl, yieldPermille));
      });
      for (const [ti, l] of labour) workers[ti] = Math.floor(l / 1000);
    },
  };
}
