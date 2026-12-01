import type { EconomyParams } from './dataSchemas';

/**
 * Pure integer economy formulas. Only + - * / and floor: exact and identical on every engine.
 */

/** Saturating (diminishing-returns) output: max * w/(w+half), scaled by the harvest factor (per-mille). */
export function outputPerDay(
  workers: number,
  p: EconomyParams['production'],
  harvestPermille: number,
): number {
  if (workers <= 0 || harvestPermille <= 0) return 0;
  const base = Math.floor((p.maxOutputPerDay * workers) / (workers + p.halfSaturationWorkers));
  return Math.floor((base * harvestPermille) / 1000);
}

/** Stock remaining after one day of spoilage (parts per million of stock, rounded up as loss). */
export function spoil(stock: number, spoilPpm: number): number {
  return Math.floor((stock * (1_000_000 - spoilPpm)) / 1_000_000);
}

/**
 * Sticky price quote: moves by at most stepPercent (min 1 unit) toward what the stock level says,
 * never below the cost-of-production floor. Scarce (< lowStockDays of demand) and still falling -> up (refilling -> hold), glut
 * (granary at its planting target, >= highStockDays) -> down, otherwise hold.
 */
export function nextPrice(
  price: number,
  stock: number,
  demandPerDay: number,
  p: EconomyParams['pricing'],
  previousStock: number = stock,
): number {
  if (demandPerDay <= 0) return price;
  const step = Math.max(1, Math.floor((price * p.stepPercent) / 100));
  if (stock < p.lowStockDays * demandPerDay) {
    // Scarce, but if the granary is already refilling the shortage is ending: hold instead of hiking.
    return stock > previousStock ? Math.max(p.minPrice, price) : Math.min(p.maxPrice, price + step);
  }
  if (stock >= p.highStockDays * demandPerDay) return Math.max(p.minPrice, price - step);
  return Math.max(p.minPrice, price);
}

/** Index to start serving households from today. Rotates daily so shortages are shared, not index-biased. */
export function rotationStart(dayIndex: number, count: number): number {
  return count <= 0 ? 0 : dayIndex % count;
}
