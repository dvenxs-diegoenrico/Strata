import { parseLifecycleData, type LifecycleData } from './dataSchemas';
import { parseMortalityData, type MortalityData } from './mortalityData';
import type { MedicineData } from './medicineData';

export interface LifeData extends LifecycleData {
  readonly mortality: MortalityData;
  readonly medicine: MedicineData;
}

/** Validates every lifecycle-world data file at once. Pure: callers do the file I/O. */
export function parseLifeData(files: {
  lifecycle: unknown;
  genes: unknown;
  surnames: unknown;
  mortality: unknown;
  medicine: unknown;
}): LifeData {
  return {
    ...parseLifecycleData(files.lifecycle, files.genes, files.surnames),
    ...parseMortalityData(files.mortality, files.medicine),
  };
}
