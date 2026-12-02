import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import {
  Simulation,
  createEconomyDefinition,
  parseEconomyData,
  summarizeEconomy,
} from '@strata/sim';
import type { EconomyData } from '@strata/sim';

const dataDir = join(import.meta.dirname, '..', '..', 'data', 'economy');
export const loadEconomyData = (): EconomyData =>
  parseEconomyData(
    JSON.parse(readFileSync(join(dataDir, 'goods.json'), 'utf8')) as unknown,
    JSON.parse(readFileSync(join(dataDir, 'economy.json'), 'utf8')) as unknown,
  );

export const econDef = (data = loadEconomyData()) => createEconomyDefinition(data);
export const econSim = (seed = 42, opts: { log?: boolean; verify?: boolean } = {}) =>
  Simulation.create(
    econDef(),
    { seed, maxEntities: 1024, keepEventLog: opts.log ?? false },
    { verify: opts.verify ?? false },
  );
export const summary = (s: ReturnType<typeof econSim>) => summarizeEconomy(s.world, s.def.tokens);

/** Advance in monthly steps (672 ticks), asserting all invariants after each month. */
export function runChecked(
  s: ReturnType<typeof econSim>,
  years: number,
  onMonth?: (month: number) => void,
): void {
  const months = years * 12;
  for (let m = 0; m < months; m++) {
    s.advanceTicks(672);
    s.world.assertConsistent();
    onMonth?.(m);
  }
}
