import type { Dtype } from '../kernel/store/columns';
import { defineResource, defineStore } from '../kernel/world/tokens';
import type { Good } from './dataSchemas';

/** Store/resource tokens for the M2 economy. `inventory` has one f64 column per good in goods.json. */
export function createEconomyTokens(goods: readonly Good[]) {
  const inventorySpec: Record<string, Dtype> = {};
  for (const g of goods) inventorySpec[g.id] = 'f64';
  return {
    person: defineStore('person', {
      household: 'f64',
      hunger: 'u8',
      employed: 'u8',
      lastEvent: 'f64',
    } as const),
    household: defineStore('household', { members: 'u16', fed: 'u16', wageDue: 'f64' } as const),
    firm: defineStore('firm', { price: 'f64' } as const),
    inventory: defineStore('inventory', inventorySpec),
    economy: defineResource('economy', {
      firm: 'f64',
      treasury: 'f64',
      harvestPermille: 'u32',
      starved: 'u32',
      unitsSold: 'f64',
      unitsDemanded: 'f64',
      lastReviewStock: 'f64',
      totalUnitsSold: 'f64',
    } as const),
  };
}
export type EconomyTokens = ReturnType<typeof createEconomyTokens>;

export const ECONOMY_EVENT_TYPES = [
  'person.hungry',
  'person.starved',
  'household.dissolved',
  'economy.harvest_changed',
] as const;
