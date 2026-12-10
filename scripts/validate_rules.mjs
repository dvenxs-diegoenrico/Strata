#!/usr/bin/env node
// Validates era rule bundles through four gates; exits 0 only when every file passes.
//   node scripts/validate_rules.mjs [FILE|DIR ...] [--json] [--strict] [--no-sim]
//                                   [--model auto|rust|js] [--seeds N] [--runs N]
//                                   [--years N] [--seed N] [--builtin]
// No arguments: every *.json under data/era_rules/. Gate 4 runs the Rust sim
// (target/release/strata-report, or $STRATA_REPORT) when it is built, else the JS model;
// --model forces one. Exit codes: 0 pass, 1 gate errors (or warnings with --strict), 2 usage or I/O error.
import { readFileSync, readdirSync, statSync, existsSync } from 'node:fs';
import { dirname, join, resolve, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { buildRegistries, REGISTRY_PATH } from './lib/registries.mjs';
import { validateSchema } from './lib/schema_check.mjs';
import { gateReferences, gateBalance } from './lib/gates.mjs';
import { dryRun, gateSimulation } from './lib/evaluator.mjs';
import { findReport, rustDryRun, gateRustSimulation, rustMetrics } from './lib/rust_sim.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const SCHEMA_PATH = 'schemas/world_rules.schema.json';

function parseArgs(argv) {
  const opts = { files: [], json: false, strict: false, sim: true, builtin: false, model: 'auto', seeds: 3, runs: 200, years: 25, seed: 42 };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    const num = () => {
      const n = Number(argv[++i]);
      if (!Number.isInteger(n) || n <= 0) throw new Error(`${a} needs a positive integer`);
      return n;
    };
    if (a === '--json') opts.json = true;
    else if (a === '--strict') opts.strict = true;
    else if (a === '--no-sim') opts.sim = false;
    else if (a === '--builtin') opts.builtin = true;
    else if (a === '--runs') opts.runs = num();
    else if (a === '--seeds') opts.seeds = num();
    else if (a === '--model') {
      opts.model = argv[++i];
      if (!['auto', 'rust', 'js'].includes(opts.model)) throw new Error('--model takes auto, rust or js');
    }
    else if (a === '--years') opts.years = num();
    else if (a === '--seed') opts.seed = num();
    else if (a === '-h' || a === '--help') opts.help = true;
    else if (a.startsWith('--')) throw new Error(`unknown flag ${a}`);
    else opts.files.push(a);
  }
  return opts;
}

function expand(paths) {
  const list = paths.length ? paths : [join(root, 'data/era_rules')];
  const out = [];
  for (const p of list) {
    if (!existsSync(p)) throw new Error(`no such file: ${p}`);
    if (statSync(p).isDirectory()) {
      for (const f of readdirSync(p).sort()) if (f.endsWith('.json')) out.push(join(p, f));
    } else out.push(p);
  }
  if (!out.length) throw new Error('no bundle files found');
  return out;
}

async function validateFile(file, schema, reg, opts) {
  const report = { file: relative(root, resolve(file)), gates: {}, findings: [], metrics: null };
  const add = (gate, list) => {
    report.gates[gate] = list.some((f) => f.severity === 'error') ? 'fail' : 'pass';
    report.findings.push(...list.map((f) => ({ gate, ...f })));
  };
  let bundle;
  try {
    bundle = JSON.parse(readFileSync(file, 'utf8'));
  } catch (e) {
    add(1, [{ code: 'J001', severity: 'error', path: '/', message: `invalid JSON: ${e.message}` }]);
    return report;
  }
  const g1 = await validateSchema(schema, bundle, { forceBuiltin: opts.builtin });
  report.schemaEngine = g1.engine;
  add(1, g1.errors.map((e) => ({ ...e, severity: 'error' })));
  if (report.gates[1] === 'fail') return report;
  add(2, gateReferences(bundle, reg, schema));
  add(3, gateBalance(bundle, reg));
  if (!opts.sim) return report;
  if (report.gates[2] === 'fail' || report.gates[3] === 'fail') {
    report.gates[4] = 'skipped';
    return report;
  }
  if (opts.report) {
    const result = rustDryRun(opts.report, file, opts);
    add(4, gateRustSimulation(bundle, result));
    if (!result.refused) report.metrics = rustMetrics(bundle, result);
    return report;
  }
  const result = dryRun(bundle, reg, opts);
  add(4, gateSimulation(bundle, reg, result));
  const pct = (t) => Object.fromEntries(Object.entries(t.endings).sort().map(([k, n]) => [k, Math.round((n / result.runs) * 100)]));
  report.metrics = {
    model: 'abstract monthly model (scripts/lib/evaluator.mjs), not the Rust sim',
    runs: result.runs, years: result.years, seed: result.seed,
    endings_pct: pct(result.candidate), baseline_endings_pct: pct(result.baseline),
    final_means: result.candidate.finals, baseline_final_means: result.baseline.finals,
    law_enact_pct: Object.fromEntries(bundle.laws.map((l) => [l.id, Math.round(((result.candidate.lawCount.get(l.id) ?? 0) / result.runs) * 100)])),
    event_fires_per_year: Object.fromEntries(bundle.faction_events.map((e) => [e.id, +((result.candidate.fireCount.get(e.id) ?? 0) / (result.runs * result.years)).toFixed(2)])),
  };
  return report;
}

