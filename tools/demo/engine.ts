// Browser adapter for the STRATA lineage world (M5). Runs the real @strata/sim engine; no sim logic lives here.
import {
  Simulation,
  createLineageDefinition,
  parseLifeData,
  parseMindData,
  parseWorldData,
  townName,
  ageYears,
  GENE_IDS,
} from '../../packages/sim/src/index';
import type { EntityId, GameEvent } from '../../packages/sim/src/index';
import goods from '../../data/world/goods.json';
import terrain from '../../data/world/terrain.json';
import world from '../../data/world/world.json';
import names from '../../data/world/names.json';
import mind from '../../data/people/mind.json';
import verbs from '../../data/people/verbs.lineage.json';
import quirks from '../../data/people/quirks.json';
import lifecycle from '../../data/people/lifecycle.json';
import genes from '../../data/people/genes.json';
import surnames from '../../data/people/surnames.json';
import mortality from '../../data/people/mortality.json';
import medicine from '../../data/people/medicine.json';

const YEAR = 8064;
const EPOCH = 100 * YEAR;

export function createGame(seed: number) {
  const wd = parseWorldData(goods, terrain, world, names);
  const def = createLineageDefinition(
    wd,
    parseMindData(mind, verbs, quirks),
    parseLifeData({ lifecycle, genes, surnames, mortality, medicine }),
  );
  const sim = Simulation.create(def, { seed, maxEntities: 65536, keepEventLog: true });
  return { sim, wd, def, seed };
}
export type Game = ReturnType<typeof createGame>;
export { townName, ageYears, GENE_IDS, YEAR, EPOCH };
export type { EntityId, GameEvent };

// ---------------------------------------------------------------- view layer (read-only except `lever`)
import { summarizeLife, ancestorsOf, childrenOf, OWN_NEED_IDS, VALUE_IDS, TRAIT_IDS } from '../../packages/sim/src/index';

const MONTHS = 12;
export interface MapView {
  w: number; h: number; biome: Uint8Array; elev: Uint8Array;
  biomes: { id: string; name: string }[];
  towns: { ord: number; name: string; x: number; y: number }[];
}
export function mapView(g: Game): MapView {
  const t = g.def.tokens;
  const grid = g.sim.world.grid(t.tiles);
  const w = g.wd.world.map.width, h = g.wd.world.map.height;
  const biome = Uint8Array.from(grid.columns.biome as unknown as ArrayLike<number>);
  const elev = Uint8Array.from(grid.columns.elevation as unknown as ArrayLike<number>);
  const towns = g.sim.world.store(t.town);
  const rows: MapView['towns'] = [];
  towns.forEachIndex((i) => {
    const ord = towns.columns.ordinal[i]!, tile = towns.columns.tile[i]!;
    rows.push({ ord, name: townName(g.seed, ord, g.wd.names), x: tile % w, y: Math.floor(tile / w) });
  });
  rows.sort((a, b) => a.ord - b.ord);
  return { w, h, biome, elev, biomes: g.wd.terrain.biomes.map((b) => ({ id: b.id, name: b.name })), towns: rows };
}

export function townStats(g: Game) {
  const t = g.def.tokens, towns = g.sim.world.store(t.town), c = towns.columns;
  const out: { ord: number; pop: number; price: number; yieldPm: number; lever: number; capacity: number }[] = [];
  towns.forEachIndex((i) => out.push({ ord: c.ordinal[i]!, pop: c.population[i]!, price: c.price[i]!, yieldPm: c.yield[i]!, lever: c.lever[i]!, capacity: c.capacity[i]! }));
  return out.sort((a, b) => a.ord - b.ord);
}

export function ageOf(g: Game, linId: number, tick = g.sim.tick): number {
  const lin = g.sim.world.store(g.def.tokens.lineage);
  return Math.floor((tick + EPOCH - lin.get(linId as EntityId, 'birthTick')) / YEAR);
}
const stageName = (g: Game, age: number) =>
  g.def.tokens.life.lifecycle.stages[g.def.tokens.tables.stageOfAge[Math.min(age, g.def.tokens.tables.stageOfAge.length - 1)]!]!.id;

export function houseName(g: Game, house: number): string {
  const t = g.def.tokens;
  const hs = g.sim.world.store(t.house);
  return hs.has(house) ? (t.life.surnames[hs.get(house as EntityId, 'name')] ?? '?') : '?';
}

export function townOfPerson(g: Game, id: number): number {
  const t = g.def.tokens, w = g.sim.world;
  const hh = w.store(t.person).get(id as EntityId, 'household');
  const rs = w.store(t.residence);
  if (!rs.has(hh)) return -1;
  const tw = w.store(t.town), tid = rs.get(hh as EntityId, 'town') as EntityId;
  return tw.has(tid) ? tw.get(tid, 'ordinal') : -1;
}

export interface LiveRow { id: number; lin: number; sex: number; age: number; stage: string; town: number; house: string; mood: number }
export function living(g: Game): LiveRow[] {
  const t = g.def.tokens, w = g.sim.world, vita = w.store(t.vita), psy = w.store(t.psyche);
  const out: LiveRow[] = [];
  vita.forEach((id, i) => {
    const lin = vita.columns.lineage[i]!;
    const age = ageOf(g, lin);
    out.push({ id, lin, sex: w.store(t.lineage).get(lin as EntityId, 'sex'), age, stage: stageName(g, age), town: townOfPerson(g, id), house: houseName(g, w.store(t.lineage).get(lin as EntityId, 'house')), mood: psy.get(id, 'mood') });
  });
  return out;
}

