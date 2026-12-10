// Gates 2 (referential integrity) and 3 (balance and reachability) for an era rule bundle that
// already passed the schema. Each finding is { code, severity: 'error'|'warn', path, message }.

const err = (code, path, message) => ({ code, severity: 'error', path, message });
const warn = (code, path, message) => ({ code, severity: 'warn', path, message });

// Every effect in the bundle with its path: laws, event choices, modifiers.
function* allEffects(b) {
  for (const [i, l] of b.laws.entries()) for (const [j, e] of l.effects.entries()) yield [e, `/laws/${i}/effects/${j}`];
  for (const [i, ev] of b.faction_events.entries()) {
    for (const [c, ch] of ev.choices.entries()) {
      for (const [j, e] of ch.effects.entries()) yield [e, `/faction_events/${i}/choices/${c}/effects/${j}`];
    }
  }
  for (const [i, m] of b.world_modifiers.entries()) for (const [j, e] of m.effects.entries()) yield [e, `/world_modifiers/${i}/effects/${j}`];
}

function* allConditions(b) {
  for (const [i, l] of b.laws.entries()) for (const [j, c] of (l.enact_conditions ?? []).entries()) yield [c, `/laws/${i}/enact_conditions/${j}`];
  for (const [i, ev] of b.faction_events.entries()) for (const [j, c] of ev.trigger.entries()) yield [c, `/faction_events/${i}/trigger/${j}`];
  for (const [i, m] of b.world_modifiers.entries()) for (const [j, c] of (m.requires ?? []).entries()) yield [c, `/world_modifiers/${i}/requires/${j}`];
}

const sameSet = (a, b) => [...a].sort().join('|') === [...b].sort().join('|');

export function gateReferences(bundle, reg, schema) {
  const out = [];
  const ids = (list) => new Set(list.map((x) => x.id));
  const eras = ids(reg.eras);
  const tiers = ids(reg.careers.tiers);
  const discoveries = ids(reg.discoveries);
  const endings = ids(reg.endings);

  // The schema's closed enums must track the registry, or the two disagree on what is legal.
  const drift = [
    ['EraId', reg.eras], ['FactionId', reg.factions], ['StatuteId', reg.statutes], ['MetricId', reg.metrics],
  ];
  for (const [def, list] of drift) {
    if (!sameSet(schema.$defs[def].enum, list.map((x) => x.id))) {
      out.push(err('R002', `schema#/$defs/${def}`, `enum differs from registry: update schemas/world_rules.schema.json`));
    }
  }
  if (!eras.has(bundle.era_id)) out.push(err('R001', '/era_id', `unknown era "${bundle.era_id}"`));

  const seen = new Map();
  const declare = (id, path) => {
    if (seen.has(id)) out.push(err('R006', path, `duplicate id "${id}" (first at ${seen.get(id)})`));
    else seen.set(id, path);
  };
  bundle.laws.forEach((l, i) => declare(l.id, `/laws/${i}/id`));
  bundle.faction_events.forEach((e, i) => declare(e.id, `/faction_events/${i}/id`));
  bundle.world_modifiers.forEach((m, i) => declare(m.id, `/world_modifiers/${i}/id`));

  for (const [e, path] of allEffects(bundle)) {
    if (e.kind === 'career_gate' && !tiers.has(e.target)) {
      out.push(err('R003', `${path}/target`, `unknown career tier "${e.target}" (see registries careers.tiers)`));
    }
    if (e.kind === 'ending_weight' && !endings.has(e.target)) {
      out.push(err('R005', `${path}/target`, `unknown ending "${e.target}"; known: ${[...endings].join(', ')}`));
    }
  }
  const lawIds = new Set(bundle.laws.map((l) => l.id));
  for (const [c, path] of allConditions(bundle)) {
    if (c.kind === 'discovery' && !discoveries.has(c.discovery)) {
      out.push(err('R004', `${path}/discovery`, `unknown discovery "${c.discovery}"; known: ${[...discoveries].join(', ')}`));
    }
    if (c.kind === 'law' && !lawIds.has(c.law)) out.push(err('R010', `${path}/law`, `condition names law "${c.law}" not in this bundle`));
  }

  const byId = new Map(bundle.laws.map((l) => [l.id, l]));
  bundle.laws.forEach((l, i) => {
    for (const other of l.mutually_exclusive_with) {
      const p = `/laws/${i}/mutually_exclusive_with`;
      if (other === l.id) out.push(err('R008', p, `${l.id} lists itself as mutually exclusive`));
      else if (!byId.has(other)) out.push(err('R007', p, `unknown law "${other}"`));
      else if (!byId.get(other).mutually_exclusive_with.includes(l.id)) {
        out.push(err('R009', p, `${l.id} excludes ${other} but ${other} does not exclude ${l.id}: add it to both`));
      }
    }
  });
  bundle.world_modifiers.forEach((m, i) => {
    if (m.scope === 'faction' && !m.faction) out.push(err('R011', `/world_modifiers/${i}`, 'scope "faction" needs a "faction"'));
    if (m.scope !== 'faction' && m.faction) out.push(err('R011', `/world_modifiers/${i}`, `"faction" only allowed with scope "faction"`));
  });
  return out;
}

