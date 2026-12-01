import { z } from 'zod';

const posInt = z.number().int().positive();
const nonNegInt = z.number().int().nonnegative();
const ID = /^[a-z][a-z0-9_]*$/;

export const GoodSchema = z.strictObject({
  id: z.string().regex(ID),
  name: z.string().min(1),
  tier: z.enum(['raw', 'basic', 'goods', 'complex', 'luxury', 'services']),
  /** Hunger units one unit of this good satisfies (0 = not food). */
  nutrition: nonNegInt,
  /** Parts-per-million of stock lost per day (grain keeps for years; fish for days). */
  spoilPpmPerDay: z.number().int().min(0).max(1_000_000),
});
export type Good = z.infer<typeof GoodSchema>;
export const GoodsFileSchema = z.array(GoodSchema).min(1);

export const EconomySchema = z.strictObject({
  staple: z.string().regex(ID),
  scenario: z.strictObject({ households: posInt, householdSize: posInt }),
  production: z.strictObject({ maxOutputPerDay: posInt, halfSaturationWorkers: posInt }),
  pricing: z.strictObject({
    /** Cost-of-production floor: the farm will not sell below this. */
    minPrice: posInt,
    initialPrice: posInt,
    maxPrice: posInt,
    stepPercent: z.number().int().min(1).max(50),
    lowStockDays: posInt,
    /** The farm stops planting once the granary holds this many days of demand. */
    highStockDays: posInt,
  }),
  wages: z.strictObject({ firmReserve: nonNegInt, payoutDivisor: posInt }),
  hunger: z.strictObject({
    perDayUnfed: posInt,
    recoverPerDayFed: posInt,
    starveAt: posInt.max(255),
  }),
  endowment: z.strictObject({
    householdCoins: nonNegInt,
    firmCoins: nonNegInt,
    firmGrain: nonNegInt,
  }),
});
export type EconomyParams = z.infer<typeof EconomySchema>;

export interface EconomyData {
  readonly goods: readonly Good[];
  readonly economy: EconomyParams;
}

/** Validates both files and their cross-references. Pure: callers (CLI/tests) do the file I/O. */
export function parseEconomyData(goodsJson: unknown, economyJson: unknown): EconomyData {
  const goods = GoodsFileSchema.parse(goodsJson);
  const economy = EconomySchema.parse(economyJson);
  const ids = new Set<string>();
  for (const g of goods) {
    if (ids.has(g.id)) throw new RangeError(`goods: duplicate id '${g.id}'`);
    ids.add(g.id);
  }
  const staple = goods.find((g) => g.id === economy.staple);
  if (staple === undefined || staple.nutrition < 1)
    throw new RangeError(`economy.staple '${economy.staple}' must name an edible good`);
  if (economy.pricing.lowStockDays >= economy.pricing.highStockDays)
    throw new RangeError('pricing.lowStockDays must be below highStockDays');
  const { minPrice, initialPrice, maxPrice } = economy.pricing;
  if (!(minPrice <= initialPrice && initialPrice <= maxPrice))
    throw new RangeError('pricing needs minPrice <= initialPrice <= maxPrice');
  if (economy.hunger.starveAt <= economy.hunger.perDayUnfed)
    throw new RangeError(
      'hunger.starveAt must exceed perDayUnfed (starvation takes more than one day)',
    );
  return { goods, economy };
}
