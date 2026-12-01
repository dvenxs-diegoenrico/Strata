import fc from 'fast-check';
import { describe, expect, it } from 'vitest';
import { RngStreams } from '../kernel/rng/streams';
import { GENE_IDS, GeneParamsSchema, type GeneParams } from './dataSchemas';
import { genesFixture } from './fixtures';
import { drawFounderGenes, expressed, inheritGenes, type GeneRow } from './genes';

const P: GeneParams = GeneParamsSchema.parse(genesFixture);
const stream = (seed: number, name = 't.gene') => new RngStreams(seed).stream(name);
const row = (v: number): GeneRow => {
  const r = {} as Record<string, number>;
  for (const id of GENE_IDS) r[id] = v;
  return r as GeneRow;
};
const mean = (xs: readonly number[]): number => xs.reduce((a, b) => a + b, 0) / xs.length;

describe('drawFounderGenes', () => {
  it('draws every gene in 0..255, bell-shaped around the data mean with the data spread', () => {
    const rng = stream(1);
    const xs: number[] = [];
    for (let i = 0; i < 20000; i++) {
      const g = drawFounderGenes(rng, P);
      for (const id of GENE_IDS) {
        expect(Number.isInteger(g[id]) && g[id] >= 0 && g[id] <= 255).toBe(true);
      }
      xs.push(g.intelligence);
    }
    const m = mean(xs);
    const sd = Math.sqrt(mean(xs.map((x) => (x - m) * (x - m))));
    // Sum of three uniform ints in +-spread has sd ~ spread*1.017; clamping at +-3 sd is negligible.
    // Sampling error of the mean is sd/sqrt(n) ~ 0.2, so +-1 and +-2 are generous but still tight.
    expect(Math.abs(m - P.founder.mean)).toBeLessThan(1);
    expect(Math.abs(sd - P.founder.spread)).toBeLessThan(2);
  });

  it('is deterministic for a given stream state', () => {
    expect(drawFounderGenes(stream(5), P)).toEqual(drawFounderGenes(stream(5), P));
  });
});

describe('inheritGenes', () => {
  it('children stay in 0..255 for all parent extremes', () => {
    fc.assert(
      fc.property(
        fc.integer({ min: 0, max: 255 }),
        fc.integer({ min: 0, max: 255 }),
        fc.integer({ min: 0, max: 2 ** 31 }),
        (m, f, seed) => {
          const c = inheritGenes(stream(seed), row(m), row(f), P);
          for (const id of GENE_IDS) {
            expect(Number.isInteger(c[id])).toBe(true);
            expect(c[id]).toBeGreaterThanOrEqual(0);
            expect(c[id]).toBeLessThanOrEqual(255);
          }
        },
      ),
      { numRuns: 300 },
    );
  });

  it('stays in range even with maximal segregation, mutation and zero regression', () => {
    const wild: GeneParams = {
      ...P,
      heredity: {
        segregation: 255,
        regressionPermille: 0,
        mutationPermille: 1000,
        mutationStep: 255,
      },
    };
    fc.assert(
      fc.property(
        fc.integer({ min: 0, max: 255 }),
        fc.integer({ min: 0, max: 255 }),
        fc.integer({ min: 0, max: 2 ** 31 }),
        (m, f, seed) => {
          const c = inheritGenes(stream(seed), row(m), row(f), wild);
          for (const id of GENE_IDS) expect(c[id] >= 0 && c[id] <= 255).toBe(true);
        },
      ),
      { numRuns: 200 },
    );
  });

  it('offspring mean equals mid-parent pulled toward the population mean', () => {
    const rng = stream(2);
    const xs: number[] = [];
    for (let i = 0; i < 10000; i++) xs.push(inheritGenes(rng, row(200), row(100), P).intelligence);
    const mid = 150;
    const expected = mid + ((P.founder.mean - mid) * P.heredity.regressionPermille) / 1000; // 145.6
    // Offsets are symmetric; integer halving/truncation biases by < 0.5 point; sampling error of the
    // mean of 10k draws with sd ~8 is ~0.1. A +-1 tolerance covers both with margin yet catches a
    // wrong formula (no regression would be +4.4, wrong sign -8.8).
    expect(Math.abs(mean(xs) - expected)).toBeLessThan(1);
  });

  it('mid-parent regression: children of top-decile parents average below their parents', () => {
    const rng = stream(3);
    const pop: number[] = [];
    for (let i = 0; i < 4000; i++) pop.push(drawFounderGenes(rng, P).intelligence);
    const sorted = [...pop].sort((a, b) => a - b);
    const cut = sorted[Math.floor(sorted.length * 0.9)] ?? 255;
    const top = pop.filter((x) => x >= cut);
    const kids: number[] = [];
    for (let i = 0; i + 1 < top.length; i += 2) {
      const a = top[i] ?? 0;
      const b = top[i + 1] ?? 0;
      for (let k = 0; k < 20; k++) kids.push(inheritGenes(rng, row(a), row(b), P).intelligence);
    }
    expect(mean(kids)).toBeLessThan(mean(top));
    expect(mean(kids)).toBeGreaterThan(P.founder.mean); // still above the population mean
  });

  it('parent-offspring slope on mid-parent matches 1 - regression (heritability)', () => {
    const rng = stream(4);
    const mids: number[] = [];
    const kids: number[] = [];
    for (let i = 0; i < 30000; i++) {
      const a = drawFounderGenes(rng, P).intelligence;
      const b = drawFounderGenes(rng, P).intelligence;
      mids.push((a + b) / 2);
      kids.push(inheritGenes(rng, row(a), row(b), P).intelligence);
    }
    const mm = mean(mids);
    const mk = mean(kids);
    let cov = 0;
    let vr = 0;
    for (let i = 0; i < mids.length; i++) {
      const dm = (mids[i] ?? 0) - mm;
      cov += dm * ((kids[i] ?? 0) - mk);
      vr += dm * dm;
    }
    const slope = cov / vr;
    // Design value is 1 - regressionPermille/1000 = 0.8 (shipped data). Standard error of the slope
    // is ~0.01; +-0.05 allows integer truncation and range clamping effects.
    expect(Math.abs(slope - (1 - P.heredity.regressionPermille / 1000))).toBeLessThan(0.05);
  });

  it('mutation fires at the configured rate within tolerance', () => {
    const none: GeneParams = { ...P, heredity: { ...P.heredity, mutationPermille: 0 } };
    const a = stream(6);
    const b = stream(6);
    let diff = 0;
    const n = 20000;
    for (let i = 0; i < n; i++) {
      const x = inheritGenes(a, row(128), row(128), P);
      const y = inheritGenes(b, row(128), row(128), none);
      for (const id of GENE_IDS) if (x[id] !== y[id]) diff++;
    }
    // Same stream, fixed draws per gene: genes differ only where a mutation fired with a non-zero step.
    // Expected = n*7*0.005*(2*25/51) ~ 686, binomial sd ~ 26; accept +-5 sd (~130).
    const expected = n * GENE_IDS.length * 0.005 * (50 / 51);
    expect(Math.abs(diff - expected)).toBeLessThan(130);
  });

  it('is deterministic for a given stream state', () => {
    expect(inheritGenes(stream(9), row(90), row(170), P)).toEqual(
      inheritGenes(stream(9), row(90), row(170), P),
    );
  });

  it('draw order is fixed: a gene never depends on another gene or the stream afterwards', () => {
    const m = row(100);
    const f = row(150);
    const f2 = { ...f, build: 250, eyes: 3 };
    const ra = stream(11);
    const rb = stream(11);
    const a = inheritGenes(ra, m, f, P);
    const b = inheritGenes(rb, m, f2, P);
    for (const id of [
      'intelligence',
      'athleticism',
      'constitution',
      'complexion',
      'hair',
    ] as const) {
      expect(a[id]).toBe(b[id]);
    }
    expect(ra.nextU32()).toBe(rb.nextU32()); // same number of draws consumed
  });
});

