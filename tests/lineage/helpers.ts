import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { Simulation, createLineageDefinition, parseLifeData } from '@strata/sim';
import type { LifeData } from '@strata/sim';
import { parseMindData } from '@strata/sim';
import { loadWorldData } from '../mind/helpers';

const people = join(import.meta.dirname, '..', '..', 'data', 'people');
const read = (f: string): unknown => JSON.parse(readFileSync(join(people, f), 'utf8')) as unknown;

export const loadLifeData = (): LifeData =>
  parseLifeData({
    lifecycle: read('lifecycle.json'),
    genes: read('genes.json'),
    surnames: read('surnames.json'),
    mortality: read('mortality.json'),
    medicine: read('medicine.json'),
  });

export const loadLineageMindData = () =>
  parseMindData(read('mind.json'), read('verbs.lineage.json'), read('quirks.json'));

export const lineageDef = () =>
  createLineageDefinition(loadWorldData(), loadLineageMindData(), loadLifeData());

export const lineageSim = (
  seed = 42,
  opts: { log?: boolean; verify?: boolean; maxEntities?: number } = {},
) =>
  Simulation.create(
    lineageDef(),
    { seed, maxEntities: opts.maxEntities ?? 65_536, keepEventLog: opts.log ?? false },
    { verify: opts.verify ?? false },
  );
export type LineageSim = ReturnType<typeof lineageSim>;
export const YEAR = 8064;
