import { parseArgs } from 'node:util';
import { ticksForDays, ticksForYears } from '@strata/sim';

export class CliError extends Error {}

export interface Shock {
  readonly tick: number;
  readonly permille: number;
  readonly days: number;
}

export interface CliArgs {
  readonly seed: number;
  readonly ticks: number;
  readonly walkers: number;
  readonly world: 'demo' | 'economy' | 'world' | 'life' | 'lineage';
  readonly chronicle: boolean;
  readonly map: boolean;
  /** Lineage world reports: demography, houses, and a descent tree ('auto' = the longest descent, else a lineage id). */
  readonly demography: boolean;
  readonly houses: boolean;
  readonly tree: 'auto' | number | undefined;
  readonly dataDir: string | undefined;
  readonly shocks: readonly Shock[];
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
        world: { type: 'string' },
        data: { type: 'string' },
        shock: { type: 'string', multiple: true },
        chronicle: { type: 'boolean' },
        map: { type: 'boolean' },
        demography: { type: 'boolean' },
        houses: { type: 'boolean' },
        tree: { type: 'string' },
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
  const world = values.world ?? 'demo';
  if (
    world !== 'demo' &&
    world !== 'economy' &&
    world !== 'world' &&
    world !== 'life' &&
    world !== 'lineage'
  ) {
    throw new CliError(
      `--world must be 'demo', 'economy', 'world', 'life' or 'lineage', got '${world}'`,
    );
  }
  if (
    (values.chronicle === true || values.map === true) &&
    world !== 'world' &&
    world !== 'life' &&
    world !== 'lineage'
  ) {
    throw new CliError('--chronicle and --map require --world world, life or lineage');
  }
  if (
    (values.demography === true || values.houses === true || values.tree !== undefined) &&
    world !== 'lineage'
  ) {
    throw new CliError('--demography, --houses and --tree require --world lineage');
  }
  if (values.tree !== undefined && values.tree !== 'auto' && !/^\d+$/.test(values.tree)) {
    throw new CliError(`--tree must be 'auto' or a lineage id, got '${values.tree}'`);
  }
  const shocks = (values.shock ?? []).map(parseShock);
  if (shocks.length > 0 && world === 'demo') {
    throw new CliError('--shock requires --world economy or world');
  }
  return {
    seed: uint('seed', values.seed),
    ticks,
    walkers: values.walkers === undefined ? 64 : uint('walkers', values.walkers),
    world,
    dataDir: values.data,
    chronicle: values.chronicle === true,
    map: values.map === true,
    demography: values.demography === true,
    houses: values.houses === true,
    tree:
      values.tree === undefined
        ? undefined
        : values.tree === 'auto'
          ? 'auto'
          : uint('tree', values.tree),
    shocks,
  };
}

/** `--shock <startYear>:<harvestPermille>:<days>`, e.g. `3:500:336` = 50% harvest for a year starting in year 3. */
function parseShock(raw: string): Shock {
  const m = /^(\d+):(\d+):(\d+)$/.exec(raw);
  if (m === null) throw new CliError(`--shock expects <startYear>:<permille>:<days>, got '${raw}'`);
  const permille = Number(m[2]);
  if (permille > 2000) throw new CliError('--shock permille must be 0..2000');
  return { tick: ticksForYears(Number(m[1])), permille, days: Number(m[3]) };
}