export const LIMITS = { minCooldown: 6, maxEventFiresPerYear: 2, maxBundleFiresPerYear: 8, endingLockout: -75 };

// Expected fires per year for an event that is checked monthly while its trigger holds:
// cooldown, then a geometric wait of 1000/chance months on average.
export const firesPerYear = (ev) => 12 / (ev.cooldown_months + 1000 / ev.chance_permille);

export function gateBalance(bundle, reg) {
  const out = [];
  const metric = new Map(reg.metrics.map((m) => [m.id, m]));
  const tier = new Map(reg.careers.tiers.map((t) => [t.id, t]));
  // Benefit sign of an effect: metric deltas weighted by polarity; faction support counts as
  // a gain for that faction (another faction's loss is a separate effect).
  const benefit = (e) => (e.kind === 'metric' ? Math.sign(e.delta * metric.get(e.target).polarity)
    : e.kind === 'faction' ? Math.sign(e.delta) : 0);

  bundle.laws.forEach((l, i) => {
    const signs = new Set(l.effects.map(benefit).filter((s) => s !== 0));
    if (!(signs.has(1) && signs.has(-1))) {
      out.push(err('B001', `/laws/${i}`, `${l.id} has no trade-off: needs at least one gain and one cost among metric/faction effects`));
    }
    const st = Object.values(l.faction_stance);
    if (st.every((s) => s >= 0) || st.every((s) => s <= 0)) {
      out.push(warn('B011', `/laws/${i}/faction_stance`, `${l.id}: no faction pulls the other way; council votes will be one-sided`));
    }
    for (const c of l.enact_conditions ?? []) {
      if (c.kind === 'law' && c.op === 'enacted' && (c.law === l.id || l.mutually_exclusive_with.includes(c.law))) {
        out.push(err('B008', `/laws/${i}/enact_conditions`, `${l.id} requires ${c.law}, which it excludes: it can never be enacted`));
      }
    }
  });

  let total = 0;
  bundle.faction_events.forEach((ev, i) => {
    const fy = firesPerYear(ev);
    total += fy;
    if (ev.cooldown_months < LIMITS.minCooldown) {
      out.push(err('B002', `/faction_events/${i}/cooldown_months`, `${ev.id}: cooldown ${ev.cooldown_months} < ${LIMITS.minCooldown} months`));
    }
    if (fy > LIMITS.maxEventFiresPerYear) {
      out.push(err('B003', `/faction_events/${i}`, `${ev.id} fires ~${fy.toFixed(1)}/yr while triggered (max ${LIMITS.maxEventFiresPerYear}): raise cooldown or lower chance`));
    }
  });
  if (total > LIMITS.maxBundleFiresPerYear) {
    out.push(warn('B004', '/faction_events', `events together fire ~${total.toFixed(1)}/yr (soft max ${LIMITS.maxBundleFiresPerYear})`));
  }

  for (const [c, path] of allConditions(bundle)) {
    if (c.kind !== 'metric') continue;
    const m = metric.get(c.metric);
    const dead = (c.op === 'lt' && c.value <= m.min) || (c.op === 'gt' && c.value >= m.max)
      || (c.op === 'lte' && c.value < m.min) || (c.op === 'gte' && c.value > m.max)
      || (c.op === 'eq' && (c.value < m.min || c.value > m.max));
    if (dead) out.push(err('B005', path, `${c.metric} ${c.op} ${c.value} can never hold (range ${m.min}..${m.max})`));
  }

  const opened = new Set();
  const closed = [];
  const endingSum = new Map();
  for (const [e, path] of allEffects(bundle)) {
    if (e.kind === 'career_gate' && e.op === 'open') opened.add(e.target);
    if (e.kind === 'career_gate' && e.op === 'close') closed.push([e, path]);
    if (e.kind === 'career_gate' && e.op === 'open' && tier.get(e.target) && !tier.get(e.target).implemented) {
      out.push(warn('B010', path, `${e.target} is beyond the ranks the sim implements; opening it has no effect yet`));
    }
    if (e.kind === 'ending_weight') endingSum.set(e.target, (endingSum.get(e.target) ?? 0) + e.delta);
  }
  for (const [e, path] of closed) {
    const t = tier.get(e.target);
    if (!t) continue;
    if (t.rank === 1) out.push(err('B006', path, `closing ${e.target} locks every entry into the ${t.track} career`));
    else if (t.implemented && !opened.has(e.target)) {
      out.push(err('B006', path, `closing ${e.target} with nothing in the bundle reopening it dead-ends the ${t.track} ladder`));
    }
  }
  for (const [id, sum] of endingSum) {
    if (sum <= LIMITS.endingLockout) {
      out.push(err('B007', '/', `ending ${id} weight totals ${sum} (<= ${LIMITS.endingLockout}): effectively locked out`));
    }
  }

  bundle.world_modifiers.forEach((m, i) => {
    if (m.stacking === 'additive' && m.duration_months === 0) {
      out.push(warn('B009', `/world_modifiers/${i}`, `${m.id}: permanent additive modifier can stack without bound`));
    }
  });
  return out;
}
