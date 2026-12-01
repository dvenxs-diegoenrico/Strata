import { idIndex } from '../../kernel/entity/entityId';
import type { System } from '../../kernel/pipeline/system';
import { lineageCols } from '../context';
import { ageYears } from '../lineage';
import { atAge } from '../tables';
import type { LineageTokens } from '../tokens';

/**
 * Daily ageing (spec 5.1/5.3). On the day a person's age crosses into a new stage, `life.stage` fires once.
 * Children (stages that do not work) who are hungry above the data threshold lose one expressed-gene point per
 * such day, up to `stunting.maxPenalty`: stored genes never change, `expressed()` subtracts this.
 */
export function agingSystem(t: LineageTokens): System {
  const st = t.life.genes.stunting;
  const works = t.life.lifecycle.stages.map((s) => s.works);
  return {
    name: 'life.aging',
    cadence: 'day',
    reads: [t.person, t.lineage],
    writes: [t.vita],
    streams: [],
    run(ctx) {
      const vita = ctx.store(t.vita);
      const persons = ctx.store(t.person);
      const lc = lineageCols(ctx, t);
      const hunger = persons.columns.hunger;
      const stunting = vita.columns.stunting;
      vita.forEach((id, vi) => {
        const born = lc.birthTick[idIndex(vita.columns.lineage[vi]!)]!;
        const age = ageYears(born, ctx.tick);
        const stage = atAge(t.tables.stageOfAge, age);
        if (ctx.tick >= 24) {
          const before = atAge(t.tables.stageOfAge, ageYears(born, ctx.tick - 24));
          if (before !== stage)
            ctx.emit({
              type: 'life.stage',
              actors: [id],
              payload: { stage: t.life.lifecycle.stages[stage]!.id, age },
            });
        }
        if (
          !works[stage] &&
          stage <= 2 &&
          hunger[idIndex(id)]! > st.hungerAbove &&
          stunting[vi]! < st.maxPenalty
        )
          stunting[vi] = stunting[vi]! + 1;
      });
    },
  };
}
