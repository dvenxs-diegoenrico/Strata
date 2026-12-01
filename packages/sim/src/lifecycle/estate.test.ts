import fc from 'fast-check';
import { describe, expect, it } from 'vitest';
import { planEstate, splitAmong } from './estate';

const sum = (p: { spouse: number; heirs: readonly number[]; treasury: number }) =>
  p.spouse + p.treasury + p.heirs.reduce((a, b) => a + b, 0);

describe('estate', () => {
  it('splits equally between two heirs with the remainder to the eldest', () => {
    expect(splitAmong(101, 2, 'equalSplit')).toEqual([51, 50]);
  });
  it('primogeniture gives all to the eldest', () => {
    expect(splitAmong(101, 3, 'primogeniture')).toEqual([101, 0, 0]);
  });
  it('spouse keeps a share; no heirs and no spouse sends all to the treasury', () => {
    expect(planEstate(900, 2, true, 'equalSplit', 333)).toEqual({
      spouse: 299,
      heirs: [301, 300],
      treasury: 0,
    });
    expect(planEstate(900, 0, true, 'equalSplit', 333)).toEqual({
      spouse: 900,
      heirs: [],
      treasury: 0,
    });
    expect(planEstate(900, 0, false, 'equalSplit', 333)).toEqual({
      spouse: 0,
      heirs: [],
      treasury: 900,
    });
  });
  it('always conserves the estate (property)', () => {
    fc.assert(
      fc.property(
        fc.integer({ min: 0, max: 2 ** 40 }),
        fc.integer({ min: 0, max: 30 }),
        fc.boolean(),
        fc.constantFrom('equalSplit' as const, 'primogeniture' as const),
        fc.integer({ min: 0, max: 1000 }),
        (amount, n, spouse, rule, share) => {
          const p = planEstate(amount, n, spouse, rule, share);
          expect(sum(p)).toBe(amount);
          for (const v of [p.spouse, p.treasury, ...p.heirs]) expect(v).toBeGreaterThanOrEqual(0);
        },
      ),
    );
  });
});
