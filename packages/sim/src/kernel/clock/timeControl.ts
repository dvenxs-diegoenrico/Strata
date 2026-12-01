import { CAL } from './calendar';

/** Game speeds in ticks (in-game hours) per real second. normal = 1 in-game day per second (DESIGN §15.7). */
export const SPEEDS = {
  paused: 0,
  normal: CAL.hoursPerDay,
  fast: CAL.hoursPerWeek,
  faster: CAL.hoursPerMonth,
  ultra: CAL.hoursPerYear,
} as const;

/**
 * Host-side speed control / time skip. Pure: the host passes elapsed real milliseconds in;
 * this returns how many ticks to run this frame. It never reads a clock itself.
 * Fractions are carried in integer "tick*ms" units so no time is lost or duplicated.
 */
export class TimeController {
  private speed = 0;
  private acc = 0;
  private readonly maxTicksPerFrame: number;

  constructor(opts: { maxTicksPerFrame?: number } = {}) {
    this.maxTicksPerFrame = opts.maxTicksPerFrame ?? 100_000;
    if (!Number.isInteger(this.maxTicksPerFrame) || this.maxTicksPerFrame < 1)
      throw new RangeError('bad maxTicksPerFrame');
  }

  setSpeed(ticksPerSecond: number): void {
    if (!Number.isFinite(ticksPerSecond) || ticksPerSecond < 0)
      throw new RangeError('speed must be >= 0');
    this.speed = ticksPerSecond;
    if (ticksPerSecond === 0) this.acc = 0;
  }

  ticksToRun(elapsedMs: number): number {
    if (!Number.isFinite(elapsedMs) || elapsedMs < 0)
      throw new RangeError('elapsedMs must be a finite number >= 0');
    if (this.speed === 0) return 0;
    this.acc += this.speed * elapsedMs;
    let ticks = Math.floor(this.acc / 1000);
    this.acc -= ticks * 1000;
    if (ticks > this.maxTicksPerFrame) {
      ticks = this.maxTicksPerFrame; // drop the excess: never accumulate an unbounded backlog
    }
    return ticks;
  }
}
