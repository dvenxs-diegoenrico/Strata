import { runCli } from './run';

process.exitCode = runCli(process.argv.slice(2), {
  out: (s) => console.log(s),
  err: (s) => console.error(s),
  now: () => performance.now(),
});
