#!/usr/bin/env node
// Drafts an era rule bundle with Claude, then validates it with scripts/validate_rules.mjs and
// feeds gate errors back for a bounded number of self-corrections.
//   node scripts/generate_era_rules.mjs --era <era_id> [--laws 4] [--events 3] [--modifiers 2]
//        [--out data/era_rules/<era_id>.json] [--retries 2] [--model claude-opus-5-5]
//        [--effort medium] [--prompt-only]
// Credentials: ANTHROPIC_API_KEY (x-api-key) or ANTHROPIC_AUTH_TOKEN (Bearer). Without either, or
// with --prompt-only, it writes <out>.request.json (a ready-to-send Messages API body) and exits 0.
// Exit codes: 0 bundle written and valid (or request written), 1 still invalid after retries or
// API failure, 2 usage error.
import { readFileSync, writeFileSync, renameSync, mkdirSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { dirname, join, resolve, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { buildRegistries } from './lib/registries.mjs';
import { LIMITS } from './lib/gates.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');

function parseArgs(argv) {
  const o = { laws: 4, events: 3, modifiers: 2, retries: 2, model: 'claude-opus-5-5', effort: 'medium', promptOnly: false };
  const ints = { '--laws': [1, 12], '--events': [0, 20], '--modifiers': [0, 12], '--retries': [0, 5] };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a in ints) {
      const n = Number(argv[++i]);
      const [lo, hi] = ints[a];
      if (!Number.isInteger(n) || n < lo || n > hi) throw new Error(`${a} must be an integer in ${lo}..${hi}`);
      o[a.slice(2)] = n;
    } else if (a === '--era') o.era = argv[++i];
    else if (a === '--out') o.out = argv[++i];
    else if (a === '--model') o.model = argv[++i];
    else if (a === '--effort') o.effort = argv[++i];
    else if (a === '--prompt-only') o.promptOnly = true;
    else throw new Error(`unknown argument ${a}`);
  }
  if (!o.era) throw new Error('--era is required');
  if (!['low', 'medium', 'high', 'xhigh', 'max'].includes(o.effort)) throw new Error('--effort must be low|medium|high|xhigh|max');
  return o;
}

// Only what the model needs: this era, the legal ids, metric scales and the hard limits.
function buildContext(reg, era) {
  const tiers = reg.careers.tracks.map((t) => {
    const ok = reg.careers.tiers.filter((x) => x.track === t && x.implemented).map((x) => x.rank);
    return `${t}.r1..r${Math.max(...ok)}`;
  });
  return {
    era: { id: era.id, index: era.index, of: reg.eras.length, label: era.label,
      previous: reg.eras.find((e) => e.index === era.index - 1)?.label ?? null,
      next: reg.eras.find((e) => e.index === era.index + 1)?.label ?? null },
    factions: reg.factions.map((f) => `${f.id} (${f.name})`),
    statutes: reg.statutes.map((s) => s.id),
    metrics: reg.metrics.map((m) => ({ id: m.id, range: [m.min, m.max], baseline: m.baseline,
      higher_is: m.polarity > 0 ? 'good' : 'bad', thresholds: m.thresholds })),
    career_tiers_implemented: tiers,
    discoveries: reg.discoveries.map((d) => d.id),
    endings: reg.endings.map((e) => e.id),
    limits: { ...LIMITS, delta: [-50, 50], expected_fires_per_year: '12 / (cooldown_months + 1000 / chance_permille)' },
  };
}

const SYSTEM = `You design rule content for Strata, a deterministic world and family-life simulation. You write one era rule bundle as JSON that must validate against the given JSON Schema and the given registries. Output only the JSON object, no prose and no code fence.
Design rules: every law trades a gain for a cost (at least one effect that helps and one that hurts, judged by each metric's higher_is), and at least one faction stance must oppose the others. mutually_exclusive_with links are symmetric and never self-referencing. Event cooldowns are at least limits.minCooldown and expected fires per year stay under limits.maxEventFiresPerYear. Never close a career tier r1, never close a tier that nothing in the bundle reopens, never push an ending's total weight to limits.endingLockout or below. Conditions must be reachable within each metric's range. Use only ids from the registries. Names and labels are short Spanish (the game UI is Spanish); ids are English snake_case with the law_, evt_, mod_ prefixes. Ground everything in the era: its technology, institutions and social tensions.`;

function firstJson(text) {
  const start = text.indexOf('{');
  const end = text.lastIndexOf('}');
  if (start < 0 || end <= start) throw new Error('response held no JSON object');
  return JSON.parse(text.slice(start, end + 1));
}

async function callClaude(body) {
  const headers = { 'content-type': 'application/json', 'anthropic-version': '2026-10-21',
    'anthropic-beta': 'server-side-fallback-2026-07-01' };
  if (process.env.ANTHROPIC_API_KEY) headers['x-api-key'] = process.env.ANTHROPIC_API_KEY;
  else headers.authorization = `Bearer ${process.env.ANTHROPIC_AUTH_TOKEN}`;
  const base = process.env.ANTHROPIC_BASE_URL ?? 'https://api.anthropic.com';
  const res = await fetch(`${base}/v1/messages`, { method: 'POST', headers, body: JSON.stringify(body) });
  const msg = await res.json();
  if (!res.ok) throw new Error(`API ${res.status}: ${msg.error?.type ?? ''} ${msg.error?.message ?? ''}`);
  if (msg.stop_reason === 'refusal') throw new Error(`model declined (${msg.stop_details?.category ?? 'no category'})`);
  if (msg.stop_reason === 'max_tokens') throw new Error('response hit max_tokens; lower the counts');
  return msg;
}

