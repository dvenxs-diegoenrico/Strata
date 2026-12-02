import { describe, expect, it } from 'vitest';
import { STAGE_IDS, parseLifecycleData, stageOf } from './dataSchemas';
import { genesFixture, lifecycleFixture, surnamesFixture } from './fixtures';

const clone = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T;
const files = () => ({
  lifecycle: clone(lifecycleFixture),
  genes: clone(genesFixture),
  surnames: clone(surnamesFixture),
});
const parse = (f: { lifecycle: unknown; genes: unknown; surnames: unknown }) =>
  parseLifecycleData(f.lifecycle, f.genes, f.surnames);

describe('lifecycle data schemas', () => {
  it('loads the shipped data (inline fixtures)', () => {
    const d = parse(files());
    expect(d.lifecycle.stages.map((s) => s.startAge)).toEqual([0, 5, 13, 18, 30, 50, 65]);
    expect(d.lifecycle.gestationDays).toBe(252);
    expect(d.surnames.length).toBeGreaterThanOrEqual(50);
    expect(d.genes.ids).toEqual([
      'intelligence',
      'athleticism',
      'constitution',
      'build',
      'complexion',
      'hair',
      'eyes',
    ]);
    expect(STAGE_IDS).toHaveLength(7);
  });
  it('stage starts are strictly ascending and begin at 0', () => {
    const a = files();
    a.lifecycle.stages[1]!.startAge = 0;
    expect(() => parse(a)).toThrow();
    const b = files();
    b.lifecycle.stages[0]!.startAge = 1;
    expect(() => parse(b)).toThrow();
  });
  it('rejects a fertility curve that is not sorted by age', () => {
    const f = files();
    f.lifecycle.fertility.reverse();
    expect(() => parse(f)).toThrow();
  });
  it('rejects unknown keys (strict)', () => {
    const f = files();
    Object.assign(f.lifecycle, { extra: 1 });
    expect(() => parse(f)).toThrow();
    const g = files();
    Object.assign(g.genes.heredity, { bogus: 1 });
    expect(() => parse(g)).toThrow();
  });
  it('rejects gene values outside 0..255 and permille outside 0..1000', () => {
    const f = files();
    f.genes.founder.mean = 256;
    expect(() => parse(f)).toThrow();
    const g = files();
    g.genes.heredity.regressionPermille = 1001;
    expect(() => parse(g)).toThrow();
    const h = files();
    h.lifecycle.twinsPermille = -1;
    expect(() => parse(h)).toThrow();
    const i = files();
    i.lifecycle.twinsPermille = 1.5;
    expect(() => parse(i)).toThrow();
  });
  it('requires bereavement, breastfeeding and an age mix summing to 1000', () => {
    const f = files();
    Reflect.deleteProperty(f.lifecycle, 'bereavement');
    expect(() => parse(f)).toThrow();
    const g = files();
    g.lifecycle.genesis.ageMix[0] = 131;
    expect(() => parse(g)).toThrow();
    const h = files();
    Reflect.deleteProperty(h.lifecycle, 'breastfeedingShortenDays');
    expect(() => parse(h)).toThrow();
  });
  it('every stage has a workPermille; stages that do not work have 0, working stages more than 0', () => {
    const { lifecycle } = parse(files());
    expect(lifecycle.stages.map((x) => x.workPermille)).toEqual([
      0, 0, 1000, 1000, 1000, 1000, 1000,
    ]);
    const a = files();
    delete (a.lifecycle.stages[2] as { workPermille?: number }).workPermille;
    expect(() => parse(a)).toThrow();
    const b = files();
    b.lifecycle.stages[0]!.workPermille = 100;
    expect(() => parse(b)).toThrow(/workPermille/);
    const c = files();
    c.lifecycle.stages[3]!.workPermille = 0;
    expect(() => parse(c)).toThrow(/workPermille/);
  });
  it('every stage has a rationPermille (adult equivalents, 1..1000): the young and old eat less', () => {
    const { lifecycle } = parse(files());
    expect(lifecycle.stages.map((x) => x.rationPermille)).toEqual([
      300, 600, 900, 1000, 1000, 900, 800,
    ]);
    const a = files();
    delete (a.lifecycle.stages[1] as { rationPermille?: number }).rationPermille;
    expect(() => parse(a)).toThrow();
    const b = files();
    b.lifecycle.stages[0]!.rationPermille = 0;
    expect(() => parse(b)).toThrow();
    const c = files();
    c.lifecycle.stages[4]!.rationPermille = 1001;
    expect(() => parse(c)).toThrow();
  });
  it('requires provision.eaterSharePermille (share of the town payout split by mouths)', () => {
    expect(parse(files()).lifecycle.provision.eaterSharePermille).toBe(600);
    const a = files();
    Reflect.deleteProperty(a.lifecycle, 'provision');
    expect(() => parse(a)).toThrow();
    const b = files();
    b.lifecycle.provision.eaterSharePermille = 1001;
    expect(() => parse(b)).toThrow();
  });
  it('requires sexRatioPermille (boys per 1000 girls at birth) within 800..1300', () => {
    expect(parse(files()).lifecycle.sexRatioPermille).toBe(1050);
    const a = files();
    Reflect.deleteProperty(a.lifecycle, 'sexRatioPermille');
    expect(() => parse(a)).toThrow();
    const b = files();
    b.lifecycle.sexRatioPermille = 1301;
    expect(() => parse(b)).toThrow();
    const c = files();
    c.lifecycle.sexRatioPermille = 799;
    expect(() => parse(c)).toThrow();
  });
  it('requires impairmentYieldPermille in the gene effects', () => {
    expect(parse(files()).genes.effects.impairmentYieldPermille).toBe(500);
    const g = files();
    delete (g.genes.effects as { impairmentYieldPermille?: number }).impairmentYieldPermille;
    expect(() => parse(g)).toThrow();
  });
  it('rejects duplicate surnames', () => {
    const f = files();
    f.surnames.push('Ashby');
    expect(() => parse(f)).toThrow();
  });
  it('stageOf maps 4->infant, 5->child, 17->youth, 64->elder, 65->twilight', () => {
    const { lifecycle } = parse(files());
    const name = (age: number) => STAGE_IDS[stageOf(age, lifecycle)] as string;
    expect(name(0)).toBe('infant');
    expect(name(4)).toBe('infant');
    expect(name(5)).toBe('child');
    expect(name(17)).toBe('youth');
    expect(name(18)).toBe('young');
    expect(name(49)).toBe('prime');
    expect(name(64)).toBe('elder');
    expect(name(65)).toBe('twilight');
    expect(name(110)).toBe('twilight');
  });
});
