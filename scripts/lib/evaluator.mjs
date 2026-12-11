// Gate 4: headless dry run of an era rule bundle. The Rust sim (strata-report) cannot load
// rule bundles yet (that needs a new campaign layer behind a replay version), so this is an
// abstract, seeded, integer-only monthly model of the built political loop: unrest, legitimacy,
// treasury, harvest and faction satisfaction, with thresholds read from the registry (which reads
// them from data/world/*.json). It answers "does this bundle tilt the era toward collapse or make
// rules dead?", not "what exactly happens in the game".

function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));
const cmp = { lt: (a, b) => a < b, lte: (a, b) => a <= b, eq: (a, b) => a === b, gte: (a, b) => a >= b, gt: (a, b) => a > b };

function runOnce(bundle, reg, seed, months) {
  const r = rng(seed);
  const M = new Map(reg.metrics.map((m) => [m.id, m]));
  const E = new Map(reg.endings.map((e) => [e.id, e.params ?? {}]));
  const s = Object.fromEntries(reg.metrics.map((m) => [m.id, m.baseline]));
  const fac = Object.fromEntries(reg.factions.map((f) => [f.id, 500]));
  const clout = Object.fromEntries(reg.factions.map((f) => [f.id, Math.floor(1000 / reg.factions.length)]));
  const enacted = new Set();
  const weight = new Map();
  const statute = {};
  const lastFire = new Map();
  const fires = new Map();
  const mods = [];
  const known = new Set(reg.discoveries.filter((d) => d.unlockKnowledge === 0).map((d) => d.id));
  let seething = 0, famine = 0, riots = 0, closedGates = 0, harvestTarget = 1000;

  const holds = (c) => c.kind === 'metric' ? cmp[c.op](s[c.metric], c.value)
    : c.kind === 'faction' ? cmp[c.op](fac[c.faction], c.value)
    : c.kind === 'law' ? (c.op === 'enacted') === enacted.has(c.law)
    : (c.op === 'known') === known.has(c.discovery);
  // Laws and modifiers are standing rules: their metric deltas move the equilibrium the metric
  // drifts back to. Events are one-off shocks that fade.
  const shift = Object.fromEntries(reg.metrics.map((m) => [m.id, 0]));
  const apply = (effects, sign = 1, standing = false) => {
    for (const e of effects) {
      if (e.kind === 'metric') {
        const m = M.get(e.target);
        // Deltas are points on a 0..1000 scale; scale to the metric's own range.
        const step = Math.trunc((e.delta * sign * (m.max - m.min)) / 1000) || e.delta * sign;
        s[e.target] = clamp(s[e.target] + step, m.min, m.max);
        if (standing) shift[e.target] += step;
      } else if (e.kind === 'faction') fac[e.target] = clamp(fac[e.target] + e.delta * sign * 4, 0, 1000);
      else if (e.kind === 'ending_weight') weight.set(e.target, (weight.get(e.target) ?? 0) + e.delta * sign);
      else if (e.kind === 'statute') statute[e.target] = sign > 0 ? e.level : 'mid';
      else if (e.kind === 'career_gate' && e.op === 'close') closedGates += sign;
    }
  };
  const w = (id) => (weight.get(id) ?? 0) * 2 - (weight.get('continuity') ?? 0);

  for (let month = 0; month < months; month++) {
    // Weather: each year draws a harvest target (bad years are deeper than good ones, as with
    // the sim's rain cycle); other metrics drift slowly toward baseline with noise.
    if (month % 12 === 0) harvestTarget = 1000 + Math.trunc((r() - 0.62) * 560);
    for (const m of reg.metrics) {
      const noise = Math.round((r() * 2 - 1) * (m.max - m.min) / 80);
      const target = clamp((m.id === 'town.harvest_permille' ? harvestTarget : m.baseline) + shift[m.id], m.min, m.max);
      const pull = m.id === 'town.harvest_permille' ? 3 : 24;
      s[m.id] = clamp(s[m.id] + Math.trunc((target - s[m.id]) / pull) + noise, m.min, m.max);
    }
    for (const f of Object.keys(fac)) fac[f] = clamp(fac[f] + Math.trunc((500 - fac[f]) / 24), 0, 1000);
    // Coupling between the built layers.
    const um = M.get('town.unrest'), tm = M.get('town.treasury_per_person');
    if (s['town.harvest_permille'] < 900) s['town.unrest'] += Math.trunc((900 - s['town.harvest_permille']) / 20);
    if (s['town.treasury_per_person'] < tm.thresholds.low) s['town.unrest'] += 5;
    for (const f of Object.keys(fac)) if (fac[f] < 300) s['town.unrest'] += Math.trunc((300 - fac[f]) / 40);
    if (statute.levy === 'high') { s['town.treasury_per_person'] += 2; s['town.unrest'] += 1; }
    if (statute.works === 'high') { s['town.treasury_per_person'] -= 1; s['town.unrest'] -= 2; }
    if (s['town.unrest'] > um.thresholds.protest) s['seat.legitimacy'] -= Math.trunc((s['town.unrest'] - um.thresholds.protest) / 30);
    s['seat.legitimacy'] += 2;
    for (const m of reg.metrics) s[m.id] = clamp(s[m.id], m.min, m.max);

    // Medicine discoveries arrive on a slow schedule (one tier per ~6 years). Techniques of the
    // discovery layer are never held in this model (the layer is off unless the real sim runs).
    if (month % 72 === 71) {
      const next = reg.discoveries.find((d) => d.kind === 'medicine' && !known.has(d.id));
      if (next) known.add(next.id);
    }
    // Modifiers: apply when their requirements hold; additive permanent ones reapply yearly.
    for (const [i, m] of bundle.world_modifiers.entries()) {
      const active = mods.find((x) => x.i === i);
      if (!active && (m.requires ?? []).every(holds)) { apply(m.effects, 1, true); mods.push({ i, at: month }); }
      else if (active && m.duration_months > 0 && month - active.at === m.duration_months) {
        apply(m.effects, -1, true);
        if (m.stacking !== 'unique') mods.splice(mods.indexOf(active), 1);
      } else if (active && m.duration_months === 0 && m.stacking === 'additive' && (month - active.at) % 12 === 0) apply(m.effects, 1, true);
    }
    // Yearly council: the best-supported eligible law passes if clout backs it.
    if (month % 12 === 0) {
      let best = null, bestScore = 0;
      for (const l of bundle.laws) {
        if (enacted.has(l.id) || l.mutually_exclusive_with.some((x) => enacted.has(x))) continue;
        if (!(l.enact_conditions ?? []).every(holds)) continue;
        const score = Object.entries(l.faction_stance).reduce((a, [f, st]) => a + st * clout[f] * (fac[f] + 250), 0) + r() * 1e5;
        if (score > bestScore) { best = l; bestScore = score; }
      }
      if (best) {
        enacted.add(best.id);
        apply(best.effects, 1, true);
        for (const [f, st] of Object.entries(best.faction_stance)) fac[f] = clamp(fac[f] + st * 30, 0, 1000);
      }
    }
    for (const ev of bundle.faction_events) {
      const last = lastFire.get(ev.id) ?? -1e9;
      if (month - last < ev.cooldown_months || !ev.trigger.every(holds)) continue;
      if (r() * 1000 >= ev.chance_permille) continue;
      lastFire.set(ev.id, month);
      fires.set(ev.id, (fires.get(ev.id) ?? 0) + 1);
      apply(ev.choices[Math.floor(r() * ev.choices.length)].effects);
    }

    // Endings.
    const dep = E.get('deposition'), cw = E.get('civil_war'), fam = E.get('famine'), rc = E.get('riot_cycle');
    if (s['seat.legitimacy'] < dep.below + w('deposition')) return end('deposition');
    seething = s['town.unrest'] >= cw.seethingAt - w('civil_war') ? seething + 1 : 0;
    if (seething >= cw.months && s['seat.legitimacy'] < cw.legitimacyBelow + w('civil_war')) return end('civil_war');
    famine = s['town.harvest_permille'] < fam.below + w('famine') ? famine + 1 : 0;
    if (famine >= fam.months) return end('famine');
    if (s['town.unrest'] >= rc.riotAt - w('riot_cycle')) { riots++; s['town.unrest'] = rc.afterRiot; }
  }
  return end(riots >= E.get('riot_cycle').count ? 'riot_cycle' : 'continuity');

  function end(ending) {
    return { ending, state: { ...s }, enacted, fires, closedGates };
  }
}

