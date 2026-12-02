// Web Worker that owns the REAL simulation (@strata/sim, bundled by build-sim.mjs) and posts a compact view model to the
// viewer. The viewer never reaches into sim stores: everything it shows comes through `view()` / `person()` below.
// Contract: docs/VIEW_BRIDGE.md. Pure read-only access except `submit` (timestamped commands = replayable).
import * as S from '../../vendor/strata-sim.js';

let sim = null, T = null, names = [], focus = 0, cursor = 0, seed = 42, verbIds = [], quirkIds = [], commands = [];
// M5+: when the bundle carries the sim line's own player game (apps/demo Game: names, ages, kin, decrees, goals) the
// worker plays THAT, so the 2D demo and this diorama share one rule set. Otherwise it runs the bare M4 `life` world.
let game = null;
const events = new Map();           // our own bounded index of recent events, for "Why?" (Game trims the sim's log)
const EVENTS_MAX = 80000;
const bonds = new Map();            // bond pair -> tick it last made the feed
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
  game = null; events.clear(); bonds.clear();
  if (S.Game && opts.world !== 'life') {
    game = new S.Game(seed, opts.preset ?? 'gentle');
    sim = game.sim;
    // newer Game builds hand us every event before trimming the log; older ones are stepped a day at a time (run())
    if ('onEvents' in game) game.onEvents = (evs) => ingest(evs);
    names = [...game.townNames];
  } else {
    const data = S.parseWorldData(d.world.goods, d.world.terrain, d.world.world, d.world.names);
    const mind = S.parseMindData(d.people.mind, d.people.verbs, d.people.quirks);
    sim = S.Simulation.create(S.createLifeDefinition(data, mind), { seed, maxEntities: 4096, keepEventLog: true });
    names = S.summarizeWorld(sim.world, sim.def.tokens).towns.map((t) => S.townName(seed, t.index, data.names));
  }
  T = sim.def.tokens;
  verbIds = [...T.compiled.verbIds];
  quirkIds = T.compiled.data.quirks.map((q) => q.id);
  commands = sim.def.schema.commands.map((c) => c.type).sort();
  const w = S.summarizeWorld(sim.world, T);
  // the village on screen is the most populous town (a real town of this seed, not a fixture)
  focus = opts.town ?? [...w.towns].sort((a, b) => b.population - a.population || a.index - b.index)[0].index;
  cursor = game ? sim.world.events.nextId - 1 : 0; feed.length = 0; byActor.clear(); hungerWeek = -1; hungerTally = new Map();
  drainEvents();
  return { seed, names, focus, verbIds, quirkIds, commands, build: S.SIM_BUILD, hash: sim.stateHash(),
    mode: game ? 'game' : 'life', goalYears: game ? S.GOAL_YEARS : null };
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
    case 'command.issued': return `Your order (${e.payload.command ?? e.label})`;
    case 'person.died': return `#${e.actors[0] ?? '?'} dies aged ${e.payload.age} (${e.payload.cause})`;
    case 'life.birth': return `#${e.actors[0] ?? '?'} has a child`;
    case 'life.marriage': return `#${e.actors[0] ?? '?'} and #${e.actors[1] ?? '?'} marry`;
    case 'life.sick': return `#${e.actors[0] ?? '?'} falls ill with ${e.payload.illness}`;
    case 'life.recovered': return `#${e.actors[0] ?? '?'} recovers from ${e.payload.illness}`;
    case 'mind.chosen': return `#${e.actors[0] ?? '?'} does as you chose: ${e.payload.verb}`;
    case 'mind.choice_refused': return `#${e.actors[0] ?? '?'} cannot ${e.payload.verb} at this age`;
    case 'player.choice_queued': return `You choose #${e.actors[0] ?? '?'}'s week: ${e.payload.verb}`;
    case 'world.harvest_changed': return `Your decree: the fields of ${e.payload.town === -1 ? 'every town' : names[Number(e.payload.town)] ?? 'a town'} at ${Math.round(Number(e.payload.permille) / 10)}%`;
    case 'life.techTier': return `Medicine ${Number(e.payload.to) > Number(e.payload.from) ? 'advances' : 'slips back'}: ${game?.life.medicine.tiers[Number(e.payload.to)]?.label ?? `tier ${e.payload.to}`}`;
    case 'life.houseExtinct': return e.label || 'A house dies out';
    default: return e.label || e.type;
  }
}
// noisy, per-person events are kept only for the focus town's people (and only the dramatic ones everywhere)
const ALWAYS = new Set(['weather.year', 'harvest.result', 'market.price_spike', 'market.price_normalised', 'climate.cycle',
  'person.starved', 'household.dissolved', 'command.issued', 'command.rejected', 'life.techTier', 'world.harvest_changed']);
