import { parseArgs } from 'node:util';
import { ticksForDays, ticksForYears } from '@strata/sim';

export class CliError extends Error {}

export interface CliArgs {
  readonly seed: number;
  readonly ticks: number;
  readonly walkers: number;
}

const uint = (name: string, raw: string): number => {
  if (!/^\d+$/.test(raw))
    throw new CliError(`--${name} must be a non-negative integer, got '${raw}'`);
  const n = Number(raw);
  if (!Number.isSafeInteger(n)) throw new CliError(`--${name} is too large`);
  return n;
};

/** `--seed N` plus exactly one of `--ticks N` | `--days N` | `--years N` (1 tick = 1 in-game hour). */
export function parseCliArgs(argv: readonly string[]): CliArgs {
  let values;
  try {
    ({ values } = parseArgs({
      args: [...argv],
      strict: true,
      options: {
        seed: { type: 'string' },
        ticks: { type: 'string' },
        days: { type: 'string' },
        years: { type: 'string' },
        walkers: { type: 'string' },
      },
    }));
  } catch (e) {
    throw new CliError(e instanceof Error ? e.message : String(e));
  }
  if (values.seed === undefined) throw new CliError('missing --seed');
  const given = [values.ticks, values.days, values.years].filter((v) => v !== undefined);
  if (given.length === 0)
    throw new CliError('missing duration: pass one of --ticks, --days, --years');
  if (given.length > 1) throw new CliError('pass only one of --ticks, --days, --years');
  let ticks: number;
  if (values.ticks !== undefined) ticks = uint('ticks', values.ticks);
  else if (values.days !== undefined) ticks = ticksForDays(uint('days', values.days));
  else ticks = ticksForYears(uint('years', values.years ?? ''));
  return {
    seed: uint('seed', values.seed),
    ticks,
    walkers: values.walkers === undefined ? 64 : uint('walkers', values.walkers),
  };
}
