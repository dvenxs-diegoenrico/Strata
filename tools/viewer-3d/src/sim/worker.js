// Web Worker that owns the REAL simulation (@strata/sim, bundled by build-sim.mjs) and posts a compact view model to the
// viewer. The viewer never reaches into sim stores: everything it shows comes through `view()` / `person()` below.
// Contract: docs/VIEW_BRIDGE.md. Pure read-only access except `submit` (timestamped commands = replayable).
import * as S from '../../vendor/strata-sim.js';

let sim = null, T = null, names = [], focus = 0, cursor = 0, seed = 42, verbIds = [], quirkIds = [], commands = [];
const feed = [];                    // recent readable events (all towns), newest last, capped
const FEED_MAX = 1200;
const byActor = new Map();          // focus-town person/household -> their last events (Life ledger "story")
const ACTOR_MAX = 12, ACTORS_MAX = 2000;
let hungerWeek = -1, hungerTally = new Map();  // focus town: who went hungry in the week being drained
const PEOPLE_MAX = 400;             // focus-town people sent per view (the M4 towns hold ~170-280)
const seasonOfMonth = (m) => Math.floor(m / 3) % 4;   // mirrors sim world/climate.ts seasonOfMonth (0 spring .. 3 winter)
/** column read by entity id (stores are SoA typed arrays indexed by the id's slot) */
const col = (store, name, id) => store.columns[name][S.idIndex(id)];

function start(opts) {
  seed = opts.seed ?? 42;
  const d = S.SIM_DATA;
  const data = S.parseWorldData(d.world.goods, d.world.terrain, d.world.world, d.world.names);
  const mind = S.parseMindData(d.people.mind, d.people.verbs, d.people.quirks);
  sim = S.Simulation.create(S.createLifeDefinition(data, mind), { seed, maxEntities: 4096, keepEventLog: true });
  T = sim.def.tokens;
  verbIds = [...T.compiled.verbIds];
  quirkIds = mind.quirks.map((q) => q.id);
  commands = sim.def.schema.commands.map((c) => c.type).sort();
  const w = S.summarizeWorld(sim.world, T);
  names = w.towns.map((t) => S.townName(seed, t.index, data.names));
  // the village on screen is the most populous town (a real town of this seed, not a fixture)
  focus = opts.town ?? [...w.towns].sort((a, b) => b.population - a.population || a.index - b.index)[0].index;
  cursor = 0; feed.length = 0; byActor.clear(); hungerWeek = -1; hungerTally = new Map();
  drainEvents();
  return { seed, names, focus, verbIds, quirkIds, commands, build: S.SIM_BUILD, hash: sim.stateHash() };
}

// ---------------------------------------------------------------- events -> readable feed (with causes for "Why?")
const townOf = (e) => (typeof e.payload.town === 'number' ? e.payload.town : -1);
function describe(e) {
  const tn = names[townOf(e)] ?? '';
  switch (e.type) {
    case 'weather.year': return `${tn}: ${e.payload.frost ? 'a late frost' : 'the year\'s weather'} sets the harvest at ${Math.round(Number(e.payload.permille) / 10)}%`;
    case 'harvest.result': return `${tn} brings in ${e.payload.grain} grain (${Math.round(Number(e.payload.permille) / 10)}% of a normal year)`;
    case 'market.price_spike': return `${tn}: grain jumps to ${e.payload.price} coins`;
    case 'market.price_normalised': return `${tn}: grain eases back to ${e.payload.price} coins`;
    case 'climate.cycle': return `A new rain cycle begins (${e.payload.years} years)`;
    case 'person.hungry': return `#${e.actors[0] ?? '?'} (household ${e.payload.household}) goes hungry`;
    case 'person.starved': return `#${e.actors[0] ?? '?'} of household ${e.payload.household} starves to death`;
    case 'household.dissolved': return `A household dies out; its estate (${e.payload.estate} coins) goes to the treasury`;
    case 'mind.gift': return `#${e.actors[0] ?? '?'} helps the household of #${e.actors[1] ?? '?'}`;
    case 'mind.friendship': return `#${e.actors[0] ?? '?'} and #${e.actors[1] ?? '?'} become friends`;
    case 'mind.rivalry': return `#${e.actors[0] ?? '?'} and #${e.actors[1] ?? '?'} become rivals`;
    case 'command.issued': return `Your order: ${e.payload.type ?? e.label}`;
    default: return e.label || e.type;
  }
}
// noisy, per-person events are kept only for the focus town's people (and only the dramatic ones everywhere)
const ALWAYS = new Set(['weather.year', 'harvest.result', 'market.price_spike', 'market.price_normalised', 'climate.cycle',
  'person.starved', 'household.dissolved', 'command.issued', 'command.rejected']);
