import type { System } from '../../kernel/pipeline/system';
import type { CompiledMind } from '../compiled';
import type { WorldParams } from '../../world/dataSchemas';
import { OWN_NEED_IDS } from '../dataSchemas';
import type { MindTokens } from '../schema';
import type { WorldTokens } from '../../world/schema';

/**
 * Daily: every need decays by its rate; mood is the mean of the needs minus the pain of hunger.
 * Runs before decisions so a person decides on today's feelings.
 */
export function needsSystem(
  c: CompiledMind,
  t: WorldTokens & MindTokens,
  world: Pick<WorldParams, 'hunger'>,
): System {
  const decay = OWN_NEED_IDS.map((id) => c.data.params.needs[id].decayPerDay);
  return {
    name: 'mind.needs',
    cadence: 'day',
    reads: [t.person],
    writes: [t.psyche],
    streams: [],
    run(ctx) {
      const psyche = ctx.store(t.psyche);
      const hunger = ctx.store(t.person).columns.hunger;
      const cols = psyche.columns;
      const levels = OWN_NEED_IDS.map((id) => cols[id] as Uint8Array);
      const hungerPain = 255 / world.hunger.starveAt;
      psyche.forEachIndex((i) => {
        let sum = 0;
        for (let k = 0; k < levels.length; k++) {
          const next = Math.max(0, levels[k]![i]! - decay[k]!);
          levels[k]![i] = next;
          sum += next;
        }
        const mean = Math.trunc(sum / levels.length);
        cols.mood![i] = Math.max(0, Math.min(255, mean - Math.trunc(hunger[i]! * hungerPain)));
      });
    },
  };
}
