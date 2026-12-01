import { describe, expect, it } from 'vitest';
import { parseWorldData } from './dataSchemas';
import { goodsFixture, namesFixture, terrainFixture, worldFixture } from './fixtures';
import { generateMap } from './mapgen';
import { renderMap } from './render';

const data = parseWorldData(goodsFixture, terrainFixture, worldFixture, namesFixture);

describe('renderMap (text map)', () => {
  const map = generateMap(42, data);
  const rows = renderMap(map, data.terrain);
  it('has one row per map row, hex-offset on odd rows, and one glyph per tile', () => {
    expect(rows).toHaveLength(map.height);
    rows.forEach((r, y) => {
      expect(r.startsWith(' ')).toBe(y % 2 === 1);
      expect(r.trim().length).toBeGreaterThan(0);
      expect(r.replace(/ /g, '').length).toBe(map.width);
    });
  });
  it('uses ~ for ocean, biome glyphs for land and digits for town centres', () => {
    const text = rows.join('');
    expect(text).toContain('~');
    expect(text).toContain('.');
    const digits = text.match(/[1-9]/g) ?? [];
    expect(digits).toHaveLength(map.towns.length);
  });
  it('is deterministic', () => {
    expect(renderMap(generateMap(42, data), data.terrain)).toEqual(rows);
  });
});