// the focus town's life events that make the chronicle (births, deaths, marriages, illness); stage changes etc. stay personal
const LIFE_FEED = new Set(['mind.chosen', 'mind.choice_refused', 'person.died', 'life.birth', 'life.marriage', 'life.sick', 'mind.friendship', 'mind.rivalry']);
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
  // Game trims the log behind its own cursor, so in game mode we read by event id; the M4 world keeps its whole log
  const evs = game ? sim.world.events.sinceId(cursor + 1) : sim.world.events.since(cursor);
  ingest(evs);
}
function ingest(evs) {
  for (const e of evs) {
    if (game ? e.id <= cursor : false) continue;
    cursor = game ? Math.max(cursor, e.id) : cursor + 1;
    if (game) {                                    // keep what "Why?" needs; oldest out first
      events.set(e.id, { id: e.id, tick: e.tick, type: e.type, causes: [...e.causes], text: describe(e) });
      if (events.size > EVENTS_MAX) events.delete(events.keys().next().value);
    }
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
    if (!ALWAYS.has(e.type) && !LIFE_FEED.has(e.type)) continue;   // stage changes, gifts, bereavement: personal stories only          // ~50 a week: everyday kindness lives in each person's story, not the feed
    if (e.type === 'mind.friendship' || e.type === 'mind.rivalry') {   // a bond is one story, not two (A->B and B->A)
      const key = `${e.type}:${Math.min(e.actors[0], e.actors[1])}:${Math.max(e.actors[0], e.actors[1])}`;
      if (e.tick - (bonds.get(key) ?? -1e9) < 24 * 28) continue;
      bonds.set(key, e.tick);
      if (bonds.size > 5000) bonds.delete(bonds.keys().next().value);
    }
    feed.push(item);
  }
  if (feed.length > FEED_MAX) feed.splice(0, feed.length - FEED_MAX);
}
/** cause chain of one event, oldest cause first (walks `causes` through the full event log) */
function why(id) {
  const out = [], seen = new Set(), stack = [id];
  while (stack.length && out.length < 12) {
    const k = stack.pop();
    const e = game ? events.get(k) : sim.world.events.get(k);
    if (!e || seen.has(e.id)) continue;
    seen.add(e.id);
    out.push({ id: e.id, tick: e.tick, type: e.type, text: e.text ?? describe(e) });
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
      mood: Y.hasIndex(i) ? yc.mood[i] : 0, verb: lv ? verbIds[lv - 1] : null, dayOffset: M.hasIndex(i) ? mc.dayOffset[i] : 0,
      age: game ? game.ageOf(id) : null });
  });
  // display names for everyone the feed mentions (game mode; the M4 world has no names, the UI then shows #id)
  const who = {};
  if (game) for (const e of feed.slice(-60)) for (const a of e.actors) if (!(a in who)) who[a] = nameOf(a);
  const mind = S.summarizeMind(sim.world, T);
  return {
    tick: sim.tick, cal: { ...cal, season: seasonOfMonth(cal.month) },
    world: { population: w.population, households: w.households, starved: w.starved, money: w.money },
    mind: { meanMood: mind.meanMood, employedShare: mind.employedShare, friendships: mind.friendships, rivalries: mind.rivalries },
    focus, towns, people, feed: feed.slice(-60), who,
    game: game ? { providence: game.providence, goals: game.goals(), score: game.score(), over: game.over ?? null,
      year: game.year, medicine: game.tierLabel, log: game.log.slice(-8), lifeLog: game.life_log.slice(-10), followed: game.followed } : null,
  };
}
function nameOf(id) {
  try { const lin = game.linOf(id); return lin ? game.nameOfLineage(lin) : `#${id}`; } catch { return `#${id}`; }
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
    ...(game ? lineageOf(id) : {}),
  };
}
/** M5 identity from the sim line's own Game.describe: name, age, life stage, illness, kin */
function lineageOf(id) {
  const d = game.describe(id);
  if (!d) return {};
  return { lin: d.lin, name: d.name, surname: d.surname, age: d.age, stage: d.stageLabel, sex: d.sex, illness: d.illness, impairment: d.impairment,
    practice: d.practice, wealth: d.wealth, verbText: d.verb, pregnant: d.pregnant,
    spouse: d.spouse ? { id: d.spouse.id, name: d.spouse.name } : null,
    children: d.children.map((c) => ({ id: c.id, name: c.name, age: c.age })), parents: d.parents.map((q) => ({ id: q.id, name: q.name })),
    kinNames: Object.fromEntries([...(byActor.get(id) ?? []).flatMap((e) => e.actors), ...opinionIds(id)].map((a) => [a, nameOf(a)])) };
}
function opinionIds(id) {
  const Y = sim.world.store(T.psyche);
  return Y.has(id) ? S.listOpinions(Y.columns, S.idIndex(id)).map((o) => o.who) : [];
}
/** run `n` ticks; in game mode a day at a time so our event index sees every event before Game trims the log */
function run(n) {
  if (!game) { sim.advanceTicks(n); drainEvents(); return; }
  if (game.onEvents) { game.advance(n, 1e12, () => 0); return; }   // Game steps, ends decrees on time, feeds ingest()
  for (let done = 0; done < n && game.over === undefined;) {
    const k = Math.min(24 - (sim.tick % 24) || 24, n - done);
    sim.advanceTicks(k); done += k;
    drainEvents();
    game.afterTick();      // Game's own bookkeeping (year-end lines, life log); it trims events we have already indexed
  }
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
      run(n);
      result = view();
    } else if (op === 'view') result = view();
    else if (op === 'person') result = person(args.id);
    else if (op === 'why') result = why(args.id);
    else if (op === 'submit') {                // a player order: a timestamped command, applied at the next tick
      if (!commands.includes(args.type)) throw new Error(`the simulation has no command "${args.type}" yet`);
      if (game?.order) { game.order(args.type, args.payload); result = { queued: true }; }   // keeps the log in tick order
      else { sim.submit(args.type, args.payload, sim.tick + 1); result = { queued: true, tick: sim.tick + 1 }; }
    } else if (op === 'decree') {             // game mode: the sim line's own decree rules (providence, one year, then back)
      if (!game) throw new Error('decrees need the sim line Game (M5+)');
      result = { ok: game.decree(args.town ?? focus, args.kind), providence: game.providence };
    } else if (op === 'choices') {            // verbs open to this person's life stage (Game, M7 life mode)
      result = game?.choices ? game.choices(args.id) : verbIds.map((v) => ({ id: v, name: v }));
    } else if (op === 'heir') {               // eldest living child of a (dead) lineage record
      const id = game?.heirOf ? game.heirOf(args.lin) : 0;
      result = id ? { id, name: nameOf(id), age: game.ageOf(id) } : null;
    } else if (op === 'suggest') {            // 'baby' | 'elder' | 'founder' (Game.suggest), restricted to living people
      const id = game?.suggest ? game.suggest(args.kind) : 0;
      result = id ? { id, name: nameOf(id), age: game.ageOf(id), town: townOfActor(id) } : null;
    } else if (op === 'follow') {
      if (game) game.follow(args.id ?? 0);
      result = { followed: args.id ?? 0 };
    } else if (op === 'hash') result = { tick: sim.tick, hash: sim.stateHash() };
    else throw new Error(`unknown op ${op}`);
    self.postMessage({ id, ok: true, result });
  } catch (e) {
    self.postMessage({ id, ok: false, error: e instanceof Error ? e.message : String(e) });
  }
};
