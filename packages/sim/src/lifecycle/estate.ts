/**
 * Pure estate arithmetic (spec 5.6). The ledger side (`settleEstate` in death.ts) only executes the plan,
 * so conservation is provable here: every split returns parts that sum exactly to the input.
 */
export type EstateRule = 'equalSplit' | 'primogeniture';

export interface EstatePlan {
  /** Kept by the surviving spouse's household (0 if none). */
  readonly spouse: number;
  /** One amount per heir, in heir order (heirs[0] is the eldest and takes any remainder). */
  readonly heirs: readonly number[];
  /** Left over when there is neither spouse nor heir: goes to the treasury. */
  readonly treasury: number;
}

export function planEstate(
  amount: number,
  heirCount: number,
  hasSpouse: boolean,
  rule: EstateRule,
  spouseSharePermille: number,
): EstatePlan {
  const total = Math.max(0, Math.floor(amount));
  if (heirCount <= 0)
    return hasSpouse
      ? { spouse: total, heirs: [], treasury: 0 }
      : { spouse: 0, heirs: [], treasury: total };
  const spouse = hasSpouse ? Math.floor((total * spouseSharePermille) / 1000) : 0;
  return { spouse, heirs: splitAmong(total - spouse, heirCount, rule), treasury: 0 };
}

/** Split whole units among n heirs: equal shares with the remainder to the eldest, or all to the eldest. */
export function splitAmong(amount: number, n: number, rule: EstateRule): number[] {
  if (n <= 0) return [];
  const out = new Array<number>(n).fill(0);
  if (rule === 'primogeniture') {
    out[0] = amount;
    return out;
  }
  const share = Math.floor(amount / n);
  out.fill(share);
  out[0] = share + (amount - share * n);
  return out;
}
