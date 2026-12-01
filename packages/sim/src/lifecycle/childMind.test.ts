import { describe, expect, it } from 'vitest';
import { RngStreams } from '../kernel/rng/streams';
import { compileMind } from '../mind/compiled';
import { TRAIT_IDS, VALUE_IDS, parseMindData } from '../mind/dataSchemas';
import { paramsFixture, quirksFixture, verbsFixture } from '../mind/fixtures';
import { drawMind } from '../mind/genesis';
import { drawChildMind } from './childMind';

const c = compileMind(parseMindData(paramsFixture, verbsFixture, quirksFixture));
const corr = (xs: number[], ys: number[]): number => {
  const n = xs.length;
  const mx = xs.reduce((a, b) => a + b, 0) / n;
  const my = ys.reduce((a, b) => a + b, 0) / n;
  let sxy = 0;
  let sxx = 0;
  let syy = 0;
  for (let i = 0; i < n; i++) {
    sxy += (xs[i]! - mx) * (ys[i]! - my);
    sxx += (xs[i]! - mx) ** 2;
    syy += (ys[i]! - my) ** 2;
  }
  return sxy / Math.sqrt(sxx * syy);
};

describe('drawChildMind', () => {
  it('keeps traits in 0..100 and correlates with parents over 2000 children', () => {
    const rng = new RngStreams(7).stream('test.child');
    const mids: number[] = [];
    const kids: number[] = [];
    const vmids: number[] = [];
    const vkids: number[] = [];
    for (let k = 0; k < 2000; k++) {
      const m = drawMind(c, rng).mind;
      const f = drawMind(c, rng).mind;
      const s = drawChildMind(c, rng, m, f, 450);
      for (const id of TRAIT_IDS) {
        expect(s.mind[id]).toBeGreaterThanOrEqual(0);
        expect(s.mind[id]).toBeLessThanOrEqual(100);
        expect(Number.isInteger(s.mind[id])).toBe(true);
      }
      for (const id of VALUE_IDS) {
        expect(s.mind[`v_${id}`]).toBeGreaterThanOrEqual(0);
        expect(s.mind[`v_${id}`]).toBeLessThanOrEqual(100);
      }
      expect(s.mind.dayOffset).toBeGreaterThanOrEqual(0);
      expect(s.mind.dayOffset).toBeLessThanOrEqual(6);
      mids.push((m.openness! + f.openness!) / 2);
      kids.push(s.mind.openness!);
      vmids.push((m.v_wealth! + f.v_wealth!) / 2);
      vkids.push(s.mind.v_wealth!);
    }
    expect(corr(mids, kids)).toBeGreaterThan(0.4);
    expect(corr(mids, kids)).toBeLessThan(0.85);
    expect(corr(vmids, vkids)).toBeGreaterThan(0.4);
  });

  it('zero heritability is a fresh mind; full heritability is the parental mean', () => {
    const rng = new RngStreams(9).stream('test.child');
    const m = drawMind(c, rng).mind;
    const f = drawMind(c, rng).mind;
    const full = drawChildMind(c, rng, m, f, 1000).mind;
    for (const id of TRAIT_IDS) expect(full[id]).toBe(Math.floor((m[id]! + f[id]!) / 2));
    const a = drawChildMind(c, new RngStreams(1).stream('x'), m, f, 0).mind;
    const b = drawMind(c, new RngStreams(1).stream('x')).mind;
    for (const id of TRAIT_IDS) expect(a[id]).toBe(b[id]);
  });

  it('same stream state gives the same child; psyche starts like drawMind', () => {
    const m = drawMind(c, new RngStreams(3).stream('p')).mind;
    const f = drawMind(c, new RngStreams(4).stream('p')).mind;
    const x = drawChildMind(c, new RngStreams(5).stream('k'), m, f, 450);
    const y = drawChildMind(c, new RngStreams(5).stream('k'), m, f, 450);
    expect(x).toEqual(y);
    expect(x.psyche.mood).toBe(200);
  });
});
