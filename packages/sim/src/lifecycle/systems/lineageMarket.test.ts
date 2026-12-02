import { describe, expect, it } from 'vitest';
import type { EntityId } from '../../kernel/entity/entityId';
import { ledgerOfWorld } from '../../kernel/ledger/ledger';
import { daysUntilHarvest } from '../../world/climate';
import { parseWorldData } from '../../world/dataSchemas';
import { goodsFixture, namesFixture, terrainFixture, worldFixture } from '../../world/fixtures';
import type { Builder } from '../testWorld';
import { runDays, testLifeData, testTokens } from '../testWorld';
import { lineageMarketSystem } from './lineageMarket';

const data = parseWorldData(goodsFixture, terrainFixture, worldFixture, namesFixture);
const staple = data.goods.find((g) => g.id === data.world.staple)!;
const t = testTokens();
const life = testLifeData();
const sys = lineageMarketSystem(t, t, life.lifecycle, staple, data.world.season);

/** One market day (tick 0, price 10 from the builder) with `stock` grain in the town. */
function market(stock: number, build: (b: Builder) => EntityId[]) {
  const hs: EntityId[] = [];
  const sim = runDays(
    t,
    (b) => {
      b.world.store(t.inventory).set(b.town, staple.id, stock);
      hs.push(...build(b));
    },
    [sys],
    1,
    { verify: true },
  );
  const HH = sim.world.store(t.household);
  const town = sim.world.store(t.town);
  let townId = 0 as EntityId;
  town.forEach((id) => (townId = id));
  return { sim, hs, HH, town, townId, ledger: ledgerOfWorld(sim.world) };
}

/** An adult (30), a child (8) and an infant (2): rations 1000 + 600 + 300 = 1900 permille. */
const family = (b: Builder, coins: number): EntityId => {
  const hh = b.household(coins);
  b.person(hh, 30);
  b.person(hh, 8);
  b.person(hh, 2);
  return hh;
};

describe('lineageMarketSystem', () => {
  it('buys the household ration in adult equivalents and records fed in ration permille', () => {
    const { hs, HH, town, townId, ledger } = market(10_000, (b) => [family(b, 1000)]);
    const hh = hs[0]!;
    // need = ceil(1900 / 1000 / nutrition 1) = 2 units at price 10
    expect(HH.get(hh, 'fed')).toBe(1900);
    expect(ledger.balance(hh)).toBe(980);
    expect(town.get(townId, 'unitsDemanded')).toBe(2);
    expect(town.get(townId, 'unitsSold')).toBe(2);
  });

  it('a household that can afford one unit feeds 1000 permille of its 1900', () => {
    const { hs, HH, ledger } = market(10_000, (b) => [family(b, 15)]);
    expect(HH.get(hs[0]!, 'fed')).toBe(1000);
    expect(ledger.balance(hs[0]!)).toBe(5);
  });

  it('granary rationing applies to the ration-weighted need', () => {
    const wait = daysUntilHarvest(0, data.world.season);
    expect(wait).toBeGreaterThan(0);
    // two families want 2 units each; 10 in stock: cap = ceil(2 * 10 / (4 * wait)) = 1 unit each
    const { hs, HH, town, townId } = market(10, (b) => [family(b, 1000), family(b, 1000)]);
    expect(HH.get(hs[0]!, 'fed')).toBe(1000);
    expect(HH.get(hs[1]!, 'fed')).toBe(1000);
    expect(town.get(townId, 'unitsDemanded')).toBe(4);
    expect(town.get(townId, 'unitsSold')).toBe(2);
  });

  it('adults only: identical to one ration per head', () => {
    const { hs, HH, ledger } = market(10_000, (b) => {
      const hh = b.household(100);
      b.person(hh, 25);
      b.person(hh, 40);
      return [hh];
    });
    expect(HH.get(hs[0]!, 'fed')).toBe(2000);
    expect(ledger.balance(hs[0]!)).toBe(80);
  });
});