function printText(report) {
  const status = (g) => report.gates[g] ?? '-';
  console.log(`${report.file}: schema ${status(1)} | refs ${status(2)} | balance ${status(3)} | dry-run ${status(4)}`);
  for (const f of report.findings) {
    console.log(`  ${f.severity === 'error' ? 'ERROR' : 'warn '} G${f.gate} ${f.code} ${f.path}: ${f.message}`);
  }
  if (report.metrics?.history) {
    const m = report.metrics;
    console.log(`  dry run (${m.runs} seeds x ${m.years} y from seed ${m.seed}; ${m.model})`);
    console.log(`    history  ${JSON.stringify(m.history)}`);
    console.log(`    baseline ${JSON.stringify(m.baseline_history)}`);
    console.log(`    law towns ${JSON.stringify(m.law_towns)}`);
    console.log(`    events/town/y ${JSON.stringify(m.event_fires_per_town_year)}`);
  } else if (report.metrics) {
    const m = report.metrics;
    console.log(`  dry run (${m.runs} runs x ${m.years} y, seed ${m.seed}; ${m.model})`);
    console.log(`    endings  ${JSON.stringify(m.endings_pct)}  baseline ${JSON.stringify(m.baseline_endings_pct)}`);
    console.log(`    final    ${JSON.stringify(m.final_means)}`);
    console.log(`    laws %   ${JSON.stringify(m.law_enact_pct)}`);
    console.log(`    events/y ${JSON.stringify(m.event_fires_per_year)}`);
  }
}

async function main() {
  let opts;
  try {
    opts = parseArgs(process.argv.slice(2));
  } catch (e) {
    console.error(`usage error: ${e.message}`);
    return 2;
  }
  if (opts.help) {
    console.log(readFileSync(fileURLToPath(import.meta.url), 'utf8').split('\n').slice(1, 9).join('\n'));
    return 0;
  }
  let files, schema, reg;
  try {
    files = expand(opts.files);
    schema = JSON.parse(readFileSync(join(root, SCHEMA_PATH), 'utf8'));
    reg = buildRegistries(root);
  } catch (e) {
    console.error(`error: ${e.message}`);
    return 2;
  }
  if (opts.sim && opts.model !== 'js') {
    opts.report = findReport(root);
    if (!opts.report && opts.model === 'rust') {
      console.error('error: no strata-report build; run cargo build --release -p strata-sim');
      return 2;
    }
  }
  const stale = [];
  const onDisk = existsSync(join(root, REGISTRY_PATH)) ? readFileSync(join(root, REGISTRY_PATH), 'utf8') : '';
  if (onDisk !== JSON.stringify(reg, null, 1) + '\n') {
    stale.push({ gate: 2, code: 'R000', severity: 'error', path: REGISTRY_PATH, message: 'registry is stale; run node scripts/extract_registries.mjs' });
  }
  const reports = [];
  for (const f of files) {
    const r = await validateFile(f, schema, reg, opts);
    r.findings.unshift(...stale);
    reports.push(r);
  }
  const failed = reports.some((r) => r.findings.some((f) => f.severity === 'error' || (opts.strict && f.severity === 'warn')));
  if (opts.json) console.log(JSON.stringify({ ok: !failed, reports }, null, 1));
  else {
    reports.forEach(printText);
    console.log(failed ? 'FAILED' : 'OK');
  }
  return failed ? 1 : 0;
}

process.exitCode = await main();
