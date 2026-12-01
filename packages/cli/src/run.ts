import {
  CAL,
  Simulation,
  buildChronicle,
  createDemoDefinition,
  createEconomyDefinition,
  createWorldDefinition,
  generateMap,
  parseEconomyData,
  parseWorldData,
  renderMap,
  summarizeEconomy,
  summarizeWorld,
  ticksForDays,
  toCalendar,
  townName,
} from '@strata/sim';
import type { SimConfig } from '@strata/sim';
import { CliError, parseCliArgs } from './args';
import type { CliArgs } from './args';

export interface CliIo {
  out(line: string): void;
  err(line: string): void;
  /** Monotonic milliseconds. Injected so the runner is testable; sim itself never reads a clock. */
  now(): number;
  /** Reads a UTF-8 text file (the sim is pure, so all file I/O lives here in the CLI). */
  readText(path: string): string;
  /** Repo `data/` directory; each world reads its own subfolder (`economy/`, `world/`). */
  dataRoot: string;
}

const USAGE =
  'usage: pnpm sim --seed <n> (--ticks <n> | --days <n> | --years <n>) [--world demo|economy|world] [--chronicle] [--map] [--shock <year>:<permille>:<days>]...';

/** Returns the process exit code. */
export function runCli(argv: readonly string[], io: CliIo): number {
  let args: CliArgs;
  try {
    args = parseCliArgs(argv);
  } catch (e) {
    if (!(e instanceof CliError)) throw e;
    io.err(`error: ${e.message}`);
    io.err(USAGE);
    return 2;
  }
  try {
    if (args.world === 'economy') return runEconomy(args, io);
    if (args.world === 'world') return runWorld(args, io);
    return runDemo(args, io);
  } catch (e) {
    io.err(`error: ${e instanceof Error ? e.message : String(e)}`);
    return 1;
  }
}

function header(io: CliIo, name: string, args: CliArgs, ticks: number, extra: string): void {
  const cal = toCalendar(ticks);
  io.out(`STRATA ${name} | seed ${args.seed} | ${extra}`);
  io.out(
    `ticks: ${ticks} (${cal.year} y ${cal.month * CAL.daysPerMonth + cal.dayOfMonth} d ${cal.hour} h in-game)`,
  );
}

function runDemo(args: CliArgs, io: CliIo): number {
  const maxEntities = Math.max(4096, args.walkers * 2);
  const sim = Simulation.create(createDemoDefinition({ walkers: args.walkers }), {
    seed: args.seed,
    maxEntities,
    keepEventLog: false,
  });
  const t0 = io.now();
  sim.advanceTicks(args.ticks);
  const elapsed = io.now() - t0;
  header(io, 'kernel (M1)', args, sim.tick, `${args.walkers} walkers`);
  io.out(`elapsed: ${elapsed.toFixed(1)} ms`);
  io.out(`events: ${sim.world.events.nextId - 1}`);
  io.out(`hash: ${sim.stateHash()}`);
  return 0;
}

function runEconomy(args: CliArgs, io: CliIo): number {
  const dir = args.dataDir ?? `${io.dataRoot}/economy`;
  const read = (f: string): unknown => JSON.parse(io.readText(`${dir}/${f}`)) as unknown;
  const data = parseEconomyData(read('goods.json'), read('economy.json'));
  const cfg: SimConfig = {
    seed: args.seed,
    maxEntities: Math.max(
      1024,
      2 * (2 + data.economy.scenario.households * (1 + data.economy.scenario.householdSize)),
    ),
    keepEventLog: false,
  };
  const sim = Simulation.create(createEconomyDefinition(data), cfg);
  for (const s of [...args.shocks].sort((a, b) => a.tick - b.tick)) {
    sim.submit('economy.setHarvest', { permille: s.permille }, s.tick);
    sim.submit('economy.setHarvest', { permille: 1000 }, s.tick + ticksForDays(s.days));
  }
  const t0 = io.now();
  sim.advanceTicks(args.ticks);
  const elapsed = io.now() - t0;
  sim.world.assertConsistent();
  const m = summarizeEconomy(sim.world, sim.def.tokens);
  header(
    io,
    'economy (M2)',
    args,
    sim.tick,
    `${data.economy.scenario.households} households x ${data.economy.scenario.householdSize}`,
  );
  io.out(`elapsed: ${elapsed.toFixed(1)} ms`);
  io.out(`population: ${m.population} (starved ${m.starved}) | households: ${m.households}`);
  io.out(
    `money: ${m.money} (created ${m.created}, destroyed ${m.destroyed}) | treasury ${m.treasury} | firm ${m.firmBalance} | conserved: yes`,
  );
  io.out(
    `grain price: ${m.price} | stock: ${m.grainStock} | harvest: ${m.harvestPermille / 10}% | sold last day: ${m.unitsSold}/${m.unitsDemanded}`,
  );
  io.out(`hash: ${sim.stateHash()}`);
  return 0;
}

function runWorld(args: CliArgs, io: CliIo): number {
  const dir = args.dataDir ?? `${io.dataRoot}/world`;
  const read = (f: string): unknown => JSON.parse(io.readText(`${dir}/${f}`)) as unknown;
  const data = parseWorldData(
    read('goods.json'),
    read('terrain.json'),
    read('world.json'),
    read('names.json'),
  );
  const sim = Simulation.create(createWorldDefinition(data), {
    seed: args.seed,
    maxEntities: 4096,
    keepEventLog: args.chronicle,
  });
  for (const s of [...args.shocks].sort((a, b) => a.tick - b.tick)) {
    sim.submit('world.setHarvest', { permille: s.permille, town: -1 }, s.tick);
    sim.submit('world.setHarvest', { permille: 1000, town: -1 }, s.tick + ticksForDays(s.days));
  }
  const t0 = io.now();
  sim.advanceTicks(args.ticks);
  const elapsed = io.now() - t0;
  sim.world.assertConsistent();
  const m = summarizeWorld(sim.world, sim.def.tokens);
  const names = m.towns.map((t) => townName(args.seed, t.index, data.names));
  header(
    io,
    'world (M3)',
    args,
    sim.tick,
    `${m.towns.length} towns on a ${data.world.map.width}x${data.world.map.height} map`,
  );
  io.out(`elapsed: ${elapsed.toFixed(1)} ms`);
  io.out(`population: ${m.population} (starved ${m.starved}) | households: ${m.households}`);
  io.out(
    `money: ${m.money} (created ${m.created}, destroyed ${m.destroyed}) | treasury ${m.treasury} | conserved: yes`,
  );
  for (const t of m.towns) {
    const days = t.population === 0 ? 0 : Math.round(t.stock / t.population);
    io.out(
      `  ${(names[t.index] ?? `Town ${t.index}`).padEnd(14)} pop ${String(t.population).padStart(4)} | grain price ${String(t.price).padStart(4)} | granary ${String(days).padStart(3)} days | land ${t.capacity}`,
    );
  }
  if (args.map) {
    io.out('map:');
    for (const row of renderMap(generateMap(args.seed, data), data.terrain)) io.out(row);
    io.out(`towns: ${names.map((n, i) => `${i + 1}=${n}`).join('  ')}`);
  }
  if (args.chronicle) {
    io.out('chronicle:');
    for (const line of buildChronicle(sim.world.events.since(0), names)) io.out(line);
  }
  io.out(`hash: ${sim.stateHash()}`);
  return 0;
}
