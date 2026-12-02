import { describe, expect, it } from 'vitest';
import { parseWorldData } from './dataSchemas';
import { goodsFixture, namesFixture, terrainFixture, worldFixture } from './fixtures';
import { hexDistance } from './hex';
import { generateMap, townName } from './mapgen';

const data = parseWorldData(goodsFixture, terrainFixture, worldFixture, namesFixture);
const gen = (seed: number) => generateMap(seed, data);

const digest = (m: ReturnType<typeof gen>): string => {
  let h = 0;
  for (const col of [m.elevation, m.temperature, m.rainfall, m.biome, m.fertility, m.town]) {
    for (let i = 0; i < col.length; i++) h = (Math.imul(h, 31) + col[i]!) | 0;
  }
  for (const t of m.towns) h = (Math.imul(h, 31) + t.tile + t.landPoints) | 0;
  return (h >>> 0).toString(16);
};

describe('map generation (pure function of the seed)', () => {
  it('is deterministic and different seeds differ', () => {
    expect(digest(gen(42))).toBe(digest(gen(42)));
    expect(digest(gen(42))).not.toBe(digest(gen(43)));
  });
  it('has the configured size, valid ranges and valid biome indexes', () => {
    const m = gen(7);
    const n = data.world.map.width * data.world.map.height;
    for (const col of [m.elevation, m.temperature, m.rainfall, m.biome, m.fertility, m.town])
      expect(col.length).toBe(n);
    for (let i = 0; i < n; i++) {
      expect(m.biome[i]).toBeLessThanOrEqual(data.terrain.biomes.length);
      expect(m.fertility[i]).toBeLessThanOrEqual(100);
    }
  });
  it('sea level hits the requested land fraction (+/- 3%) and ocean tiles have no fertility', () => {
    for (const seed of [1, 2, 3, 99]) {
      const m = gen(seed);
      let sea = 0;
      for (let i = 0; i < m.biome.length; i++) {
        if (m.biome[i] === 0) {
          sea++;
          expect(m.fertility[i]).toBe(0);
        }
      }
      expect(
        Math.abs((sea * 100) / m.biome.length - data.world.map.seaPercent),
      ).toBeLessThanOrEqual(3);
    }
  });
  it('places towns on land, spaced apart, each with enough land to feed its people', () => {
    for (const seed of [1, 2, 3, 42, 99]) {
      const m = gen(seed);
      expect(m.towns.length).toBeGreaterThanOrEqual(1);
      expect(m.towns.length).toBeLessThanOrEqual(data.world.map.towns.count);
      for (const t of m.towns) {
        expect(m.biome[t.tile]).toBeGreaterThan(0);
        expect(t.landPoints).toBeGreaterThanOrEqual(data.world.map.towns.minLandPoints);
        expect(m.town[t.tile]).toBe(t.index + 1);
      }
      for (let a = 0; a < m.towns.length; a++) {
        for (let b = a + 1; b < m.towns.length; b++) {
          expect(
            hexDistance(m.towns[a]!.tile, m.towns[b]!.tile, data.world.map.width),
          ).toBeGreaterThanOrEqual(data.world.map.towns.minSpacing);
        }
      }
    }
  });
  it('assigns each claimed tile to its nearest town within the radius, land only', () => {
    const m = gen(42);
    const { width } = data.world.map;
    for (let i = 0; i < m.town.length; i++) {
      const owner = m.town[i]!;
      if (owner === 0) continue;
      expect(m.biome[i]).toBeGreaterThan(0);
      const mine = hexDistance(i, m.towns[owner - 1]!.tile, width);
      expect(mine).toBeLessThanOrEqual(data.world.map.towns.radius);
      for (const t of m.towns) expect(hexDistance(i, t.tile, width)).toBeGreaterThanOrEqual(mine);
    }
    for (const t of m.towns) {
      let points = 0;
      for (let i = 0; i < m.town.length; i++) {
        if (m.town[i] === t.index + 1)
          points += Math.floor(
            (m.fertility[i]! * (data.terrain.biomes[m.biome[i]! - 1]?.grainPermille ?? 0)) / 1000,
          );
      }
      expect(t.landPoints).toBe(points);
    }
  });
  it('produces both land and sea (biome variety is checked against the real terrain data in tests/world)', () => {
    const m = gen(5);
    expect(m.biome.some((b) => b === 0)).toBe(true);
    expect(m.biome.some((b) => b > 0)).toBe(true);
  });
  it('town names are a pure function of (seed, index), distinct within a world', () => {
    const names = [0, 1, 2, 3, 4].map((i) => townName(42, i, data.names));
    expect(names).toEqual([0, 1, 2, 3, 4].map((i) => townName(42, i, data.names)));
    expect(new Set(names).size).toBe(names.length);
    expect(townName(42, 0, data.names)).not.toBe(townName(43, 0, data.names));
    for (const n of names) expect(n).toMatch(/^[A-Z][a-z]+$/);
  });
});
