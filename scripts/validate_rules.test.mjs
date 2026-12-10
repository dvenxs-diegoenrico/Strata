// node --test scripts/validate_rules.test.mjs   (Node 20+; no dependencies)
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { buildRegistries, REGISTRY_PATH } from './lib/registries.mjs';
import { validateSchema } from './lib/schema_check.mjs';
import { gateReferences, gateBalance } from './lib/gates.mjs';
import { dryRun, gateSimulation } from './lib/evaluator.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const reg = buildRegistries(root);
const schema = JSON.parse(readFileSync(join(root, 'schemas/world_rules.schema.json'), 'utf8'));
const sample = JSON.parse(readFileSync(join(root, 'data/era_rules/origins-frontier.json'), 'utf8'));
const clone = () => structuredClone(sample);
const codes = (list) => list.filter((f) => f.severity !== 'warn').map((f) => f.code);

test('registry file is fresh and grounded in repo data', () => {
  assert.equal(readFileSync(join(root, REGISTRY_PATH), 'utf8'), JSON.stringify(reg, null, 1) + '\n');
  assert.equal(reg.eras.length, 7);
  assert.deepEqual(reg.factions.map((f) => f.id), ['owners', 'people', 'faithful']);
});

test('sample bundle passes every gate', async () => {
  assert.deepEqual((await validateSchema(schema, sample, { forceBuiltin: true })).errors, []);
  assert.deepEqual(codes(gateReferences(sample, reg, schema)), []);
  assert.deepEqual(codes(gateBalance(sample, reg)), []);
  assert.deepEqual(codes(gateSimulation(sample, reg, dryRun(sample, reg, { runs: 60 }))), []);
});

test('gate 1 rejects out-of-range deltas, bad ids and unknown fields', async () => {
  const b = clone();
  b.laws[0].effects[0].delta = 80;
  b.laws[1].id = 'Private';
  b.world_modifiers[0].colour = 'red';
  const got = (await validateSchema(schema, b, { forceBuiltin: true })).errors.map((e) => e.code).sort();
  assert.deepEqual(got, ['S107', 'S109', 'S114']);
});

test('gate 2 catches unknown ids and asymmetric or self exclusions', () => {
  const b = clone();
  b.laws[0].mutually_exclusive_with = ['law_common_granary'];
  b.faction_events[2].trigger[0].discovery = 'medicine.t9';
  b.faction_events[2].choices[0].effects.push({ kind: 'career_gate', target: 'smithing.r2', op: 'open' });
  b.world_modifiers[1].effects.push({ kind: 'ending_weight', target: 'utopia', delta: 5 });
  assert.deepEqual(codes(gateReferences(b, reg, schema)).sort(), ['R003', 'R004', 'R005', 'R008', 'R009']);
});

test('gate 3 catches missing trade-offs, spam, dead triggers and lockouts', () => {
  const b = clone();
  b.laws[2].effects = [{ kind: 'metric', target: 'town.theft_permille', delta: -10 }, { kind: 'metric', target: 'town.watch_permille', delta: 20 }];
  b.faction_events[0].cooldown_months = 2;
  b.faction_events[0].chance_permille = 900;
  b.faction_events[1].trigger[0] = { kind: 'metric', metric: 'town.theft_permille', op: 'gt', value: 100 };
  b.faction_events[2].choices[0].effects.push({ kind: 'career_gate', target: 'craft.r1', op: 'close' });
  b.world_modifiers[1].effects.push({ kind: 'ending_weight', target: 'famine', delta: -50 }, { kind: 'ending_weight', target: 'famine', delta: -30 });
  assert.deepEqual(codes(gateBalance(b, reg)).sort(), ['B001', 'B002', 'B003', 'B005', 'B006', 'B007']);
});

test('gate 4 is deterministic and fails a ruinous bundle', () => {
  const doom = clone();
  doom.world_modifiers.push({ id: 'mod_bad_omens', name: 'Malos presagios', scope: 'world', stacking: 'additive',
    duration_months: 0, effects: [{ kind: 'metric', target: 'town.unrest', delta: 50 }, { kind: 'metric', target: 'seat.legitimacy', delta: -40 }] });
  const a = dryRun(doom, reg, { runs: 40 });
  assert.deepEqual(a.candidate.endings, dryRun(doom, reg, { runs: 40 }).candidate.endings);
  assert.ok(codes(gateSimulation(doom, reg, a)).includes('S001'));
});
