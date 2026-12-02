import type { EntityId } from '../kernel/entity/entityId';
import type { SystemContext } from '../kernel/pipeline/system';
import { ALL_STAGES } from '../mind/compiled';
import type { DecideGate } from '../mind/systems/decide';
import { ageYears } from './lineage';
import { atAge } from './tables';
import type { LineageTokens } from './tokens';

/** The decision gate of the lineage world: people choose only among the verbs open to their life stage. */
export function lifeStageGate(t: LineageTokens): DecideGate {
  let workStages = 0;
  t.life.lifecycle.stages.forEach((st, i) => {
    if (st.works) workStages |= 1 << i;
  });
  return {
    reads: [t.vita, t.lineage],
    workStages,
    stageBit(ctx: SystemContext, person: EntityId): number {
      const vita = ctx.store(t.vita);
      if (!vita.has(person)) return ALL_STAGES;
      const born = ctx.store(t.lineage).get(vita.get(person, 'lineage') as EntityId, 'birthTick');
      return 1 << atAge(t.tables.stageOfAge, ageYears(born, ctx.tick));
    },
  };
}
