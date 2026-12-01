import fc from 'fast-check';
import { describe, expect, it } from 'vitest';
import {
  CAL,
  cadenceFlags,
  flagsHas,
  isAgentDay,
  toCalendar,
  ticksForDays,
  ticksForYears,
} from './calendar';

describe('calendar', () => {
  it('has a clean nesting 336-day year', () => {
    expect([CAL.hoursPerDay, CAL.daysPerWeek, CAL.weeksPerMonth, CAL.monthsPerYear]).toEqual([
      24, 7, 4, 12,
    ]);
    expect(CAL.daysPerYear).toBe(336);
    expect(CAL.hoursPerYear).toBe(8064);
    expect(ticksForYears(2)).toBe(16128);
    expect(ticksForDays(3)).toBe(72);
  });
  it('maps ticks to calendar parts', () => {
    expect(toCalendar(0)).toMatchObject({
      year: 0,
      month: 0,
      dayOfMonth: 0,
      dayOfWeek: 0,
      hour: 0,
      dayIndex: 0,
    });
    expect(toCalendar(25)).toMatchObject({ dayIndex: 1, hour: 1, dayOfWeek: 1 });
    expect(toCalendar(CAL.hoursPerYear)).toMatchObject({ year: 1, month: 0, dayOfMonth: 0 });
    expect(toCalendar(CAL.hoursPerMonth * 13 + 24 * 3 + 5)).toMatchObject({
      year: 1,
      month: 1,
      dayOfMonth: 3,
      hour: 5,
    });
  });
  it('calendar parts recombine to the tick (property)', () => {
    fc.assert(
      fc.property(fc.nat({ max: 5_000_000 }), (t) => {
        const c = toCalendar(t);
        const back =
          c.year * CAL.hoursPerYear + c.month * CAL.hoursPerMonth + c.dayOfMonth * 24 + c.hour;
        expect(back).toBe(t);
      }),
    );
  });
  it('cadence flags have exact counts over 3 years and nest', () => {
    const n = ticksForYears(3);
    const counts = { hour: 0, day: 0, week: 0, month: 0, year: 0 };
    for (let t = 0; t < n; t++) {
      const f = cadenceFlags(t);
      for (const k of Object.keys(counts) as (keyof typeof counts)[])
        if (flagsHas(f, k)) counts[k]++;
      if (flagsHas(f, 'year')) expect(flagsHas(f, 'month')).toBe(true);
      if (flagsHas(f, 'month')) expect(flagsHas(f, 'week') && flagsHas(f, 'day')).toBe(true);
      if (flagsHas(f, 'week')) expect(flagsHas(f, 'day')).toBe(true);
      if (flagsHas(f, 'day')) expect(flagsHas(f, 'hour')).toBe(true);
    }
    expect(counts).toEqual({ hour: n, day: 3 * 336, week: 3 * 48, month: 36, year: 3 });
  });
  it('staggering: each agent is due exactly once per week; ~1/7 of agents per day', () => {
    for (let offset = 0; offset < 7; offset++) {
      let due = 0;
      for (let t = 0; t < ticksForDays(14); t++) if (isAgentDay(t, offset)) due++;
      expect(due).toBe(2);
    }
    for (let day = 0; day < 20; day++) {
      let due = 0;
      for (let offset = 0; offset < 7; offset++) if (isAgentDay(day * 24, offset)) due++;
      expect(due).toBe(1);
    }
    expect(isAgentDay(5, 0)).toBe(false); // only on the day boundary tick
    expect(() => isAgentDay(0, 7)).toThrow();
  });
});