export function personDetail(g: Game, id: number) {
  const t = g.def.tokens, w = g.sim.world;
  const vita = w.store(t.vita);
  if (!vita.has(id)) return null;
  const lin = vita.get(id as EntityId, 'lineage');
  const L = w.store(t.lineage), psy = w.store(t.psyche), mnd = w.store(t.mind), kin = w.store(t.kin), cond = w.store(t.condition), pers = w.store(t.person);
  const age = ageOf(g, lin);
  const needs: Record<string, number> = {};
  for (const n of OWN_NEED_IDS) needs[n] = psy.get(id as EntityId, n as never);
  const values: Record<string, number> = {};
  for (const v of VALUE_IDS) values[v] = mnd.get(id as EntityId, ('v_' + v) as never);
  const traits: Record<string, number> = {};
  for (const tr of TRAIT_IDS) traits[tr] = mnd.get(id as EntityId, tr as never);
  const genes: Record<string, number> = {};
  for (const gn of GENE_IDS) genes[gn] = L.get(lin as EntityId, gn as never);
  const lv = psy.get(id as EntityId, 'lastVerb');
  const spouse = kin.get(id as EntityId, 'spouse');
  const spLin = spouse && vita.has(spouse) ? vita.get(spouse as EntityId, 'lineage') : 0;
  const opinions: { who: number; val: number }[] = [];
  for (let k = 0; k < 8; k++) {
    const who = psy.get(id as EntityId, ('ow' + k) as never), val = psy.get(id as EntityId, ('ov' + k) as never);
    if (who && vita.has(who)) opinions.push({ who, val });
  }
  return {
    id, lin, sex: L.get(lin as EntityId, 'sex'), age, stage: stageName(g, age), house: houseName(g, L.get(lin as EntityId, 'house')),
    town: townOfPerson(g, id), needs, values, traits, genes, mood: psy.get(id as EntityId, 'mood'),
    verb: lv > 0 ? g.def.tokens.compiled.verbIds[lv - 1]! : null,
    hunger: pers.get(id as EntityId, 'hunger'), employed: pers.get(id as EntityId, 'employed'),
    illness: cond.has(id) ? { id: g.def.tokens.tables.illnessIds[cond.get(id as EntityId, 'illness') - 1] ?? null, severity: cond.get(id as EntityId, 'severity') } : null,
    pregnant: kin.get(id as EntityId, 'pregnantUntil') > g.sim.tick,
    spouse, spouseLin: spLin, opinions,
  };
}

export function lineageCard(g: Game, lin: number) {
  const t = g.def.tokens, L = g.sim.world.store(t.lineage);
  if (!lin || !L.has(lin)) return null;
  const e = lin as EntityId;
  const d = L.get(e, 'deathTick');
  const age = d ? Math.floor((d - L.get(e, 'birthTick')) / YEAR) : ageOf(g, lin);
  const genes: Record<string, number> = {};
  for (const gn of GENE_IDS) genes[gn] = L.get(e, gn as never);
  const c = L.get(e, 'cause');
  return {
    lin, sex: L.get(e, 'sex'), age, alive: d === 0, born: Math.floor((L.get(e, 'birthTick') - EPOCH) / YEAR),
    died: d ? Math.floor((d - EPOCH) / YEAR) : null, cause: c ? t.tables.causeIds[c - 1]! : null, mother: L.get(e, 'mother'), father: L.get(e, 'father'),
    house: houseName(g, L.get(e, 'house')), genes, children: childrenOf(L, lin) as number[], generation: 0,
  };
}
export function ancestors(g: Game, lin: number, depth: number): number[] {
  return ancestorsOf(g.sim.world.store(g.def.tokens.lineage), lin, depth) as number[];
}
export function personOfLineage(g: Game, lin: number): number {
  const vita = g.sim.world.store(g.def.tokens.vita);
  let r = 0;
  vita.forEach((id, i) => { if (vita.columns.lineage[i] === lin) r = id; });
  return r;
}
export function demography(g: Game) { return summarizeLife(g.sim.world, g.def.tokens, g.sim.tick); }

export function drainEvents(g: Game, from: number): { events: GameEvent[]; pos: number } {
  const bus = g.sim.world.events;
  const ev = bus.since(from).slice();
  return { events: ev, pos: from + ev.length };
}
/** Trims consumed history so a long session stays inside iPad memory. The hash chain is unaffected. */
export function trimEvents(g: Game, keepLast: number): number {
  const bus = g.sim.world.events as unknown as { log: GameEvent[] };
  if (bus.log.length > keepLast * 2) bus.log.splice(0, bus.log.length - keepLast);
  return bus.log.length;
}
export function setHarvest(g: Game, town: number, permille: number) {
  g.sim.submit('world.setHarvest', { permille, town });
}
export function calendar(tick: number) {
  const year = Math.floor(tick / YEAR), month = Math.floor((tick % YEAR) / (24 * 28)), day = Math.floor((tick % (24 * 28)) / 24);
  return { year, month, day, season: Math.floor(month / 3) };
}
export { MONTHS };
