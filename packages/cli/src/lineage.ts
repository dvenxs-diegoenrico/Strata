import {
  CAL,
  Simulation,
  buildLineageChronicle,
  createLineageDefinition,
  generateMap,
  parseLifeData,
  parseMindData,
  parseWorldData,
  renderDemography,
  renderHouses,
  renderLongestDescent,
  renderMap,
  renderTree,
  summarizeLife,
  summarizeMind,
  summarizeWorld,
  ticksForDays,
  toCalendar,
  townName,
} from '@strata/sim';
import type { SimConfig } from '@strata/sim';
import { CliError } from './args';
import type { CliArgs } from './args';
import type { CliIo } from './run';

/**
 * The permanent lineage archive spends one entity slot per person ever born and never frees it, on top of the live
 * people, households and houses. 65_536 slots hold roughly 300 years of a ~1,000 person world (about 12 births per
 * 1,000 per year and a population cap in the births system); births blocked by capacity are counted and printed
 * in the demography report (`births blocked by capacity`), never silent.
 */
const MAX_ENTITIES = 65_536;
const TREE_GENERATIONS = 8;
const TREE_LINES = 120;
const TOP_HOUSES = 10;

/** `--world lineage`: the M5 world (life + births, ageing, marriage, sickness, death, inheritance, houses). */
export function runLineage(args: CliArgs, io: CliIo): number {
  const read = (dir: string, f: string): unknown =>
    JSON.parse(io.readText(`${dir}/${f}`)) as unknown;
  const worldDir = args.dataDir ?? `${io.dataRoot}/world`;
  const peopleDir = `${io.dataRoot}/people`;
  const data = parseWorldData(
    read(worldDir, 'goods.json'),
    read(worldDir, 'terrain.json'),
    read(worldDir, 'world.json'),
    read(worldDir, 'names.json'),
  );
  const mind = parseMindData(
    read(peopleDir, 'mind.json'),
    read(peopleDir, 'verbs.lineage.json'),
    read(peopleDir, 'quirks.json'),
  );
  const life = parseLifeData({
    lifecycle: read(peopleDir, 'lifecycle.json'),
    genes: read(peopleDir, 'genes.json'),
    surnames: read(peopleDir, 'surnames.json'),
    mortality: read(peopleDir, 'mortality.json'),
    medicine: read(peopleDir, 'medicine.json'),
  });
  const cfg: SimConfig = {
    seed: args.seed,
    maxEntities: MAX_ENTITIES,
    keepEventLog: args.chronicle,
  };
  const sim = Simulation.create(createLineageDefinition(data, mind, life), cfg);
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
  const names = m.towns.map((town) => townName(args.seed, town.index, data.names));
  const cal = toCalendar(sim.tick);
  io.out(
    `STRATA lineage (M5) | seed ${args.seed} | ${m.towns.length} towns on a ${data.world.map.width}x${data.world.map.height} map`,
  );
  io.out(
    `ticks: ${sim.tick} (${cal.year} y ${cal.month * CAL.daysPerMonth + cal.dayOfMonth} d ${cal.hour} h in-game)`,
  );
  io.out(`elapsed: ${elapsed.toFixed(1)} ms`);
  io.out(`population: ${m.population} (starved ${m.starved}) | households: ${m.households}`);
  io.out(
    `money: ${m.money} (created ${m.created}, destroyed ${m.destroyed}) | treasury ${m.treasury} | conserved: yes`,
  );
  const mind4 = summarizeMind(sim.world, t);
  io.out(
    `minds: ${mind4.population} | decisions ${mind4.decisions} | mood ${mind4.meanMood}/255 | working ${mind4.employedShare / 10}%`,
  );
  const summary = summarizeLife(sim.world, t, sim.tick);
  if (args.demography) for (const line of renderDemography(summary)) io.out(line);
  if (args.houses) for (const line of renderHouses(sim.world, t, TOP_HOUSES)) io.out(line);
  if (args.tree !== undefined) {
    const root = args.tree === 'auto' ? summary.longestRoot : args.tree;
    if (!sim.world.store(t.lineage).has(root))
      throw new CliError(`--tree: no lineage record #${args.tree}`);
    for (const line of renderLongestDescent(sim.world, t)) io.out(line);
    io.out(`tree of #${root} (up to ${TREE_GENERATIONS} generations):`);
    for (const line of renderTree(sim.world, t, root, TREE_GENERATIONS, TREE_LINES)) io.out(line);
  }
  if (args.map) {
    io.out('map:');
    for (const row of renderMap(generateMap(args.seed, data), data.terrain)) io.out(row);
    io.out(`towns: ${names.map((n, i) => `${i + 1}=${n}`).join('  ')}`);
  }
  if (args.chronicle) {
    io.out('chronicle:');
    for (const line of buildLineageChronicle(sim.world.events.since(0))) io.out(line);
  }
  io.out(`hash: ${sim.stateHash()}`);
  return 0;
}
