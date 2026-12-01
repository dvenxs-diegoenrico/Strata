import fc from 'fast-check';
import { describe, expect, it } from 'vitest';
import { compileMind } from './compiled';
import { parseMindData } from './dataSchemas';
import { paramsFixture, quirksFixture, verbsFixture } from './fixtures';
import { NEED_KEYS, gatherCandidates } from './verbIndex';

/** A catalog far larger than any agent should scan: 120 verbs spread over every key. */
function bigCatalog(n: number) {
  const keys = [...NEED_KEYS, 'place:town', 'role:villager'];
  return Array.from({ length: n }, (_, i) => ({
    ...verbsFixture[0]!,
    id: `verb_${i}`,
    kind: 'plain',
    effects: { needs: {} },
    keys: [keys[i % keys.length]!, keys[(i * 3 + 1) % keys.length]!],
  }));
}

describe('verb index (DESIGN §15.9)', () => {
  const big = compileMind(
    parseMindData(
      paramsFixture,
      bigCatalog(120),
      quirksFixture.slice(0, 1).map((q) => ({ ...q, bias: {} })),
    ),
  );
  const small = compileMind(parseMindData(paramsFixture, verbsFixture, quirksFixture));

  it('never returns more than the cap, whatever the agent state (property)', () => {
    fc.assert(
      fc.property(
        fc.array(fc.integer({ min: 0, max: 255 }), { minLength: 5, maxLength: 5 }),
        fc.integer({ min: 1, max: 20 }),
        (urgency, cap) => {
          const out = new Uint16Array(20);
          const n = gatherCandidates(big, urgency, cap, out, new Uint8Array(big.verbCount));
          expect(n).toBeLessThanOrEqual(cap);
          expect(n).toBeGreaterThan(0);
          expect(new Set(out.slice(0, n)).size).toBe(n);
        },
      ),
      { numRuns: 300 },
    );
  });
  it('returns only verbs indexed under the agent’s active keys, most urgent need first', () => {
    const out = new Uint16Array(20);
    // energy (index 1) most urgent, social (2) mildly
    const n = gatherCandidates(small, [0, 200, 40, 0, 0], 20, out, new Uint8Array(4));
    expect([...out.slice(0, n)]).toEqual([1, 2, 0]); // rest, socialize (need:social + place:town), work
    const calm = gatherCandidates(small, [0, 0, 0, 0, 0], 20, out, new Uint8Array(4));
    expect([...out.slice(0, calm)]).toEqual([2, 0]); // only the standing keys: socialize (place:town), work
  });
  it('leaves the scratch buffer clean so calls are independent', () => {
    const seen = new Uint8Array(small.verbCount);
    const out = new Uint16Array(20);
    gatherCandidates(small, [0, 200, 0, 0, 0], 20, out, seen);
    expect([...seen].every((x) => x === 0)).toBe(true);
  });
});
