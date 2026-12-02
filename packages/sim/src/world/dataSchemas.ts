import { z } from 'zod';
import { GoodsFileSchema } from '../economy/dataSchemas';
import type { Good } from '../economy/dataSchemas';

const u8 = z.number().int().min(0).max(255);
const posInt = z.number().int().positive();
const nonNegInt = z.number().int().nonnegative();
const ID = /^[a-z][a-z0-9_]*$/;
const range = z
  .tuple([u8, u8])
  .refine(([lo, hi]) => lo <= hi, { error: 'range must be [min, max] with min <= max' });

/** Biome rules are matched in file order; the last rule must accept everything. Index 0 is reserved for ocean. */
export const BiomeSchema = z.strictObject({
  id: z.string().regex(ID),
  name: z.string().min(1),
  /** One printable ASCII character used by the text map (unique per biome; '~' is ocean, digits are towns). */
  glyph: z.string().regex(/^[!-}]$/),
  /** Height above sea level, 0..255. */
  height: range,
  temperature: range,
  rainfall: range,
  fertility: z.number().int().min(0).max(100),
  /** Grain yield of one fertility point on this biome (per-mille). */
  grainPermille: z.number().int().min(0).max(2000),
});
export const TerrainSchema = z.strictObject({ biomes: z.array(BiomeSchema).min(1).max(250) });
export type Biome = z.infer<typeof BiomeSchema>;

export const NamesSchema = z.strictObject({
  prefixes: z.array(z.string().regex(/^[A-Z][a-z]*$/)).min(1),
  suffixes: z.array(z.string().regex(/^[a-z]+$/)).min(1),
});
export type NameParts = z.infer<typeof NamesSchema>;

const WorldDataSchema = z.strictObject({
  staple: z.string().regex(ID),
  map: z.strictObject({
    width: z.number().int().min(8).max(256),
    height: z.number().int().min(8).max(256),
    seaPercent: z.number().int().min(10).max(90),
    noiseCell: posInt.max(64),
    octaves: z.number().int().min(1).max(5),
    islandFalloff: z.number().int().min(0).max(255),
    temperature: z.strictObject({ equator: u8, pole: u8, lapse: u8 }),
    fertilityJitter: z.number().int().min(0).max(100),
    towns: z.strictObject({
      count: posInt,
      minSpacing: posInt,
      radius: posInt,
      minLandPoints: nonNegInt,
    }),
  }),
  /** Population follows carrying capacity: households = landPoints x householdsPer1000LandPoints / 1000 (at least minHouseholds). */
  population: z.strictObject({
    householdsPer1000LandPoints: posInt,
    householdSize: posInt,
    minHouseholds: posInt,
  }),
  season: z.strictObject({
    harvestStartMonth: z.number().int().min(0).max(11),
    harvestMonths: z.number().int().min(1).max(12),
  }),
  weather: z.strictObject({
    spreadPermille: z.number().int().min(0).max(300),
    frostChancePermille: z.number().int().min(0).max(1000),
    frostFactorPermille: z.number().int().min(0).max(1000),
  }),
  climate: z.strictObject({
    minCycleYears: posInt,
    maxCycleYears: posInt,
    amplitudePermille: z.number().int().min(0).max(500),
  }),
  production: z.strictObject({ grainPerPointPermille: posInt, halfSaturationWorkers: posInt }),
  pricing: z.strictObject({
    minPrice: posInt,
    initialPrice: posInt,
    maxPrice: posInt,
    stepPercent: z.number().int().min(1).max(50),
    /** Scarce when stock covers less than (days until next harvest + lowSafetyDays) of demand. */
    lowSafetyDays: posInt,
    /** Glut (and the farm stops planting) at (days until next harvest + highSafetyDays). */
    highSafetyDays: posInt,
    /** Physical granary size in days of demand. */
    granaryDays: posInt,
  }),
  wages: z.strictObject({ firmReserve: nonNegInt, payoutDivisor: posInt }),
  hunger: z.strictObject({
    perDayUnfed: posInt,
    recoverPerDayFed: posInt,
    starveAt: posInt.max(255),
  }),
  endowment: z.strictObject({ householdCoins: nonNegInt, townCoins: nonNegInt }),
});
export type WorldParams = z.infer<typeof WorldDataSchema>;

export interface WorldData {
  readonly goods: readonly Good[];
  readonly terrain: z.infer<typeof TerrainSchema>;
  readonly world: WorldParams;
  readonly names: NameParts;
}

/** Validates all world content files and their cross-references. Pure: callers do the file I/O. */
export function parseWorldData(
  goodsJson: unknown,
  terrainJson: unknown,
  worldJson: unknown,
  namesJson: unknown,
): WorldData {
  const goods = GoodsFileSchema.parse(goodsJson);
  const terrain = TerrainSchema.parse(terrainJson);
  const world = WorldDataSchema.parse(worldJson);
  const names = NamesSchema.parse(namesJson);

  const glyphs = new Set<string>(['~']);
  const ids = new Set<string>(['ocean']);
  for (const b of terrain.biomes) {
    if (glyphs.has(b.glyph) || /[0-9]/.test(b.glyph))
      throw new RangeError(`terrain: glyph '${b.glyph}' of '${b.id}' is duplicated or reserved`);
    glyphs.add(b.glyph);
    if (ids.has(b.id)) throw new RangeError(`terrain: duplicate or reserved biome id '${b.id}'`);
    ids.add(b.id);
  }
  const last = terrain.biomes[terrain.biomes.length - 1]!;
  if (![last.height, last.temperature, last.rainfall].every(([lo, hi]) => lo === 0 && hi === 255)) {
    throw new RangeError(
      `terrain: the last biome '${last.id}' must be a catch-all (all ranges [0, 255])`,
    );
  }
  const staple = goods.find((g) => g.id === world.staple);
  if (staple === undefined || staple.nutrition < 1)
    throw new RangeError(`world.staple '${world.staple}' must name an edible good`);

  const p = world.pricing;
  if (p.lowSafetyDays >= p.highSafetyDays)
    throw new RangeError('pricing.lowSafetyDays must be below highSafetyDays');
  const maxWait = 336 - world.season.harvestMonths * 28;
  if (p.granaryDays < p.highSafetyDays + maxWait) {
    throw new RangeError(
      `pricing.granaryDays (${p.granaryDays}) must be at least highSafetyDays + the longest wait for harvest (${p.highSafetyDays + maxWait})`,
    );
  }
  if (!(p.minPrice <= p.initialPrice && p.initialPrice <= p.maxPrice))
    throw new RangeError('pricing needs minPrice <= initialPrice <= maxPrice');
  if (p.minPrice * p.stepPercent < 100)
    throw new RangeError(
      'pricing: minPrice * stepPercent must be >= 100 so the 1-coin minimum step never exceeds the percent step',
    );
  if (world.hunger.starveAt <= world.hunger.perDayUnfed)
    throw new RangeError('hunger.starveAt must exceed perDayUnfed');
  if (world.climate.minCycleYears > world.climate.maxCycleYears)
    throw new RangeError('climate: min cycle years exceeds max');
  const t = world.map.towns;
  if (t.minSpacing < 2 * t.radius + 1)
    throw new RangeError('towns.minSpacing must be at least 2*radius+1 so towns never share tiles');
  const cells = world.map.width * world.map.height;
  if (t.count * t.minSpacing * t.minSpacing > cells)
    throw new RangeError('map.towns: too many towns for this map size and spacing');
  if (names.prefixes.length * names.suffixes.length < t.count)
    throw new RangeError('names: fewer prefix*suffix combinations than towns');
  return { goods, terrain, world, names };
}