function validate(file) {
  const r = spawnSync(process.execPath, [join(root, 'scripts/validate_rules.mjs'), file, '--json'], { encoding: 'utf8' });
  if (r.status === 2) throw new Error(`validator could not run: ${r.stderr.trim()}`);
  const parsed = JSON.parse(r.stdout);
  const report = parsed.reports[0];
  return { ok: r.status === 0, report,
    errors: report.findings.filter((f) => f.severity === 'error').map((f) => `${f.code} ${f.path}: ${f.message}`),
    warnings: report.findings.filter((f) => f.severity === 'warn').map((f) => `${f.code} ${f.path}: ${f.message}`) };
}

async function main() {
  let o;
  try { o = parseArgs(process.argv.slice(2)); } catch (e) { console.error(`usage error: ${e.message}`); return 2; }
  const reg = buildRegistries(root);
  const era = reg.eras.find((e) => e.id === o.era);
  if (!era) { console.error(`usage error: unknown era "${o.era}"; known: ${reg.eras.map((e) => e.id).join(', ')}`); return 2; }
  const out = resolve(o.out ?? join(root, 'data/era_rules', `${era.id}.json`));
  mkdirSync(dirname(out), { recursive: true });

  const schema = JSON.parse(readFileSync(join(root, 'schemas/world_rules.schema.json'), 'utf8'));
  delete schema.description;
  const task = `Write the bundle for era_id "${era.id}" with exactly ${o.laws} laws, ${o.events} faction_events and ${o.modifiers} world_modifiers. Set "$schema": "../../schemas/world_rules.schema.json" and "version": 1.`;
  const messages = [{ role: 'user', content:
    `<schema>${JSON.stringify(schema)}</schema>\n<registries>${JSON.stringify(buildContext(reg, era))}</registries>\n${task}` }];
  const body = { model: o.model, max_tokens: 16000, system: SYSTEM, output_config: { effort: o.effort },
    fallbacks: 'default', messages };

  if (o.promptOnly || !(process.env.ANTHROPIC_API_KEY || process.env.ANTHROPIC_AUTH_TOKEN)) {
    const reqFile = out.replace(/\.json$/, '') + '.request.json';
    writeFileSync(reqFile, JSON.stringify(body, null, 1) + '\n');
    console.log(`No API call made${o.promptOnly ? ' (--prompt-only)' : ' (set ANTHROPIC_API_KEY or ANTHROPIC_AUTH_TOKEN, or run `ant auth login`)'}.`);
    console.log(`Request body: ${relative(root, reqFile)} (~${Math.round(JSON.stringify(body).length / 4)} tokens)`);
    console.log('Send it to POST /v1/messages with headers anthropic-version: 2026-10-21 and anthropic-beta: server-side-fallback-2026-07-01,');
    console.log(`save the JSON reply as ${relative(root, out)}, then run: node scripts/validate_rules.mjs ${relative(root, out)}`);
    return 0;
  }

  const candidate = out.replace(/\.json$/, '') + '.candidate.json';
  for (let attempt = 0; attempt <= o.retries; attempt++) {
    let msg, bundle;
    try {
      msg = await callClaude(body);
      const text = msg.content.filter((b) => b.type === 'text').map((b) => b.text).join('');
      bundle = firstJson(text);
    } catch (e) {
      console.error(`attempt ${attempt + 1}: ${e.message}`);
      if (!msg) return 1;
      body.messages.push({ role: 'assistant', content: msg.content },
        { role: 'user', content: `That was not a parseable JSON object (${e.message}). Reply with the corrected JSON object only.` });
      continue;
    }
    writeFileSync(candidate, JSON.stringify(bundle, null, 1) + '\n');
    const v = validate(candidate);
    console.log(`attempt ${attempt + 1}: ${v.ok ? 'valid' : `${v.errors.length} gate error(s)`}${v.warnings.length ? `, ${v.warnings.length} warning(s)` : ''}`);
    if (v.ok) {
      renameSync(candidate, out);
      v.warnings.forEach((w) => console.log(`  warn ${w}`));
      if (v.report.metrics) console.log(`  dry-run endings ${JSON.stringify(v.report.metrics.endings_pct)}`);
      console.log(`wrote ${relative(root, out)}`);
      return 0;
    }
    v.errors.forEach((e) => console.log(`  ${e}`));
    body.messages.push({ role: 'assistant', content: msg.content }, { role: 'user', content:
      `validate_rules.mjs rejected the bundle:\n${v.errors.join('\n')}\nFix every error (keep the counts) and reply with the full corrected JSON object only.` });
  }
  console.error(`still invalid after ${o.retries + 1} attempt(s); last candidate left at ${relative(root, candidate)}`);
  return 1;
}

process.exitCode = await main();
