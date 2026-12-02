import {
  CAL,
  Simulation,
  buildChronicle,
  createDemoDefinition,
  createEconomyDefinition,
  createLifeDefinition,
  createLineageDefinition,
  createWorldDefinition,
  generateMap,
  lineageChronicle,
  parseEconomyData,
  parseLifeData,
  parseMindData,
  parseWorldData,
  renderDemography,
  renderHouses,
  renderMap,
  renderTree,
  houseRows,
  summarizeEconomy,
  summarizeLife,
  summarizeMind,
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
  'usage: pnpm sim --seed <n> (--ticks <n> | --days <n> | --years <n>) [--world demo|economy|world|life|lineage] [--chronicle] [--map] [--demography] [--houses] [--tree auto|<id>] [--shock <year>:<permille>:<days>]...';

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
    if (args.world === 'lineage') return runLineage(args, io);
    if (args.world === 'world' || args.world === 'life') return runWorld(args, io);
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
  const cfg: SimConfig = { seed: args.seed, maxEntities: 4096, keepEventLog: args.chronicle };
  const life = args.world === 'life';
  const peopleDir = `${io.dataRoot}/people`;
  const readPeople = (f: string): unknown =>
    JSON.parse(io.readText(`${peopleDir}/${f}`)) as unknown;
  const lifeSim = life
    ? Simulation.create(
        createLifeDefinition(
          data,
          parseMindData(
            readPeople('mind.json'),
            readPeople('verbs.json'),
            readPeople('quirks.json'),
          ),
        ),
        cfg,
      )
    : undefined;
  const sim = lifeSim ?? Simulation.create(createWorldDefinition(data), cfg);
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
    life ? 'life (M4)' : 'world (M3)',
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
  if (lifeSim !== undefined) {
    const mind = summarizeMind(lifeSim.world, lifeSim.def.tokens);
    io.out(
      `minds: ${mind.population} | decisions ${mind.decisions} | max candidates ${mind.candidatesMax} | mood ${mind.meanMood}/255 | working ${mind.employedShare / 10}%`,
    );
    io.out(
      `social: ${mind.gifts} gifts (${mind.giftCoins} coins), ${mind.friendships} friendships, ${mind.rivalries} rivalries, ${mind.refused} refused`,
    );
    const total = Math.max(1, mind.decisions);
    io.out(
      `choices: ${[...mind.verbs]
        .sort((x, y) => y.count - x.count || (x.id < y.id ? -1 : 1))
        .map((v) => `${v.id} ${Math.round((v.count * 100) / total)}%`)
        .join(', ')}`,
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

function runLineage(args: CliArgs, io: CliIo): number {
  const read = (dir: string, f: string): unknown =>
    JSON.parse(io.readText(`${args.dataDir ?? io.dataRoot}/${dir}/${f}`)) as unknown;
  const world = parseWorldData(
    read('world', 'goods.json'),
    read('world', 'terrain.json'),
    read('world', 'world.json'),
    read('world', 'names.json'),
  );
  const life = parseLifeData({
    lifecycle: read('people', 'lifecycle.json'),
    genes: read('people', 'genes.json'),
    surnames: read('people', 'surnames.json'),
    mortality: read('people', 'mortality.json'),
    medicine: read('people', 'medicine.json'),
  });
  const mind = parseMindData(
    read('people', 'mind.json'),
    read('people', 'verbs.lineage.json'),
    read('people', 'quirks.json'),
  );
  const sim = Simulation.create(createLineageDefinition(world, mind, life), {
    seed: args.seed,
    maxEntities: 65_536,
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
  const t = sim.def.tokens;
  const m = summarizeWorld(sim.world, t);
  const names = m.towns.map((x) => townName(args.seed, x.index, world.names));
  header(
    io,
    'lineage (M5)',
    args,
    sim.tick,
    `${m.towns.length} towns on a ${world.world.map.width}x${world.world.map.height} map`,
  );
  io.out(`elapsed: ${elapsed.toFixed(1)} ms`);
  io.out(`population: ${m.population} (starved ${m.starved}) | households: ${m.households}`);
  io.out(
    `money: ${m.money} (created ${m.created}, destroyed ${m.destroyed}) | treasury ${m.treasury} | conserved: yes`,
  );
  const summary = summarizeLife(sim.world, t);
  for (const line of renderDemography(summary)) io.out(line);
  if (args.houses) for (const line of renderHouses(houseRows(sim.world, t), 12)) io.out(line);
  if (args.tree !== undefined)
    for (const line of renderTree(sim.world, t, args.tree === 'auto' ? 0 : Number(args.tree), 12))
      io.out(line);
  if (args.map) {
    io.out('map:');
    for (const row of renderMap(generateMap(args.seed, world), world.terrain)) io.out(row);
    io.out(`towns: ${names.map((n, i) => `${i + 1}=${n}`).join('  ')}`);
  }
  if (args.chronicle) {
    io.out('chronicle:');
    for (const line of buildChronicle(sim.world.events.since(0), names)) io.out(line);
    io.out('life chronicle:');
    for (const line of lineageChronicle(sim.world.events.since(0))) io.out(line);
  }
  io.out(`hash: ${sim.stateHash()}`);
  return 0;
}
