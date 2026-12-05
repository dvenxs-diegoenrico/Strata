#!/usr/bin/env node
// Bundles the pure simulation core (@strata/sim) and its content JSON into ONE browser ES module, so the HD-2D viewer
// can run the real simulation in a Web Worker (docs/VIEW_BRIDGE.md). Nothing in the sim checkout is modified.
//
//   node tools/viewer-3d/build-sim.mjs <sim-checkout>        # a checkout of the sim line (pnpm install done there)
//   -> tools/viewer-3d/vendor/strata-sim.js                  # git-ignored, like vendor/three
//
// <sim-checkout> defaults to the repo root once the sim line and this branch are merged (step D of the staging plan).
import { createRequire } from 'node:module';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = dirname(fileURLToPath(import.meta.url));
const simRoot = resolve(process.argv[2] ?? join(HERE, '../..'));
const entryTs = join(simRoot, 'packages/sim/src/index.ts');
if (!existsSync(entryTs)) {
  console.error(`no @strata/sim at ${entryTs}\nusage: node tools/viewer-3d/build-sim.mjs <path to a sim-line checkout>`);
  process.exit(2);
}
// esbuild ships with the sim line's own toolchain (tsx); resolve it from there so this repo needs no extra install
let esbuild;
try {
  const req = createRequire(createRequire(join(simRoot, 'package.json')).resolve('tsx/package.json'));
  esbuild = req('esbuild');
} catch {
  console.error(`esbuild not found under ${simRoot}: run \`pnpm install\` in the sim checkout first`);
  process.exit(2);
}

// Content the browser needs (the sim is pure: the host hands it parsed JSON). Only files that exist are included, so the
// bundle works on any milestone of the sim line.
const DATA = { world: ['goods', 'terrain', 'world', 'names'], people: ['mind', 'verbs', 'quirks', 'surnames'] };
const data = {};
for (const [dir, files] of Object.entries(DATA)) {
  data[dir] = {};
  for (const f of files) {
    const p = join(simRoot, 'data', dir, `${f}.json`);
    if (existsSync(p)) data[dir][f] = JSON.parse(readFileSync(p, 'utf8'));
  }
}
let commit = 'unknown';
try { commit = execFileSync('git', ['-C', simRoot, 'rev-parse', '--short', 'HEAD'], { encoding: 'utf8' }).trim(); } catch { /* not a git checkout */ }

const out = join(HERE, 'vendor/strata-sim.js');
mkdirSync(dirname(out), { recursive: true });
const result = await esbuild.build({
  stdin: {
    contents: `export * from ${JSON.stringify(entryTs)};\n` +
      `export const SIM_DATA = ${JSON.stringify(data)};\n` +
      `export const SIM_BUILD = ${JSON.stringify({ commit, builtFrom: simRoot.split('/').slice(-1)[0] })};\n`,
    resolveDir: simRoot, loader: 'ts', sourcefile: 'strata-sim-entry.ts',
  },
  bundle: true, format: 'esm', platform: 'browser', target: 'es2022', outfile: out,
  nodePaths: [join(simRoot, 'packages/sim/node_modules'), join(simRoot, 'node_modules')],
  legalComments: 'none', logLevel: 'warning',
});
if (result.errors.length) process.exit(1);
const kb = (readFileSync(out).length / 1024).toFixed(0);
console.log(`wrote ${out} (${kb} KiB) from sim commit ${commit}; data: ${Object.entries(data).map(([d, f]) => `${d}/{${Object.keys(f).join(',')}}`).join(' ')}`);
