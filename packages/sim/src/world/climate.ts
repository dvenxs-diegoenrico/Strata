import { CAL } from '../kernel/clock/calendar';

/** Seasons, annual weather and the multi-year rain oscillation. Integer math only. */

export interface SeasonParams {
  readonly harvestStartMonth: number;
  readonly harvestMonths: number;
}
export interface WeatherParams {
  /** Each of three uniform draws spans +/- this many per-mille (so the sum is bell-shaped, +/- 3x). */
  readonly spreadPermille: number;
  readonly frostChancePermille: number;
  /** Harvest multiplier (per-mille) when a late frost strikes. */
  readonly frostFactorPermille: number;
}

/** 0 spring, 1 summer, 2 autumn, 3 winter. */
export const seasonOfMonth = (month: number): number => Math.floor(month / 3) % 4;

export function inHarvestWindow(month: number, s: SeasonParams): boolean {
  return (((month - s.harvestStartMonth) % 12) + 12) % 12 < s.harvestMonths;
}

/** First day after the harvest window closes. */
export const isDayAfterHarvest = (month: number, dayOfMonth: number, s: SeasonParams): boolean =>
  dayOfMonth === 0 && month === (s.harvestStartMonth + s.harvestMonths) % 12;

/** Days until the harvest window opens (0 while inside it), given the day index. */
export function daysUntilHarvest(dayIndex: number, s: SeasonParams): number {
  const doy = dayIndex % CAL.daysPerYear;
  if (inHarvestWindow(Math.floor(doy / CAL.daysPerMonth), s)) return 0;
  const start = s.harvestStartMonth * CAL.daysPerMonth;
  return (start - doy + CAL.daysPerYear) % CAL.daysPerYear;
}

/** Yearly weather for one town. `draw` yields uniform u32s (from a named RNG stream). */
export function weatherFactor(
  draw: () => number,
  p: WeatherParams,
): { permille: number; frost: boolean } {
  const span = 2 * p.spreadPermille + 1;
  let base = 1000;
  for (let i = 0; i < 3; i++) base += (draw() % span) - p.spreadPermille;
  const frost = draw() % 1000 < p.frostChancePermille;
  return { permille: frost ? Math.floor((base * p.frostFactorPermille) / 1000) : base, frost };
}

/** Triangle wave over one cycle: trough at both ends, peak mid-cycle; +/- amplitude per-mille around 1000. */
export function ensoFactor(
  phaseDays: number,
  periodDays: number,
  amplitudePermille: number,
): number {
  const x = Math.floor((phaseDays * 1000) / periodDays);
  const wave = x < 500 ? x * 4 - 1000 : 3000 - x * 4;
  return 1000 + Math.floor((amplitudePermille * wave) / 1000);
}
