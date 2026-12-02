import { describe, expect, it } from 'vitest';
import { compileMind } from './compiled';
import { parseMindData } from './dataSchemas';

/** Loosely typed view of the verb fixture so tests can break it on purpose. */
type Verb = {
  utility: { values: Record<string, number>; traits: Record<string, number> };
  keys: string[];
  effects: { coinsPercent?: number };
};
import { paramsFixture, quirksFixture, verbsFixture } from './fixtures';

const clone = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T;
const parse = (o: { params?: unknown; verbs?: unknown; quirks?: unknown } = {}) =>
  parseMindData(o.params ?? paramsFixture, o.verbs ?? verbsFixture, o.quirks ?? quirksFixture);

describe('mind data schemas', () => {
  it('accepts valid data and compiles dense arrays and an index', () => {
    const c = compileMind(parse());
    expect(c.verbCount).toBe(4);
    expect([...(c.index.get('role:villager') ?? [])]).toEqual([0]);
    expect([...(c.index.get('need:energy') ?? [])]).toEqual([1]);
    expect(c.base[0]).toBe(45);
    expect(c.blindSpot[1]).toBe(1);
    expect(c.quirkBias[0 * 4 + 3]).toBe(22);
  });
  it('rejects unknown axes, bad keys, and out-of-range weights', () => {
    const v = clone(verbsFixture) as unknown as Verb[];
    v[0]!.utility.values.charisma = 3;
    expect(() => parse({ verbs: v })).toThrow();
    const k = clone(verbsFixture) as unknown as Verb[];
    k[0]!.keys = ['place:moon'];
    expect(() => parse({ verbs: k })).toThrow();
    const w = clone(verbsFixture) as unknown as Verb[];
    w[0]!.utility.traits.openness = 99;
    expect(() => parse({ verbs: w })).toThrow();
  });
  it('enforces kind rules and cross references', () => {
    const noCoins = clone(verbsFixture) as unknown as Verb[];
    delete noCoins[3]!.effects.coinsPercent;
    expect(() => parse({ verbs: noCoins })).toThrow(/coinsPercent/);
    const stray = clone(verbsFixture) as unknown as Verb[];
    stray[0]!.effects.coinsPercent = 5;
    expect(() => parse({ verbs: stray })).toThrow(/gift\/purchase/);
    const dup = clone(verbsFixture);
    dup[1]!.id = 'work';
    expect(() => parse({ verbs: dup })).toThrow(/duplicate/);
    expect(() => parse({ quirks: [{ id: 'x', name: 'X', bias: { nope: 1 } }] })).toThrow(
      /unknown verb/,
    );
    const p = clone(paramsFixture);
    p.genesis.quirkCountCumulativePermille = [900, 600, 980];
    expect(() => parse({ params: p })).toThrow(/non-decreasing/);
    const cap = clone(paramsFixture);
    cap.scoring.maxCandidates = 21;
    expect(() => parse({ params: cap })).toThrow();
  });
});
