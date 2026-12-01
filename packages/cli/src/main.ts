import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { runCli } from './run';

process.exitCode = runCli(process.argv.slice(2), {
  out: (s) => console.log(s),
  err: (s) => console.error(s),
  now: () => performance.now(),
  readText: (p) => readFileSync(p, 'utf8'),
  defaultDataDir: join(import.meta.dirname, '..', '..', '..', 'data', 'economy'),
});
