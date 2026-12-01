import { describe, expect, it } from 'vitest';
import { parseEconomyData } from './dataSchemas';

const goods = [{ id: 'grain', name: 'Grain', tier: 'raw', nutrition: 1, spoilPermillePerDay: 2 }];
const economy = {
  staple: 'grain',
  scenario: { households: 5, householdSize: 4 },
  production: { maxOutputPerDay: 330, halfSaturationWorkers: 100 },
  pricing: {
    minPrice: 5,
    initialPrice: 10,
    maxPrice: 1000,
    stepPercent: 8,
    lowStockDays: 3,
    highStockDays: 10,
  },
  wages: { firmReserve: 2000, payoutDivisor: 7 },
  hunger: { perDayUnfed: 25, recoverPerDayFed: 50, starveAt: 100 },
  endowment: { householdCoins: 400, firmCoins: 4000, firmGrain: 600 },
};

describe('economy data schemas', () => {
  it('accepts valid data', () => {
    const d = parseEconomyData(goods, economy);
    expect(d.goods[0]!.id).toBe('grain');
    expect(d.economy.scenario.households).toBe(5);
  });
  it('rejects malformed content with a path to the problem', () => {
    const clone = () =>
      JSON.parse(JSON.stringify(economy)) as Record<string, Record<string, unknown>>;
    const bad = clone();
    bad.production!.maxOutputPerDay = -1;
    expect(() => parseEconomyData(goods, bad)).toThrow(/maxOutputPerDay/);
    const frac = clone();
    frac.scenario!.households = 2.5;
    expect(() => parseEconomyData(goods, frac)).toThrow();
    const missing = clone();
    delete missing.hunger;
    expect(() => parseEconomyData(goods, missing)).toThrow(/hunger/);
    expect(() => parseEconomyData(goods, { ...economy, surprise: 1 })).toThrow();
    expect(() => parseEconomyData([{ ...goods[0]!, tier: 'magic' }], economy)).toThrow(/tier/);
    expect(() => parseEconomyData([{ ...goods[0]!, id: 'Bad Id' }], economy)).toThrow();
    expect(() => parseEconomyData([...goods, goods[0]], economy)).toThrow(/duplicate/i);
    expect(() => parseEconomyData([], economy)).toThrow();
  });
  it('cross-checks references: staple must exist and be edible; thresholds must be coherent', () => {
    expect(() => parseEconomyData(goods, { ...economy, staple: 'bread' })).toThrow(/staple/);
    expect(() => parseEconomyData([{ ...goods[0]!, nutrition: 0 }], economy)).toThrow(/staple/);
    const incoherent = {
      ...economy,
      pricing: { ...economy.pricing, lowStockDays: 12, highStockDays: 10 },
    };
    expect(() => parseEconomyData(goods, incoherent)).toThrow(/lowStockDays/);
    const noStarve = {
      ...economy,
      hunger: { perDayUnfed: 25, recoverPerDayFed: 50, starveAt: 10 },
    };
    expect(() => parseEconomyData(goods, noStarve)).toThrow(/starveAt/);
    const belowFloor = { ...economy, pricing: { ...economy.pricing, minPrice: 20 } };
    expect(() => parseEconomyData(goods, belowFloor)).toThrow(/minPrice/);
  });
});
