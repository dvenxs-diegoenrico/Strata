import type { Biome } from './dataSchemas';
import type { MapData } from './mapgen';

/** Text rendering of a map: `~` ocean, biome glyphs from the terrain data, digits 1-9 mark town centres. Odd rows are offset (hex layout). */
export function renderMap(
  map: MapData,
  terrain: { readonly biomes: readonly Pick<Biome, 'glyph'>[] },
): string[] {
  const centre = new Map<number, number>(map.towns.map((t) => [t.tile, t.index + 1] as const));
  const rows: string[] = [];
  for (let y = 0; y < map.height; y++) {
    let line = y % 2 === 1 ? ' ' : '';
    for (let x = 0; x < map.width; x++) {
      const i = y * map.width + x;
      const town = centre.get(i);
      const b = map.biome[i]!;
      line +=
        town !== undefined
          ? String(town % 10)
          : b === 0
            ? '~'
            : (terrain.biomes[b - 1]?.glyph ?? '?');
      if (x < map.width - 1) line += ' ';
    }
    rows.push(line);
  }
  return rows;
}