export function dryRun(bundle, reg, { runs = 200, years = 25, seed = 42 } = {}) {
  const months = years * 12;
  const tally = (b) => {
    const endings = {};
    const lawCount = new Map();
    const fireCount = new Map();
    const finals = Object.fromEntries(reg.metrics.map((m) => [m.id, 0]));
    for (let i = 0; i < runs; i++) {
      const out = runOnce(b, reg, (seed * 1000003 + i) >>> 0, months);
      endings[out.ending] = (endings[out.ending] ?? 0) + 1;
      for (const id of out.enacted) lawCount.set(id, (lawCount.get(id) ?? 0) + 1);
      for (const [id, n] of out.fires) fireCount.set(id, (fireCount.get(id) ?? 0) + n);
      for (const k of Object.keys(finals)) finals[k] += out.state[k];
    }
    for (const k of Object.keys(finals)) finals[k] = Math.round(finals[k] / runs);
    return { endings, lawCount, fireCount, finals };
  };
  const empty = { ...bundle, laws: [], faction_events: [], world_modifiers: [] };
  return { runs, years, seed, candidate: tally(bundle), baseline: tally(empty) };
}

export function gateSimulation(bundle, reg, result, limits = {}) {
  const { maxCollapse = 0.6, maxDominant = 0.85, maxShift = 0.25, maxFiresPerYear = 3 } = limits;
  const out = [];
  const collapseIds = new Set(reg.endings.filter((e) => e.collapse).map((e) => e.id));
  const share = (t, pred) => Object.entries(t.endings).filter(([k]) => pred(k)).reduce((a, [, n]) => a + n, 0) / result.runs;
  const c = result.candidate;
  const collapse = share(c, (k) => collapseIds.has(k));
  const base = share(result.baseline, (k) => collapseIds.has(k));
  if (collapse > maxCollapse) {
    out.push({ code: 'S001', severity: 'error', path: '/', message: `collapse endings in ${(collapse * 100).toFixed(0)}% of runs (max ${maxCollapse * 100}%)` });
  }
  if (collapse - base > maxShift) {
    out.push({ code: 'S006', severity: 'warn', path: '/', message: `bundle raises collapse share by ${((collapse - base) * 100).toFixed(0)} points over the empty bundle` });
  }
  for (const [id, n] of Object.entries(c.endings)) {
    const before = (result.baseline.endings[id] ?? 0) / result.runs;
    if (n / result.runs > Math.max(maxDominant, before + 0.05)) {
      out.push({ code: 'S002', severity: 'warn', path: '/', message: `ending ${id} in ${((n / result.runs) * 100).toFixed(0)}% of runs: history is one-note` });
    }
  }
  bundle.laws.forEach((l, i) => {
    if (!c.lawCount.get(l.id)) out.push({ code: 'S003', severity: 'warn', path: `/laws/${i}`, message: `${l.id} was never enacted in ${result.runs} runs` });
  });
  bundle.faction_events.forEach((ev, i) => {
    const perYear = (c.fireCount.get(ev.id) ?? 0) / (result.runs * result.years);
    if (perYear === 0) out.push({ code: 'S004', severity: 'warn', path: `/faction_events/${i}`, message: `${ev.id} never fired` });
    if (perYear > maxFiresPerYear) {
      out.push({ code: 'S005', severity: 'error', path: `/faction_events/${i}`, message: `${ev.id} fired ${perYear.toFixed(2)}/yr on average (max ${maxFiresPerYear})` });
    }
  });
  return out;
}
