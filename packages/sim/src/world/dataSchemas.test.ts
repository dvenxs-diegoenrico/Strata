import { describe, expect, it } from 'vitest';
import { parseWorldData } from './dataSchemas';
import { goodsFixture, namesFixture, terrainFixture, worldFixture } from './fixtures';

const clone = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T;
const parse = (
  over: { goods?: unknown; terrain?: unknown; world?: unknown; names?: unknown } = {},
) =>
  parseWorldData(
    over.goods ?? goodsFixture,
    over.terrain ?? terrainFixture,
    over.world ?? worldFixture,
    over.names ?? namesFixture,
  );

describe('world data schemas', () => {
  it('accepts valid data and assigns biome ids starting after the reserved ocean', () => {
    const d = parse();
    expect(d.terrain.biomes.map((b) => b.id)).toEqual(['mountain', 'desert', 'plains']);
    expect(d.world.map.width).toBe(32);
  });
  it('rejects malformed content with a path to the problem', () => {
    const w = clone(worldFixture) as unknown as Record<string, Record<string, unknown>>;
    w.map!.width = 0;
    expect(() => parse({ world: w })).toThrow(/width/);
    const noPop = clone(worldFixture) as Record<string, unknown>;
    delete noPop.population;
    expect(() => parse({ world: noPop })).toThrow(/population/);
    expect(() => parse({ world: { ...worldFixture, extra: 1 } })).toThrow();
    const t = clone(terrainFixture);
    t.biomes[0]!.height = [200, 100];
    expect(() => parse({ terrain: t })).toThrow(/height/);
    const t2 = clone(terrainFixture);
    t2.biomes[1]!.id = 'Bad Id';
    expect(() => parse({ terrain: t2 })).toThrow();
    const t3 = clone(terrainFixture);
    t3.biomes[1]!.id = 'mountain';
    expect(() => parse({ terrain: t3 })).toThrow(/duplicate/i);
  });
  it('glyphs must be unique and not collide with ocean or town digits', () => {
    const t = clone(terrainFixture);
    t.biomes[1]!.glyph = 'M';
    expect(() => parse({ terrain: t })).toThrow(/glyph/);
    const t2 = clone(terrainFixture);
    t2.biomes[1]!.glyph = '~';
    expect(() => parse({ terrain: t2 })).toThrow(/glyph/);
    const t3 = clone(terrainFixture);
    t3.biomes[1]!.glyph = '5';
    expect(() => parse({ terrain: t3 })).toThrow(/glyph/);
  });
  it('requires a catch-all final biome so every tile classifies', () => {
    const t = clone(terrainFixture);
    t.biomes[2]!.rainfall = [0, 200];
    expect(() => parse({ terrain: t })).toThrow(/catch-all/);
    const none = { biomes: [] };
    expect(() => parse({ terrain: none })).toThrow();
  });
  it('cross-checks thresholds and references', () => {
    const w = clone(worldFixture);
    w.pricing.lowSafetyDays = 200;
    expect(() => parse({ world: w })).toThrow(/lowSafetyDays/);
    const w2 = clone(worldFixture);
    w2.pricing.granaryDays = 100;
    expect(() => parse({ world: w2 })).toThrow(/granaryDays/);
    const w3 = clone(worldFixture);
    w3.staple = 'bread';
    expect(() => parse({ world: w3 })).toThrow(/staple/);
    const w4 = clone(worldFixture);
    w4.climate.minCycleYears = 9;
    expect(() => parse({ world: w4 })).toThrow(/cycle/i);
    const w5 = clone(worldFixture);
    w5.hunger.starveAt = 3;
    expect(() => parse({ world: w5 })).toThrow(/starveAt/);
    const w8 = clone(worldFixture);
    w8.pricing.minPrice = 10;
    w8.pricing.initialPrice = 10;
    expect(() => parse({ world: w8 })).toThrow(/minPrice/);
    const w6 = clone(worldFixture);
    w6.season.harvestMonths = 13;
    expect(() => parse({ world: w6 })).toThrow();
    const w7 = clone(worldFixture);
    w7.map.towns.count = 5000;
    expect(() => parse({ world: w7 })).toThrow(/towns/);
  });
  it('needs at least one prefix and suffix', () => {
    expect(() => parse({ names: { prefixes: [], suffixes: ['x'] } })).toThrow();
  });
});
