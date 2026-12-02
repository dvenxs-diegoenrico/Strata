import type { Dtype } from '../kernel/store/columns';
import { defineResource, defineStore } from '../kernel/world/tokens';
import { GENE_IDS } from './dataSchemas';

/**
 * Tokens for the M5 lineage world (spec 5.2). Column dtypes are kept small on purpose: every store
 * allocates its columns for the full entity capacity (default 65_536 entities).
 * - `lineage`: permanent archive, one entity per person ever born, never despawned (its EntityId is the lineage id).
 * - `vita`/`kin`/`condition`: components on living persons.  `house`: one entity per family house.
 * - `townHealth`: on towns.  `medicine`/`lifeTally`: resources.
 */
export function createLifeTokens(causeIds: readonly string[], illnessIds: readonly string[]) {
  const lineageSpec: Record<string, Dtype> = {
    mother: 'f64',
    father: 'f64',
    /** Stored as real birth tick + EPOCH_TICKS (see lineage.ts) so founders can be born before tick 0. */
    birthTick: 'f64',
    /** 0 while alive. */
    deathTick: 'f64',
    /** 0 = alive, otherwise cause index + 1. */
    cause: 'u8',
    house: 'f64',
    /** 0 female, 1 male. */
    sex: 'u8',
    /** Tick of the first marriage, stored like birthTick (real tick + EPOCH_TICKS); 0 = never married. */
    firstMarriage: 'f64',
  };
  for (const g of GENE_IDS) lineageSpec[g] = 'u8';

  const tallySpec: Record<string, Dtype> = {
    births: 'f64',
    deaths: 'f64',
    marriages: 'f64',
    widowed: 'f64',
    orphaned: 'f64',
    capBlocked: 'f64',
    extinctHouses: 'f64',
    /** Tick a capacity block began (births stop near entity capacity), 0 = not blocked: one event per episode. */
    capBlockedSince: 'f64',
  };
  for (const c of causeIds) tallySpec[`died_${c}`] = 'f64';
  for (const c of illnessIds) tallySpec[`sick_${c}`] = 'f64';

  return {
    lineage: defineStore('lineage', lineageSpec),
    vita: defineStore('vita', {
      lineage: 'f64',
      practice: 'u8',
      impairment: 'u8',
      stunting: 'u8',
      lastBirthTick: 'f64',
    }),
    /**
     * `spouse`: the spouse's person entity id (0 = none). `pregnantUntil`: real tick of the birth (0 = not
     * pregnant). `unbornFather`: the father's LINEAGE id (permanent archive record, written at conception),
     * not his person id, so it stays valid if he dies before the birth (posthumous child keeps father/house).
     * `marriage`: the current marriage's `life.marriage` event id (0 = unknown, e.g. married at genesis), the
     * cause of a conception. `conceived`: the running pregnancy's `life.conceived` event id, the birth's cause.
     * (Own columns: the shared persons.lastEvent is overwritten by other systems.)
     */
    kin: defineStore('kin', {
      spouse: 'f64',
      pregnantUntil: 'f64',
      unbornFather: 'f64',
      marriage: 'f64',
      conceived: 'f64',
    }),
    condition: defineStore('condition', {
      illness: 'u8',
      severity: 'u8',
      since: 'f64',
      /** The `life.sick` event id: cause of the recovery or death (the shared persons.lastEvent is overwritten). */
      onset: 'f64',
    }),
    house: defineStore('house', {
      name: 'u16',
      founder: 'f64',
      members: 'u16',
      peakMembers: 'u16',
      wealth: 'f64',
      status: 'u8',
      extinctTick: 'f64',
      /** The `person.died` event and lineage id of the latest member death: the cause of `life.houseExtinct`. */
      lastDeath: 'f64',
      lastMember: 'f64',
    }),
    /** sanitation is signed permille (crowded, insanitary towns go negative). */
    townHealth: defineStore('town_health', { sanitation: 'i16', careCapacity: 'u16' }),
    medicine: defineResource('medicine', { techTier: 'u8', knowledge: 'f64' }),
    lifeTally: defineResource('life_tally', tallySpec),
  };
}
export type LifeTokens = ReturnType<typeof createLifeTokens>;

export const LIFE_EVENT_TYPES = [
  'person.died',
  'life.birth',
  'life.marriage',
  'life.stage',
  'life.sick',
  'life.recovered',
  'life.impaired',
  'life.houseExtinct',
  'life.techTier',
  'life.capBlocked',
  'life.bereaved',
  'life.conceived',
  'life.rejected',
] as const;

/**
 * Event types emitted by `killPerson` beyond LIFE_EVENT_TYPES (kept separate so that list stays pinned):
 * a mother dying pregnant loses the unborn child; an orphan is taken in by a guardian household.
 * A lineage world registers both lists (plus ECONOMY_EVENT_TYPES for `household.dissolved`).
 */
export const DEATH_EVENT_TYPES = ['life.pregnancyLost', 'life.fostered'] as const;
