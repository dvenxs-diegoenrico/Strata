/**
 * Fixed engine calendar. 1 tick = 1 in-game hour.
 * 24 h/day, 7 d/week, 4 weeks/month, 12 months/year (336-day year): every cadence nests.
 * These are constants, not config: changing them invalidates every save and replay.
 */
export const CAL = {
  hoursPerDay: 24,
  daysPerWeek: 7,
  weeksPerMonth: 4,
  monthsPerYear: 12,
  daysPerMonth: 28,
  daysPerYear: 336,
  hoursPerWeek: 168,
  hoursPerMonth: 672,
  hoursPerYear: 8064,
} as const;

export type Cadence = 'hour' | 'day' | 'week' | 'month' | 'year';

const BIT: Readonly<Record<Cadence, number>> = { hour: 1, day: 2, week: 4, month: 8, year: 16 };

/** Bitmask of cadences whose period begins at this tick. 'hour' is always set. */
export function cadenceFlags(tick: number): number {
  let f = BIT.hour;
  if (tick % CAL.hoursPerDay === 0) f |= BIT.day;
  if (tick % CAL.hoursPerWeek === 0) f |= BIT.week;
  if (tick % CAL.hoursPerMonth === 0) f |= BIT.month;
  if (tick % CAL.hoursPerYear === 0) f |= BIT.year;
  return f;
}

export const flagsHas = (flags: number, cadence: Cadence): boolean => (flags & BIT[cadence]) !== 0;

export interface CalendarParts {
  readonly year: number;
  readonly month: number;
  readonly dayOfMonth: number;
  readonly dayOfWeek: number;
  readonly hour: number;
  readonly dayIndex: number;
}

export function toCalendar(tick: number): CalendarParts {
  const dayIndex = Math.floor(tick / CAL.hoursPerDay);
  const hourOfYear = tick % CAL.hoursPerYear;
  return {
    year: Math.floor(tick / CAL.hoursPerYear),
    month: Math.floor(hourOfYear / CAL.hoursPerMonth),
    dayOfMonth: Math.floor((hourOfYear % CAL.hoursPerMonth) / CAL.hoursPerDay),
    dayOfWeek: dayIndex % CAL.daysPerWeek,
    hour: tick % CAL.hoursPerDay,
    dayIndex,
  };
}

export const ticksForDays = (days: number): number => days * CAL.hoursPerDay;
export const ticksForYears = (years: number): number => years * CAL.hoursPerYear;

/**
 * Staggered decisions (DESIGN §15.9): each agent owns a dayOffset in 0..6 and is "due" on the
 * first tick of every day where dayIndex % 7 === offset, so ~1/7 of agents decide per day.
 */
export function isAgentDay(tick: number, dayOffset: number): boolean {
  if (!Number.isInteger(dayOffset) || dayOffset < 0 || dayOffset >= CAL.daysPerWeek) {
    throw new RangeError(`dayOffset must be an integer in [0, ${CAL.daysPerWeek - 1}]`);
  }
  return (
    tick % CAL.hoursPerDay === 0 &&
    Math.floor(tick / CAL.hoursPerDay) % CAL.daysPerWeek === dayOffset
  );
}
