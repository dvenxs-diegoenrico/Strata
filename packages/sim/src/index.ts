// Public API of @strata/sim (pure simulation core).
export { Hasher, hashBytes } from './kernel/hash';
export { BinaryReader, BinaryWriter, SnapshotError } from './kernel/snapshot/binary';
export { Rng } from './kernel/rng/rng';
export { RngStreams } from './kernel/rng/streams';
export { EntityAllocator } from './kernel/entity/allocator';
export { MAX_ENTITIES, idGen, idIndex, makeId } from './kernel/entity/entityId';
export type { EntityId } from './kernel/entity/entityId';
export { ComponentStore } from './kernel/store/componentStore';
export { ResourceStore } from './kernel/store/resourceStore';
export type { ColumnSpec, Dtype } from './kernel/store/columns';
export {
  CAL,
  cadenceFlags,
  flagsHas,
  isAgentDay,
  toCalendar,
  ticksForDays,
  ticksForYears,
} from './kernel/clock/calendar';
export type { Cadence, CalendarParts } from './kernel/clock/calendar';
export { SPEEDS, TimeController } from './kernel/clock/timeControl';
export { EventBus } from './kernel/events/eventBus';
export type { EmitSpec, EventId, GameEvent, Payload } from './kernel/events/event';
export { CommandLog, parseCommandLog } from './kernel/commands/commandLog';
export { defineCommand } from './kernel/commands/command';
export type { Command, CommandDef, CommandResult } from './kernel/commands/command';
export { defineResource, defineStore } from './kernel/world/tokens';
export { defineGrid } from './kernel/world/tokens';
export type { GridToken, ResourceToken, StoreToken } from './kernel/world/tokens';
export { GridStore } from './kernel/store/gridStore';
export { World } from './kernel/world/world';
export type { WorldSchema } from './kernel/world/world';
export type { SimConfig, WorldConfig } from './kernel/world/worldConfig';
export { Pipeline } from './kernel/pipeline/pipeline';
export type { System, SystemContext } from './kernel/pipeline/system';
export { Simulation } from './kernel/simulation';
export type { SimDefinition, SimOptions } from './kernel/simulation';
export { createDemoDefinition } from './demo/demoPipeline';
export type { DemoTokens } from './demo/demoSchema';
export {
  Ledger,
  LEDGER_EVENT_TYPES,
  ledgerOf,
  ledgerOfWorld,
  ledgerResource,
  ledgerSchemaPart,
  walletStore,
} from './kernel/ledger/ledger';
export { createEconomyDefinition } from './economy/definition';
export { parseEconomyData } from './economy/dataSchemas';
export type { EconomyData, EconomyParams, Good } from './economy/dataSchemas';
export { summarizeEconomy } from './economy/summary';
export type { EconomySummary } from './economy/summary';
export type { EconomyTokens } from './economy/schema';
export { createWorldDefinition } from './world/definition';
export { parseWorldData } from './world/dataSchemas';
export type { WorldData, WorldParams } from './world/dataSchemas';
export { generateMap, townName } from './world/mapgen';
export type { MapData, TownSite } from './world/mapgen';
export { summarizeWorld } from './world/summary';
export type { TownSummary, WorldSummary } from './world/summary';
export { buildChronicle } from './world/chronicle';
export { renderMap } from './world/render';
export type { WorldTokens } from './world/schema';
export { createLifeDefinition } from './mind/definition';
export type { LifeTokens } from './mind/definition';
export { parseMindData } from './mind/dataSchemas';
export type { MindData } from './mind/dataSchemas';
export { summarizeMind } from './mind/summary';
export type { MindSummary } from './mind/summary';
export { compileMind } from './mind/compiled';
export type { CompiledMind } from './mind/compiled';
export { drawMind, GENESIS_STREAM } from './mind/genesis';
export { chooseVerb, newAgentView, scoreVerb } from './mind/utility';
export { gatherCandidates } from './mind/verbIndex';
export { listOpinions, opinionOf } from './mind/opinions';
export { OWN_NEED_IDS, TRAIT_IDS, VALUE_IDS } from './mind/dataSchemas';
export { GENE_IDS, STAGE_IDS, parseLifecycleData, stageOf } from './lifecycle/dataSchemas';
export type { GeneParams, LifecycleData, LifecycleParams, StageId } from './lifecycle/dataSchemas';
export { TIER_IDS } from './lifecycle/medicineData';
export type { MedicineData } from './lifecycle/medicineData';
export { CAUSE_KINDS, REQUIRED_CAUSES, parseMortalityData } from './lifecycle/mortalityData';
export type { MortalityData } from './lifecycle/mortalityData';
export { parseLifeData } from './lifecycle/lifeData';
export type { LifeData } from './lifecycle/lifeData';
export { PPM, applyEfficacy, hazardPpmPerDay, modify, roll } from './lifecycle/hazard';
export { drawFounderGenes, expressed, inheritGenes } from './lifecycle/genes';
export type { GeneId, GeneRow } from './lifecycle/genes';
export { DEATH_EVENT_TYPES, LIFE_EVENT_TYPES, createLifeTokens } from './lifecycle/schema';
export { DEATH_ACCESS, killPerson } from './lifecycle/death';
export type { DeathData, DeathMindTokens, DeathWorldTokens } from './lifecycle/death';
export { permilleOf, settleEstate, settleHousehold, splitShares } from './lifecycle/estate';
export type { Deceased, EstateSettlement, EstateWorldTokens, HeirClass } from './lifecycle/estate';
export { familyView } from './lifecycle/kinship';
export type { Family } from './lifecycle/kinship';
export { fallbackGuardian, kinGuardian, placeOrphans } from './lifecycle/guardians';
export { LIFE_GENESIS_STREAM, NO_BIRTH_TICK, seedLineage } from './lifecycle/genesis';
export { addHouse, houseOfChild } from './lifecycle/houses';
export { drawChildMind } from './lifecycle/childMind';
export { agingSystem } from './lifecycle/systems/aging';
export { medicineSystem } from './lifecycle/systems/medicine';
export {
  efficacyPermille,
  staffedPermille,
  tierForKnowledge,
  townCarePermille,
} from './lifecycle/medicine';
export { lineageCensusSystem } from './lifecycle/systems/lineageCensus';
export { lineageHungerSystem } from './lifecycle/systems/lineageHunger';
export type { LifeTokens as LineageLifeTokens } from './lifecycle/schema';
export {
  EPOCH_TICKS,
  addLineage,
  ageYears,
  ancestorsOf,
  childrenOf,
  generationDepth,
  longestDescent,
} from './lifecycle/lineage';
export type { LineageInit, LineageStore } from './lifecycle/lineage';
export { createLineageDefinition, lineageInit, lineageSystems } from './lifecycle/definition';
export type { LineageHooks } from './lifecycle/definition';
export {
  ORDER_SLOTS,
  PLAYER_EVENT_TYPES,
  chooseCommand,
  createPlayableDefinition,
  createPlayerTokens,
} from './lifecycle/playable';
export type { PlayableTokens, PlayerTokens } from './lifecycle/playable';
export type { DecideOverride } from './mind/systems/decide';
export type { HarvestCauses } from './world/systems/production';
export { createLineageTokens, lineageSchema } from './lifecycle/tokens';
export type { LineageTokens } from './lifecycle/tokens';
export { compileLifeTables, dailyPpmFromYearlyPermille } from './lifecycle/tables';
export type { LifeTables } from './lifecycle/tables';
export {
  houseRows,
  lineageChronicle,
  renderDemography,
  renderHouses,
  renderTree,
  summarizeLife,
} from './lifecycle/demography';
export type { HouseRow, LifeSummary } from './lifecycle/demography';
