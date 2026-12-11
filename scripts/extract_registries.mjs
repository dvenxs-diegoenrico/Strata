#!/usr/bin/env node
// Writes data/registries/registries.json from the repo's real data. `--check` exits 1 if stale.
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { buildRegistries, REGISTRY_PATH } from './lib/registries.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const out = join(root, REGISTRY_PATH);
const text = JSON.stringify(buildRegistries(root), null, 1) + '\n';

if (process.argv.includes('--check')) {
  let current = '';
  try { current = readFileSync(out, 'utf8'); } catch { /* missing counts as stale */ }
  if (current !== text) {
    console.error(`R000 ${REGISTRY_PATH} is stale: run node scripts/extract_registries.mjs`);
    process.exit(1);
  }
  console.log(`${REGISTRY_PATH} up to date`);
} else {
  mkdirSync(dirname(out), { recursive: true });
  writeFileSync(out, text);
  console.log(`wrote ${REGISTRY_PATH}`);
}
