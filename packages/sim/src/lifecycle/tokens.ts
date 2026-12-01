import { ledgerSchemaPart } from '../kernel/ledger/ledger';
import { ECONOMY_EVENT_TYPES } from '../economy/schema';
import { MIND_EVENT_TYPES } from '../mind/schema';
import { WORLD_EVENT_TYPES } from '../world/schema';
import { DEATH_EVENT_TYPES, LIFE_EVENT_TYPES } from './schema';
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
    /**
     * People a town supports per unit of grain `capacity`, permille: the M3 founding density
     * (households per land point x household size / grain per point). Turns capacity into a head count.
     */
    readonly peoplePerCapacityPermille: number;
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
    peoplePerCapacityPermille: Math.max(
      1,
      Math.floor(
        (w.population.householdsPer1000LandPoints * w.population.householdSize * 1000) /
          Math.max(1, w.production.grainPerPointPermille),
      ),
    ),
  };
}

/** Every store/resource of the lineage world, in a fixed order. */
export function lineageSchema(t: LineageTokens, extraEvents: readonly string[] = []) {
  return {
    stores: [
      ...ledgerSchemaPart.stores,
      t.person,
      t.household,
      t.residence,
      t.town,
      t.inventory,
      t.mind,
      t.psyche,
      t.lineage,
      t.vita,
      t.kin,
      t.condition,
      t.house,
      t.townHealth,
    ],
    resources: [
      ...ledgerSchemaPart.resources,
      t.economy,
      t.climate,
      t.tally,
      t.medicine,
      t.lifeTally,
    ],
    grids: [t.tiles],
    eventTypes: [
      ...ledgerSchemaPart.eventTypes,
      ...ECONOMY_EVENT_TYPES,
      ...WORLD_EVENT_TYPES,
      ...MIND_EVENT_TYPES,
      ...LIFE_EVENT_TYPES,
      ...DEATH_EVENT_TYPES,
      ...extraEvents,
    ],
    commands: [],
    invariants: ledgerSchemaPart.invariants ?? [],
  };
}