describe('multi-generation random mating (shipped data)', () => {
  const sdOf = (xs: readonly number[]): number => {
    const m = mean(xs);
    return Math.sqrt(mean(xs.map((x) => (x - m) * (x - m))));
  };
  // 2000 people x 8 generations x 7 genes is ~0.1 s. Random mating, fixed seed and stream.
  const run = (id: 'intelligence' | 'athleticism') => {
    const rng = stream(77, 't.gene.pop');
    let pop: GeneRow[] = [];
    for (let i = 0; i < 2000; i++) pop.push(drawFounderGenes(rng, P));
    const founderSd = sdOf(pop.map((g) => g[id]));
    const mids: number[] = [];
    const kids: number[] = [];
    for (let gen = 0; gen < 8; gen++) {
      const next: GeneRow[] = [];
      for (let i = 0; i < pop.length; i++) {
        const a = pop[rng.nextInt(pop.length)] as GeneRow;
        const b = pop[rng.nextInt(pop.length)] as GeneRow;
        const c = inheritGenes(rng, a, b, P);
        mids.push((a[id] + b[id]) / 2);
        kids.push(c[id]);
        next.push(c);
      }
      pop = next;
    }
    const mm = mean(mids);
    const mk = mean(kids);
    let cov = 0;
    let vr = 0;
    for (let i = 0; i < mids.length; i++) {
      cov += ((mids[i] ?? 0) - mm) * ((kids[i] ?? 0) - mk);
      vr += ((mids[i] ?? 0) - mm) ** 2;
    }
    return { slope: cov / vr, founderSd, finalSd: sdOf(pop.map((g) => g[id])) };
  };

  for (const id of ['intelligence', 'athleticism'] as const) {
    it(`${id}: realistic heritability and no variance collapse or blow-up`, () => {
      const r = run(id);
      // Realism directive: parent-offspring slope on mid-parent 0.4-0.6 (sampling se ~0.01 at n=16000).
      expect(r.slope).toBeGreaterThanOrEqual(0.4);
      expect(r.slope).toBeLessThanOrEqual(0.6);
      // After 8 generations the spread stays within 60%..130% of the founder spread.
      expect(r.finalSd).toBeGreaterThanOrEqual(r.founderSd * 0.6);
      expect(r.finalSd).toBeLessThanOrEqual(r.founderSd * 1.3);
    });
  }
});

describe('expressed', () => {
  it('never exceeds the stored gene and never goes below 0', () => {
    fc.assert(
      fc.property(fc.integer({ min: 0, max: 255 }), fc.integer({ min: 0, max: 255 }), (g, s) => {
        const e = expressed(g, s);
        expect(e).toBeLessThanOrEqual(g);
        expect(e).toBeGreaterThanOrEqual(0);
        expect(e).toBe(Math.max(0, g - s));
      }),
    );
  });
});
