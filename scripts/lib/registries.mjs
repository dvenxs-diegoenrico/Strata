// Derives the ID registries that era rule bundles may reference, straight from the repo's real
// content and sim sources, so generators and validators never check against guessed IDs.
// Pure apart from reading files; `buildRegistries(root)` returns the same object for the same tree.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

const readJson = (root, rel) => JSON.parse(readFileSync(join(root, rel), 'utf8'));

// Factions: the council's interest groups (`GROUP_KEYS` in campaign/council.rs), which are also
// the keys of every statute's `prefs` in data/world/statutes.json.
function factions(root) {
  const src = readFileSync(join(root, 'packages/sim-rust/src/campaign/council.rs'), 'utf8');
  const keys = /GROUP_KEYS:\s*\[&str;\s*\d+\]\s*=\s*\[([^\]]*)\]/.exec(src);
  const labels = /pub const GROUPS:\s*\[&str;\s*\d+\]\s*=\s*\[([^\]]*)\]/.exec(src);
  if (!keys || !labels) throw new Error('council.rs: GROUP_KEYS/GROUPS not found');
  const parse = (m) => [...m[1].matchAll(/"([^"]+)"/g)].map((x) => x[1]);
  const ids = parse(keys);
  const names = parse(labels);
  const statutes = readJson(root, 'data/world/statutes.json').statutes;
  for (const s of statutes) {
    const prefKeys = Object.keys(s.prefs).sort().join(',');
    if (prefKeys !== [...ids].sort().join(',')) {
      throw new Error(`statutes.json ${s.id}: prefs keys ${prefKeys} differ from council GROUP_KEYS`);
    }
  }
  return ids.map((id, i) => ({ id, name: names[i] }));
}

// Eras: the 7-era timeline the sim names by index (data/art/recipes/era_signifiers.json), with
// the Spanish label and the techniques each needs from data/world/discoveries.json (`requires`
// null: no rule in the sim reaches that era yet).
function eras(root) {
  const byId = new Map(readJson(root, 'data/world/discoveries.json').eras.map((e) => [e.id, e]));
  return readJson(root, 'data/art/recipes/era_signifiers.json').eras.map((e) => ({
    id: e.key,
    index: e.index,
    label: e.label,
    labelEs: byId.get(e.key)?.label ?? null,
    requires: byId.get(e.key)?.requires ?? null,
  }));
}

// Career tiers: `<track>.r<rank>` for every rank of every track in data/world/careers.json.
// Ranks above `ranksImplemented` exist in data but the sim never reaches them yet.
function careers(root) {
  const c = readJson(root, 'data/world/careers.json');
  const tiers = [];
  for (const t of c.tracks) {
    t.ranks.forEach((r, i) => {
      tiers.push({
        id: `${t.id}.r${i + 1}`,
        track: t.id,
        rank: i + 1,
        title: r.title,
        implemented: i + 1 <= c.ranksImplemented && !r.locked,
      });
    });
  }
  return { tracks: c.tracks.map((t) => t.id), tiers };
}

// Discoveries: the medicine ladder (data/people/medicine.json, island-wide knowledge) and the
// techniques of the discovery layer (data/world/discoveries.json, held town by town), then those
// the letters ladder adds (data/world/letters.json, `ladder: true`; its edits to existing
// techniques are not repeated here).
function discoveries(root) {
  const medicine = readJson(root, 'data/people/medicine.json').tiers.map((t) => ({
    id: `medicine.${t.id.toLowerCase()}`,
    kind: 'medicine',
    label: t.label,
    unlockKnowledge: t.unlockKnowledge,
  }));
  const techniques = readJson(root, 'data/world/discoveries.json').techniques.map((t) => ({
    id: t.id,
    kind: 'technique',
    label: t.label,
    field: t.field,
    threshold: t.threshold,
    requires: t.requires,
    opensRank: t.opensRank ?? null,
  }));
  const ladder = readJson(root, 'data/world/letters.json').techniques.map((t) => ({
    id: t.id,
    kind: 'technique',
    label: t.label,
    field: t.field,
    threshold: t.threshold,
    requires: t.requires,
    opensRank: t.opensRank ?? null,
    ladder: true,
  }));
  return [...medicine, ...techniques, ...ladder];
}

