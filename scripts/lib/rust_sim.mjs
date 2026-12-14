// Gate 4 on the real simulation: runs `strata-report` (packages/sim-rust) with the candidate
// bundle and without the era layer, on the same seeds, and compares the histories.
// The sim has no endings yet, so this gate reads what it does have: coin conservation,
// depositions, risings, riots, hunger deaths and population, plus per-law and per-event counts.
import { spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { join, resolve } from 'node:path';

// The systems the game enables (`CampaignOptions::GAME` in packages/sim-rust), as in CLAUDE.md.
export const GAME_LAYERS = [
  '--careers', '--trade', '--state', '--justice', '--rumors', '--unrest', '--polity', '--council',
  '--rebellion', '--diplomacy', '--migration', '--funerals', '--floods', '--spoilage', '--economy',
];

/** Path of a built strata-report, or null. STRATA_REPORT overrides the default release build. */
export function findReport(root) {
  const candidates = [
    process.env.STRATA_REPORT,
    join(root, 'target/release/strata-report'),
    join(root, 'target/release/strata-report.exe'),
  ].filter(Boolean);
  return candidates.find((p) => existsSync(p)) ?? null;
}

function runReport(bin, args) {
  const out = spawnSync(bin, args, { encoding: 'utf8', maxBuffer: 64 << 20 });
  if (out.error) throw new Error(`strata-report: ${out.error.message}`);
  if (out.status !== 0) {
    const reason = (out.stderr || '').split('\n')[0] || `exit ${out.status}`;
    return { refused: reason };
  }
  const line = out.stdout.split('\n').find((l) => l.startsWith('era-json '));
  if (!line) throw new Error('strata-report printed no era-json line (rebuild it: cargo build --release -p strata-sim)');
  return JSON.parse(line.slice('era-json '.length));
}

/**
 * Runs `seeds` seeds from `seed` for `years`, with the bundle file and as a baseline without the
 * layer. Returns { seeds, years, seed, candidate: [...], baseline: [...] } or { refused }.
 */
export function rustDryRun(bin, file, { seeds = 3, years = 25, seed = 42 } = {}) {
  const candidate = [];
  const baseline = [];
  for (let k = 0; k < seeds; k++) {
    const common = ['--seed', String(seed + k), '--years', String(years), ...GAME_LAYERS, '--era-json'];
    const run = runReport(bin, [...common, '--era-bundle', resolve(file)]);
    if (run.refused) return { refused: run.refused };
    candidate.push(run);
    baseline.push(runReport(bin, common));
  }
  return { seeds, years, seed, candidate, baseline };
}

const sum = (runs, key) => runs.reduce((a, r) => a + r[key], 0);

export function gateRustSimulation(bundle, result, limits = {}) {
  const { maxFiresPerYear = 2, maxTurmoil = 1.5, minPopulation = 0.6 } = limits;
  const out = [];
  if (result.refused) {
    return [{ code: 'S010', severity: 'error', path: '/', message: `the Rust sim refused the bundle: ${result.refused}` }];
  }
  const { candidate: c, baseline: b } = result;
  if (c.some((r) => !r.conserved)) {
    out.push({ code: 'S007', severity: 'error', path: '/', message: 'coins were not conserved in the sim (a ledger bug, not a content error: report it)' });
  }
  const pop = sum(c, 'population') / Math.max(1, sum(b, 'population'));
  if (pop < minPopulation) {
    out.push({ code: 'S008', severity: 'error', path: '/', message: `population ends at ${(pop * 100).toFixed(0)}% of the run without the bundle (min ${minPopulation * 100}%)` });
  }
  const turmoil = (runs) => sum(runs, 'depositions') + sum(runs, 'risings');
  if (turmoil(c) > turmoil(b) * maxTurmoil + 5) {
    out.push({ code: 'S006', severity: 'warn', path: '/', message: `depositions and risings ${turmoil(c)} against ${turmoil(b)} without the bundle` });
  }
  bundle.laws.forEach((l, i) => {
    if (!c.some((r) => r.towns.some((t) => t.laws.includes(l.id)))) {
      out.push({ code: 'S003', severity: 'warn', path: `/laws/${i}`, message: `${l.id} was never enacted in any town of ${c.length} runs` });
    }
  });
  const townYears = c.reduce((a, r) => a + r.towns.length * (r.months / 12), 0);
  bundle.faction_events.forEach((ev, i) => {
    const fired = c.reduce((a, r) => a + (r.event_fires[ev.id] ?? 0), 0);
    const perYear = fired / Math.max(1, townYears);
    if (fired === 0) out.push({ code: 'S004', severity: 'warn', path: `/faction_events/${i}`, message: `${ev.id} never fired` });
    if (perYear > maxFiresPerYear) {
      out.push({ code: 'S005', severity: 'error', path: `/faction_events/${i}`, message: `${ev.id} fired ${perYear.toFixed(2)}/yr per town (max ${maxFiresPerYear})` });
    }
  });
  return out;
}

export function rustMetrics(bundle, result) {
  const per = (runs) => ({
    population: sum(runs, 'population'), riots: sum(runs, 'riots'), depositions: sum(runs, 'depositions'),
    risings: sum(runs, 'risings'), hunger_deaths: sum(runs, 'hunger_deaths'),
  });
  const c = result.candidate;
  const townYears = c.reduce((a, r) => a + r.towns.length * (r.months / 12), 0);
  return {
    model: 'Rust sim (strata-report --era-bundle), game layers',
    runs: result.seeds, years: result.years, seed: result.seed,
    history: per(c), baseline_history: per(result.baseline),
    law_towns: Object.fromEntries(bundle.laws.map((l) => [l.id, c.reduce((a, r) => a + r.towns.filter((t) => t.laws.includes(l.id)).length, 0)])),
    event_fires_per_town_year: Object.fromEntries(bundle.faction_events.map((e) => [e.id, +(c.reduce((a, r) => a + (r.event_fires[e.id] ?? 0), 0) / Math.max(1, townYears)).toFixed(2)])),
  };
}