/** town ordinal of a person (via their household's residence) or of a household; -1 if unknown */
function townOfActor(id) {
  const P = sim.world.store(T.person), R = sim.world.store(T.residence), towns = sim.world.store(T.town);
  const hh = P.has(id) ? col(P, 'household', id) : id;
  if (!R.has(hh)) return -1;
  const tid = col(R, 'town', hh);
  return towns.has(tid) ? col(towns, 'ordinal', tid) : -1;
}
/** hunger is a crowd story: one line per week for the focus town ("84 villagers went hungry this week", distinct
 *  people), whose Why? follows one real sufferer's causes. Other towns only make the feed when someone starves. */
function flushHunger() {
  const h = hungerTally.get(focus);
  if (h) feed.push({ id: h.sample.id, tick: h.sample.tick, type: 'town.hungry', town: focus,
    text: `${names[focus]}: ${h.who.size} ${h.who.size === 1 ? 'villager' : 'villagers'} went hungry this week`, actors: [], causes: [...h.sample.causes] });
  hungerTally = new Map();
}
function remember(id, item) {
  let list = byActor.get(id);
  if (!list) { if (byActor.size >= ACTORS_MAX) byActor.delete(byActor.keys().next().value); list = []; byActor.set(id, list); }
  list.push(item);
  if (list.length > ACTOR_MAX) list.shift();
}
function drainEvents() {
  const evs = sim.world.events.since(cursor);
  cursor += evs.length;
  for (const e of evs) {
    let town = townOf(e);
    if (town < 0 && e.actors.length) town = townOfActor(e.actors[0]);
    const week = Math.floor(e.tick / 168);
    if (week !== hungerWeek) { flushHunger(); hungerWeek = week; }
    const item = { id: e.id, tick: e.tick, type: e.type, town, text: describe(e), actors: [...e.actors], causes: [...e.causes] };
    if (town === focus) for (const a of e.actors) remember(a, item);
    if (e.type === 'person.hungry') {
      const h = hungerTally.get(town) ?? { who: new Set(), sample: e };
      h.who.add(e.actors[0]); hungerTally.set(town, h);
      continue;
    }
    if (!ALWAYS.has(e.type) && town !== focus) continue;
    if (e.type === 'mind.gift') continue;          // ~50 a week: everyday kindness lives in each person's story, not the feed
    if ((e.type === 'mind.friendship' || e.type === 'mind.rivalry') && feed.some((f) => f.tick === e.tick && f.type === e.type &&
      f.actors[0] === e.actors[1] && f.actors[1] === e.actors[0])) continue;   // a bond is one story, not two (A->B and B->A)
    feed.push(item);
  }
  if (feed.length > FEED_MAX) feed.splice(0, feed.length - FEED_MAX);
}
/** cause chain of one event, oldest cause first (walks `causes` through the full event log) */
function why(id) {
  const out = [], seen = new Set(), stack = [id];
  while (stack.length && out.length < 12) {
    const e = sim.world.events.get(stack.pop());
    if (!e || seen.has(e.id)) continue;
    seen.add(e.id);
    out.push({ id: e.id, tick: e.tick, type: e.type, text: describe(e) });
    for (const c of e.causes) stack.push(c);
  }
  return out.reverse();
}

