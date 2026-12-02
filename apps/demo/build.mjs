// Bundles the demo (sim + data + UI) into dist/demo for any static file server.
import { build } from 'esbuild';
import { cpSync, mkdirSync, rmSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, '..', '..');
const out = join(root, 'dist', 'demo');
rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
await build({
  entryPoints: [join(here, 'src', 'main.ts')],
  outfile: join(out, 'bundle.js'),
  bundle: true,
  format: 'esm',
  target: 'es2022',
  sourcemap: true,
  minify: process.argv.includes('--minify'),
  alias: { '@strata/sim': join(root, 'packages', 'sim', 'src', 'index.ts') },
  loader: { '.json': 'json' },
  logLevel: 'info',
});
cpSync(join(here, 'index.html'), join(out, 'index.html'));
cpSync(join(here, 'style.css'), join(out, 'style.css'));
cpSync(join(root, 'assets', 'packed'), join(out, 'assets'), {
  recursive: true,
  filter: (src) =>
    !src.includes('scenes') && !src.endsWith('_normal.png') && !src.includes('palette_lut'),
});
console.log(`demo built in ${out}`);
