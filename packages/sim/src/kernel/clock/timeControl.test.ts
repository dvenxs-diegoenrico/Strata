import { describe, expect, it } from 'vitest';
import { SPEEDS, TimeController } from './timeControl';

describe('TimeController (host-side speed-up / time skip)', () => {
  it('runs speed*elapsed ticks and carries the fractional remainder', () => {
    const tc = new TimeController();
    tc.setSpeed(SPEEDS.normal); // 24 ticks/s = 1 in-game day per second
    expect(tc.ticksToRun(500)).toBe(12);
    expect(tc.ticksToRun(100)).toBe(2);
    tc.setSpeed(10);
    let total = 0;
    for (let i = 0; i < 10; i++) total += tc.ticksToRun(33);
    expect(total).toBe(3); // 3.3 -> remainder carried, never lost nor duplicated
  });
  it('pause yields zero and drops accumulated time', () => {
    const tc = new TimeController();
    tc.setSpeed(SPEEDS.fast);
    tc.ticksToRun(1);
    tc.setSpeed(SPEEDS.paused);
    expect(tc.ticksToRun(10_000)).toBe(0);
  });
  it('caps ticks per frame so the host stays responsive', () => {
    const tc = new TimeController({ maxTicksPerFrame: 100 });
    tc.setSpeed(SPEEDS.ultra);
    expect(tc.ticksToRun(1000)).toBe(100);
    expect(tc.ticksToRun(0)).toBe(0); // excess is dropped, not queued forever
  });
  it('validates inputs', () => {
    const tc = new TimeController();
    expect(() => tc.setSpeed(-1)).toThrow();
    expect(() => tc.ticksToRun(-5)).toThrow();
    expect(() => tc.ticksToRun(NaN)).toThrow();
  });
});
