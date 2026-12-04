import { spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../', import.meta.url));
const localEnvironment = resolve(root, '.strata.env');
if (existsSync(localEnvironment)) process.loadEnvFile(localEnvironment);
const node = process.execPath;
const cargo = process.env.STRATA_CARGO || 'cargo';
const windows = process.platform === 'win32';
const python = process.env.STRATA_PYTHON || (windows ? 'python' : 'python3');
const commands = new Map();

function add(name, usage, description, execute) {
  commands.set(name, { usage, description, execute });
}

function run(program, args) {
  const result = spawnSync(program, args, { cwd: root, stdio: 'inherit' });
  if (result.error) throw new Error(`${program}: ${result.error.message}`);
  if (result.status !== 0) {
    process.exit(result.status ?? 1);
  }
}

function nodeScript(script, args = []) {
  run(node, [script, ...args]);
}

add('jugar', '', 'Abre la campaña de escritorio en Rust.', args => {
  run(cargo, ['run', '--locked', '--release', ...args]);
});
add('pruebas', '', 'Ejecuta las pruebas de Rust.', args => {
  run(cargo, ['test', '--workspace', '--locked', '--release', ...args]);
});
add('simular', '[opciones]', 'Ejecuta informes de la campaña Rust sin gráficos.', args => {
  run(cargo, ['run', '--release', '--locked', '-p', 'strata-sim', '--bin', 'strata-report', '--', ...args]);
});
add('web', '[carpeta]', 'Compila el juego Rust para navegador.', args => {
  nodeScript('apps/native/packaging/web.mjs', args);
});
add('windows', '[opciones]', 'Genera el instalador de Windows con Inno Setup.', args => {
  run('powershell.exe', ['-NoProfile', '-File', 'apps/native/packaging/windows.ps1', '-Cargo', cargo, ...args]);
});
add('mac', '[carpeta]', 'Genera el DMG en macOS.', args => {
  run('bash', ['apps/native/packaging/macos.sh', ...args]);
});
add('demo-original', '', 'Compila y sirve la demo web original.', args => {
  nodeScript('apps/demo/build.mjs', args);
  nodeScript('apps/demo/serve.mjs');
});
add('simular-original', '[opciones]', 'Ejecuta el CLI histórico en TypeScript.', args => {
  run(node, ['--import', 'tsx', 'packages/cli/src/main.ts', ...args]);
});
add('visor', '[ruta-simulador]', 'Compila el visor HD-2D original y sirve la isla.', args => {
  nodeScript('tools/viewer-3d/build-sim.mjs', args);
  console.log('Abre http://localhost:8000/tools/viewer-3d/');
  run(python, ['-m', 'http.server', '8000', '--bind', '127.0.0.1']);
});
add('lifeline', '[archivo.html]', 'Ensamble de Lifeline para abrirlo en el navegador.', args => {
  nodeScript('tools/demo/build.mjs', args);
});
add('arte', '[comando y opciones]', 'Ejecuta las herramientas originales de pixel art.', args => {
  run(python, [resolve(root, 'tools/art-pipeline/pipeline.py'), ...(args.length ? args : ['--help'])]);
});

const [action, ...args] = process.argv.slice(2);
if (!action || ['--help', '-h', 'ayuda'].includes(action)) {
  console.log('Uso: strata.cmd <comando>   o   node tools/strata.mjs <comando>');
  for (const [name, { usage, description }] of commands) {
    console.log(`  ${(name + ' ' + usage).trimEnd().padEnd(29)} ${description}`);
  }
} else {
  try {
    const command = commands.get(action);
    if (!command) throw new Error(`Comando desconocido: ${action}. Usa --help.`);
    command.execute(args);
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}