// Endings: the sim has no ending table. These are the run-ending outcomes the built layers can
// produce (thresholds read from their data files) plus the designed play-mode fail states
// (docs/STRATA_OVERVIEW.md). Only `built` ones are simulated by the dry run.
function endings(root) {
  const polity = readJson(root, 'data/world/polity.json');
  const rebellion = readJson(root, 'data/world/rebellion.json');
  const unrest = readJson(root, 'data/world/unrest.json');
  return [
    { id: 'continuity', status: 'built', collapse: false, rule: 'none of the others fire during the era' },
    { id: 'deposition', status: 'built', collapse: true, rule: `seat.legitimacy < ${polity.depositionBelow}`,
      params: { below: polity.depositionBelow } },
    {
      id: 'civil_war', status: 'built', collapse: true,
      rule: `a rising (town.unrest >= ${rebellion.seethingAt} for ${rebellion.seethingMonths} months and seat.legitimacy < ${rebellion.legitimacyBelow}) that fights on for fightingMonths`,
      params: { seethingAt: rebellion.seethingAt, months: rebellion.seethingMonths, legitimacyBelow: rebellion.legitimacyBelow, fightingMonths: 3 },
    },
    { id: 'famine', status: 'built', collapse: true, rule: 'town.harvest_permille < 700 for 12 months and at least starvationPermille of the town starved in them',
      params: { below: 700, months: 12, starvationPermille: 10 } },
    { id: 'riot_cycle', status: 'built', collapse: false, rule: `town.unrest >= ${unrest.riotAt} at least 3 times`,
      params: { riotAt: unrest.riotAt, count: 3, afterRiot: unrest.afterRiot } },
    { id: 'line_extinct', status: 'designed', collapse: true, rule: 'Dynasty mode fail state' },
    { id: 'institution_dissolves', status: 'designed', collapse: true, rule: 'Patron mode fail state' },
  ];
}

// Metrics: the state fields an effect or condition may name. Scales, baselines and thresholds come
// from the data files that drive those systems. `polarity` +1 means higher is better for the realm.
function metrics(root) {
  const unrest = readJson(root, 'data/world/unrest.json');
  const polity = readJson(root, 'data/world/polity.json');
  const statutes = readJson(root, 'data/world/statutes.json');
  const laws = readJson(root, 'data/world/laws.json');
  const traits = readJson(root, 'data/world/traits.json');
  const med = readJson(root, 'data/people/medicine.json');
  const harvest = (traits.traits ?? traits).map((t) => t.harvestPermille);
  const sanit = med.tiers.map((t) => t.sanitation);
  return [
    { id: 'town.unrest', min: 0, max: 1000, baseline: unrest.afterRiot, polarity: -1,
      source: 'data/world/unrest.json', thresholds: { protest: unrest.protestAt, riot: unrest.riotAt } },
    { id: 'seat.legitimacy', min: 0, max: 1000, baseline: polity.startLegitimacy, polarity: 1,
      source: 'data/world/polity.json', thresholds: { deposition: polity.depositionBelow } },
    { id: 'town.treasury_per_person', min: 0, max: 400, baseline: 60, polarity: 1,
      source: 'data/world/statutes.json',
      thresholds: { low: statutes.treasuryLowPerPerson, high: statutes.treasuryHighPerPerson } },
    { id: 'town.harvest_permille', min: 500, max: 1500, baseline: 1000, polarity: 1,
      source: 'data/world/traits.json', thresholds: { traitMin: Math.min(...harvest), traitMax: Math.max(...harvest) } },
    { id: 'town.watch_permille', min: 0, max: laws.watch.maxPermille, baseline: laws.watch.basePermille, polarity: 1,
      source: 'data/world/laws.json', thresholds: {} },
    { id: 'town.theft_permille', min: 0, max: 100, baseline: laws.theft.basePermille, polarity: -1,
      source: 'data/world/laws.json', thresholds: { desperate: laws.theft.desperatePermille } },
    { id: 'town.sanitation', min: 0, max: 1000, baseline: 0, polarity: 1,
      source: 'data/people/medicine.json', thresholds: { best: Math.max(...sanit) } },
  ];
}

export function buildRegistries(root) {
  const statutes = readJson(root, 'data/world/statutes.json').statutes;
  return {
    version: 1,
    note: 'Generated by scripts/extract_registries.mjs from repo data; do not edit by hand.',
    eras: eras(root),
    factions: factions(root),
    statutes: statutes.map((s) => ({ id: s.id, name: s.name, levels: ['low', 'mid', 'high'] })),
    careers: careers(root),
    discoveries: discoveries(root),
    endings: endings(root),
    metrics: metrics(root),
  };
}

export const REGISTRY_PATH = 'data/registries/registries.json';
