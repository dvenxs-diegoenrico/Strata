import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { build } from 'esbuild';

const directory = fileURLToPath(new URL('./', import.meta.url));
const defaultHtml = fileURLToPath(new URL('../../dist/lifeline/index.html', import.meta.url));
const [first, second] = process.argv.slice(2);
const bundleOnly = first === '--engine-only';
if (first === '--help' || first === '-h') {
  console.log('node tools/demo/build.mjs [archivo.html]');
  console.log('node tools/demo/build.mjs --engine-only [archivo.js]');
  process.exit(0);
}

const output = resolve(bundleOnly
  ? second || resolve(directory, 'engine.bundle.js')
  : first || defaultHtml);
const bundle = await build({
  entryPoints: [resolve(directory, 'engine.ts')],
  bundle: true,
  format: 'iife',
  globalName: 'StrataEngine',
  target: 'es2020',
  minify: true,
  write: false,
});
const engine = bundle.outputFiles[0].text;
mkdirSync(dirname(output), { recursive: true });
if (bundleOnly) {
  writeFileSync(output, engine);
} else {
  const template = readFileSync(resolve(directory, 'template.html'), 'utf8');
  const placeholder = '/*ENGINE*/';
  if (!template.includes(placeholder)) throw new Error('Falta el punto de montaje de Lifeline.');
  writeFileSync(output, template.replace(placeholder, () => engine.replace(/<\/script/gi, '<\\/script')));
}
console.log(output);
