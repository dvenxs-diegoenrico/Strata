import { CAL, Simulation, createDemoDefinition, toCalendar } from '@strata/sim';
import { CliError, parseCliArgs } from './args';

export interface CliIo {
  out(line: string): void;
  err(line: string): void;
  /** Monotonic milliseconds. Injected so the runner is testable; sim itself never reads a clock. */
  now(): number;
}

/** Returns the process exit code. */
export function runCli(argv: readonly string[], io: CliIo): number {
  let args;
  try {
    args = parseCliArgs(argv);
  } catch (e) {
    if (!(e instanceof CliError)) throw e;
    io.err(`error: ${e.message}`);
    io.err('usage: pnpm sim --seed <n> (--ticks <n> | --days <n> | --years <n>) [--walkers <n>]');
    return 2;
  }
  const maxEntities = Math.max(4096, args.walkers * 2);
  const sim = Simulation.create(createDemoDefinition({ walkers: args.walkers }), {
    seed: args.seed,
    maxEntities,
    keepEventLog: false,
  });
  const t0 = io.now();
  sim.advanceTicks(args.ticks);
  const elapsed = io.now() - t0;
  const cal = toCalendar(sim.tick);
  io.out(`STRATA kernel (M1) | seed ${args.seed} | ${args.walkers} walkers`);
  io.out(
    `ticks: ${sim.tick} (${cal.year} y ${cal.month * CAL.daysPerMonth + cal.dayOfMonth} d ${cal.hour} h in-game)`,
  );
  io.out(`elapsed: ${elapsed.toFixed(1)} ms`);
  io.out(`events: ${sim.world.events.nextId - 1}`);
  io.out(`hash: ${sim.stateHash()}`);
  return 0;
}