// ---------------------------------------------------------------- view model
function view() {
  const cal = S.toCalendar(sim.tick);
  const w = S.summarizeWorld(sim.world, T);
  const towns = w.towns.map((t) => ({ index: t.index, name: names[t.index], population: t.population, workers: t.workers,
    price: t.price, granaryDays: t.population ? Math.round(t.stock / t.population) : 0, yield: t.yield, lever: t.lever }));
  // focus-town people
  const P = sim.world.store(T.person), Y = sim.world.store(T.psyche), M = sim.world.store(T.mind);
  const pc = P.columns, yc = Y.columns, mc = M.columns;
  const people = [];
  P.forEachIndex((i) => {
    if (people.length >= PEOPLE_MAX) return;
    const id = P.idAt(i);
    if (townOfActor(id) !== focus) return;
    const lv = Y.hasIndex(i) ? yc.lastVerb[i] : 0;
    people.push({ id, household: pc.household[i], hunger: pc.hunger[i], employed: pc.employed[i],
      mood: Y.hasIndex(i) ? yc.mood[i] : 0, verb: lv ? verbIds[lv - 1] : null, dayOffset: M.hasIndex(i) ? mc.dayOffset[i] : 0 });
  });
  const mind = S.summarizeMind(sim.world, T);
  return {
    tick: sim.tick, cal: { ...cal, season: seasonOfMonth(cal.month) },
    world: { population: w.population, households: w.households, starved: w.starved, money: w.money },
    mind: { meanMood: mind.meanMood, employedShare: mind.employedShare, friendships: mind.friendships, rivalries: mind.rivalries },
    focus, towns, people, feed: feed.slice(-60),
  };
}
function person(id) {
  const P = sim.world.store(T.person);
  if (!P.has(id)) return { id, alive: false };
  const M = sim.world.store(T.mind), Y = sim.world.store(T.psyche), mc = M.columns, yc = Y.columns, i = S.idIndex(id);
  const traits = Object.fromEntries(S.TRAIT_IDS.map((k) => [k, mc[k][i]]));
  const values = Object.fromEntries(S.VALUE_IDS.map((k) => [k, mc[`v_${k}`][i]]));
  const quirks = [0, 1, 2].map((k) => mc[`quirk${k}`][i]).filter((q) => q > 0).map((q) => quirkIds[q - 1] ?? `quirk ${q}`);
  const hh = col(P, 'household', id);
  const members = [];
  P.forEachIndex((j) => { if (P.columns.household[j] === hh) members.push(P.idAt(j)); });
  const ledger = S.ledgerOfWorld(sim.world);
  const lv = yc.lastVerb[i];
  return {
    id, alive: true, household: hh, coins: ledger.balance(hh), members, town: townOfActor(id),
    hunger: col(P, 'hunger', id), employed: col(P, 'employed', id), traits, values, quirks,
    needs: { energy: yc.energy[i], social: yc.social[i], comfort: yc.comfort[i], meaning: yc.meaning[i] },
    mood: yc.mood[i], verb: lv ? verbIds[lv - 1] : null, dayOffset: mc.dayOffset[i],
    opinions: S.listOpinions(yc, i).map((o) => ({ ...o, alive: P.has(o.who) })),
    story: [...(byActor.get(id) ?? []), ...(byActor.get(hh) ?? [])].sort((a, b) => a.id - b.id).slice(-ACTOR_MAX),
  };
}

// ---------------------------------------------------------------- messages
self.onmessage = (ev) => {
  const { id, op, args = {} } = ev.data;
  let result;
  try {
    if (op === 'start') result = start(args);
    else if (!sim) throw new Error('call start first');
    else if (op === 'advance') {               // run N ticks (the host paces real time), then return a fresh view
      const n = Math.max(0, Math.min(args.ticks | 0, 24 * 336));
      if (n) sim.advanceTicks(n);
      drainEvents();
      result = view();
    } else if (op === 'view') result = view();
    else if (op === 'person') result = person(args.id);
    else if (op === 'why') result = why(args.id);
    else if (op === 'submit') {                // a player order: a timestamped command, applied at the next tick
      if (!commands.includes(args.type)) throw new Error(`the simulation has no command "${args.type}" yet`);
      sim.submit(args.type, args.payload, sim.tick + 1);
      result = { queued: true, tick: sim.tick + 1 };
    } else if (op === 'hash') result = { tick: sim.tick, hash: sim.stateHash() };
    else throw new Error(`unknown op ${op}`);
    self.postMessage({ id, ok: true, result });
  } catch (e) {
    self.postMessage({ id, ok: false, error: e instanceof Error ? e.message : String(e) });
  }
};
