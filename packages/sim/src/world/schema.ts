import { createEconomyTokens } from '../economy/schema';
import { defineGrid, defineResource, defineStore } from '../kernel/world/tokens';
import type { Good } from '../economy/dataSchemas';

/** Tokens for the M3 world. Persons, households, inventory and the economy resource are shared with M2. */
export function createWorldTokens(goods: readonly Good[], tileCount: number) {
  const eco = createEconomyTokens(goods);
  return {
    person: eco.person,
    household: eco.household,
    inventory: eco.inventory,
    economy: eco.economy,
    /** A town is also its farm cooperative and market: it has a wallet, a grain inventory and a posted price. */
    town: defineStore('town', {
      ordinal: 'u8',
      tile: 'u32',
      /** Maximum grain output per harvest day at saturation (from the land it claims). */
      capacity: 'f64',
      /** This year's weather x climate yield factor, per-mille. */
      yield: 'u16',
      /** Forced-harvest lever (tests, Lab mutators), per-mille. */
      lever: 'u16',
      price: 'f64',
      workers: 'u32',
      population: 'u32',
      harvested: 'f64',
      unitsSold: 'f64',
      unitsDemanded: 'f64',
      lastReviewStock: 'f64',
      spike: 'u8',
      lastWeather: 'f64',
      lastHarvest: 'f64',
    } as const),
    residence: defineStore('residence', { town: 'f64' } as const),
    climate: defineResource('climate', {
      phaseDays: 'u32',
      periodDays: 'u32',
      enso: 'u16',
    } as const),
    tiles: defineGrid(
      'tiles',
      {
        elevation: 'u8',
        temperature: 'u8',
        rainfall: 'u8',
        biome: 'u8',
        fertility: 'u8',
        town: 'u8',
      } as const,
      tileCount,
    ),
  };
}
export type WorldTokens = ReturnType<typeof createWorldTokens>;

export const WORLD_EVENT_TYPES = [
  'weather.year',
  'harvest.result',
  'market.price_spike',
  'market.price_normalised',
  'climate.cycle',
  'world.harvest_changed',
] as const;

/** Doubling steps above the cost floor: 0 below 2x, 1 for 2x..4x, ... */
export function priceLevel(price: number, minPrice: number): number {
  let level = 0;
  let threshold = minPrice * 2;
  while (price >= threshold && level < 30) {
    level++;
    threshold *= 2;
  }
  return level;
}
