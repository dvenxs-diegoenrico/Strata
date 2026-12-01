import { compileMind, type CompiledMind } from '../mind/compiled';
import type { MindData } from '../mind/dataSchemas';
import { createMindTokens, type MindTokens } from '../mind/schema';
import type { WorldData } from '../world/dataSchemas';
import { createWorldTokens, type WorldTokens } from '../world/schema';
import type { LifeData } from './lifeData';
import { createLifeTokens, type LifeTokens } from './schema';
import { compileLifeTables, type LifeTables } from './tables';

/**
 * Every token of the M5 lineage world in one bag: the M3 world, the M4 mind, the M5 life stores,
 * plus the compiled (read-only) mind and life tables and the raw life data. Systems take this type.
 */
export type LineageTokens = WorldTokens &
  MindTokens &
  LifeTokens & {
    readonly compiled: CompiledMind;
    readonly life: LifeData;
    readonly tables: LifeTables;
  };

export function createLineageTokens(
  data: WorldData,
  mind: MindData,
  life: LifeData,
): LineageTokens {
  const w = data.world;
  const compiled = compileMind(mind);
  const tables = compileLifeTables(life);
  return {
    ...createWorldTokens(data.goods, w.map.width * w.map.height),
    ...createMindTokens(compiled.verbIds),
    ...createLifeTokens(tables.causeIds, tables.illnessIds),
    compiled,
    life,
    tables,
  };
}
