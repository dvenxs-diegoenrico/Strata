import type { Rng } from '../kernel/rng/rng';
import { GENE_IDS, type GeneParams } from './dataSchemas';

export { GENE_IDS };
export type GeneId = (typeof GENE_IDS)[number];
/** One person's genes, each 0..255. */
export type GeneRow = Record<GeneId, number>;

const clamp255 = (v: number): number => Math.min(255, Math.max(0, v));

/**
 * Founder genes: per gene the sum of three flat draws in +-spread (a bell with sd ~ spread), around the
 * data mean, clamped 0..255. Exactly three draws per gene, in GENE_IDS order.
 */
export function drawFounderGenes(rng: Rng, p: GeneParams): GeneRow {
  const { mean, spread } = p.founder;
  const out = {} as Record<GeneId, number>;
  for (const id of GENE_IDS) {
    const s =
      rng.nextRange(-spread, spread) +
      rng.nextRange(-spread, spread) +
      rng.nextRange(-spread, spread);
    out[id] = clamp255(mean + s);
  }
  return out;
}

/**
 * Child genes (spec 5.3). Per gene, in GENE_IDS order, exactly four draws regardless of any value:
 * mother offset, father offset (each in +-segregation), mutation roll (0..999), mutation size (+-step).
 * child = floor((mother + offM + father + offF) / 2), pulled regressionPermille toward founder.mean
 * (truncated toward zero), plus the mutation when the roll is below mutationPermille, clamped 0..255.
 * (Stream consumption is fixed except for the negligible rejection resampling inside Rng.nextInt, which
 * is itself a pure function of the stream state.)
 */
export function inheritGenes(rng: Rng, mother: GeneRow, father: GeneRow, p: GeneParams): GeneRow {
  const h = p.heredity;
  const out = {} as Record<GeneId, number>;
  for (const id of GENE_IDS) {
    const offM = rng.nextRange(-h.segregation, h.segregation);
    const offF = rng.nextRange(-h.segregation, h.segregation);
    const mutRoll = rng.nextInt(1000);
    const mutSize = rng.nextRange(-h.mutationStep, h.mutationStep);
    const blend = Math.floor((mother[id] + offM + father[id] + offF) / 2);
    const pulled = blend + Math.trunc(((p.founder.mean - blend) * h.regressionPermille) / 1000);
    out[id] = clamp255(mutRoll < h.mutationPermille ? pulled + mutSize : pulled);
  }
  return out;
}

/** Expressed trait: the stored gene minus one-time childhood stunting (never stored back into the gene). */
export function expressed(gene: number, stunting: number): number {
  return Math.max(0, gene - stunting);
}
