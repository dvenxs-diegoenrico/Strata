import type { System } from '../../kernel/pipeline/system';
import type { WorldTokens } from '../../world/schema';
import type { LifecycleData } from '../dataSchemas';
import { EPOCH_TICKS, YEAR_TICKS } from '../lineage';
import { idIndex } from '../../kernel/entity/entityId';
import type { LifeTokens } from '../schema';
import { at, colOf } from './at';

const DAY = 24;

/**
 * Daily aging (spec 5.1, 5.3).
 * - Stage change: derived from the stored birth tick, not a stored stage. The day-cadence run at tick T is the
 *   birthday run when the person's last birthday fell within the 24 ticks ending at T, i.e.
 *   `(T + EPOCH - stored) % YEAR < 24`. A stage start age equal to the new age emits `life.stage` once. Genesis
 *   (tick 0) is skipped, so founders get no stage event.
 * - Childhood stunting: while a person is younger than the first working stage, each day with household-level
 *   `hunger` above `genes.stunting.hungerAbove` adds one point to `vita.stunting`, capped at `maxPenalty`.
 *   Stunting only lowers EXPRESSED genes (`expressed`); the stored lineage genes are never changed.
 * Employment is not touched here (the census is the gate).
 */
export function agingSystem(
  t: LifeTokens,
  wt: Pick<WorldTokens, 'person'>,
  d: Pick<LifecycleData, 'lifecycle' | 'genes'>,
): System {
  const stages = d.lifecycle.stages;
  const firstWorking = stages.find((s) => s.works)?.startAge ?? 0;
  const { hungerAbove, maxPenalty } = d.genes.stunting;
  return {
    name: 'life.aging',
    cadence: 'day',
    reads: [t.lineage, wt.person],
    writes: [t.vita],
    streams: [],
    run(ctx) {
      const persons = ctx.store(wt.person);
      const vita = ctx.store(t.vita);
      const lineage = ctx.store(t.lineage);
      const { hunger } = persons.columns;
      const { lineage: link, stunting } = vita.columns;
      const birthTick = colOf(lineage.columns, 'birthTick');
      persons.forEachIndex((i) => {
        const elapsed = ctx.tick + EPOCH_TICKS - at(birthTick, idIndex(at(link, i)));
        const age = Math.floor(elapsed / YEAR_TICKS);
        if (age < firstWorking && at(hunger, i) > hungerAbove && at(stunting, i) < maxPenalty) {
          stunting[i] = at(stunting, i) + 1;
        }
        if (ctx.tick === 0 || age === 0 || elapsed % YEAR_TICKS >= DAY) return;
        const stage = stages.find((s) => s.startAge === age);
        if (stage === undefined) return;
        ctx.emit({
          type: 'life.stage',
          actors: [persons.idAt(i)],
          payload: { stage: stage.id, age },
          label: 'birthday',
        });
      });
    },
  };
}
