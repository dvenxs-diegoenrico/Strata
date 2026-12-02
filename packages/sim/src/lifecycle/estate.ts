import type { EntityId } from '../kernel/entity/entityId';
import type { EventId } from '../kernel/events/event';
import { ledgerOf } from '../kernel/ledger/ledger';
import type { SystemContext } from '../kernel/pipeline/system';
import type { WorldTokens } from '../world/schema';
import type { LifecycleParams } from './dataSchemas';
import { placeOrphans } from './guardians';
import type { Family } from './kinship';
import type { LifeTokens } from './schema';

export type EstateWorldTokens = Pick<
  WorldTokens,
  'person' | 'household' | 'inventory' | 'residence' | 'economy'
>;

/** Who died, from which household, and the `person.died` event every estate step cites as its cause. */
export interface Deceased {
  readonly person: EntityId;
  readonly lineage: number;
  readonly household: EntityId;
  /** The spouse alive at the moment of death, 0 = none. */
  readonly spouse: EntityId | 0;
  readonly died: EventId;
}

export type HeirClass = 'children' | 'spouse' | 'parents' | 'siblings' | 'treasury';

export interface EstateSettlement {
  /** Coin in the household wallet when the estate was opened (minor units). */
  readonly coins: number;
  readonly heirs: number;
  readonly heirClass: HeirClass;
}

interface Heir {
  readonly person: EntityId;
  /** The household that receives the share (a minor's guardian household). */
  readonly household: EntityId;
}

/** floor(amount * permille / 1000) for any safe integer amount, without an intermediate above 2^53. */
export function permilleOf(amount: number, permille: number): number {
  return Math.floor(amount / 1000) * permille + Math.floor(((amount % 1000) * permille) / 1000);
}

/** Equal whole shares of `amount` for `n` heirs; the remainder goes to index `eldest`. */
export function splitShares(amount: number, n: number, eldest: number): number[] {
  const base = Math.floor(amount / n);
  const out = new Array<number>(n).fill(base);
  out[eldest] = base + (amount - base * n);
  return out;
}

/** Primogeniture heir: the eldest of the preferred sex (sons under a patrilineal house line), else the eldest. */
function firstBorn(fam: Family, heirs: readonly Heir[], line: LifecycleParams['houseLine']): Heir {
  const preferred = line === 'patrilineal' ? 1 : 0;
  const pool = heirs.filter((h) => fam.sex(fam.lineageOf(h.person)) === preferred);
  const ids = fam.eldestFirst((pool.length > 0 ? pool : heirs).map((h) => h.person));
  const chosen = heirs.find((h) => h.person === ids[0]);
  if (chosen === undefined) throw new RangeError('estate: no heir to choose from');
  return chosen;
}

/**
 * Passes a dissolving household's wallet and goods to the heirs (spec 5.6, intestate order as in real customs):
 * the deceased's living children, else the living spouse, else the living parents, else living siblings; with
 * children, a living spouse first keeps `estate.spouseSharePermille`. `equalSplit` divides whole units with the
 * remainder to the eldest heir; `primogeniture` gives everything to one heir, chosen the same way in every class
 * (eldest of the house line's sex, so the father before the mother under a patrilineal line). A minor's share
 * goes to their guardian household (`guardians`). No heir: coin is swept to the treasury, goods go to the
 * household's town (escheat); if there is no town inventory to receive them this throws (goods never vanish).
 * Coin moves only through the ledger, so the conservation invariant holds.
 */
export function settleEstate(
  ctx: SystemContext,
  wt: EstateWorldTokens,
  p: LifecycleParams,
  fam: Family,
  dec: Deceased,
  guardians: ReadonlyMap<EntityId, EntityId>,
): EstateSettlement {
  const households = ctx.store(wt.household);
  const hh = dec.household;
  const receiver = (person: EntityId): EntityId | 0 => {
    const h = fam.household(person);
    if (h === hh) return guardians.get(person) ?? 0;
    return households.has(h) ? h : 0;
  };
  const heirsOf = (lids: readonly number[]): Heir[] => {
    const out: Heir[] = [];
    for (const l of lids) {
      const person = fam.person(l);
      const h = person === 0 ? 0 : receiver(person);
      if (person !== 0 && h !== 0) out.push({ person, household: h });
    }
    return out.sort((a, b) => a.person - b.person);
  };

  let heirs = heirsOf(fam.childrenOf(dec.lineage));
  let heirClass: HeirClass = 'children';
  const spouseHome = dec.spouse === 0 ? 0 : receiver(dec.spouse);
  let spouseCutTo: EntityId | 0 = 0;
  if (heirs.length > 0) spouseCutTo = spouseHome;
  else if (dec.spouse !== 0 && spouseHome !== 0) {
    heirs = [{ person: dec.spouse, household: spouseHome }];
    heirClass = 'spouse';
  } else {
    heirs = heirsOf([fam.mother(dec.lineage), fam.father(dec.lineage)].filter((l) => l !== 0));
    heirClass = 'parents';
    if (heirs.length === 0) {
      heirs = heirsOf(fam.siblingsOf(dec.lineage));
      heirClass = heirs.length > 0 ? 'siblings' : 'treasury';
    }
  }
  if (p.estate.rule === 'primogeniture' && heirs.length > 1)
    heirs = [firstBorn(fam, heirs, p.houseLine)];
  const eldestId = fam.eldestFirst(heirs.map((h) => h.person))[0];
  const eldest = Math.max(
    0,
    heirs.findIndex((h) => h.person === eldestId),
  );
  const pm = p.estate.spouseSharePermille;

  // Escheat target for goods, checked before anything moves so a failure leaves the estate untouched.
  const inv = ctx.store(wt.inventory);
  const residence = ctx.store(wt.residence);
  const town = residence.has(hh) ? (residence.get(hh, 'town') as EntityId) : 0;
  if (heirs.length === 0 && inv.has(hh) && (town === 0 || !inv.has(town))) {
    for (const good of Object.keys(inv.spec))
      if (inv.get(hh, good) > 0)
        throw new RangeError(
          `estate: household ${hh} holds ${good} but has no heir and no town inventory to escheat to`,
        );
  }

  // Coin.
  const ledger = ledgerOf(ctx, (s) => ctx.emit(s));
  const treasury = ctx.resource(wt.economy).get('treasury') as EntityId;
  const coins = ledger.has(hh) ? ledger.balance(hh) : 0;
  if (heirs.length === 0) {
    if (coins > 0) ledger.sweep(hh, treasury);
  } else if (coins > 0) {
    const byHousehold = new Map<EntityId, number>();
    const add = (h: EntityId | 0, a: number): void => {
      if (h !== 0 && a > 0) byHousehold.set(h, (byHousehold.get(h) ?? 0) + a);
    };
    const cut = spouseCutTo === 0 ? 0 : permilleOf(coins, pm);
    add(spouseCutTo, cut);
    splitShares(coins - cut, heirs.length, eldest).forEach((a, i) => {
      add(heirs[i]?.household ?? 0, a);
    });
    for (const h of [...byHousehold.keys()].sort((a, b) => a - b)) {
      if (!ledger.has(h)) ledger.open(h);
      ledger.post(hh, h, byHousehold.get(h) ?? 0);
    }
  }

  // Goods: whole units split like coin; the fraction of a unit rides with the eldest heir's remainder.
  if (inv.has(hh)) {
    const give = (h: EntityId | 0, good: string, amount: number): void => {
      if (h === 0 || amount <= 0) return;
      if (!inv.has(h)) inv.add(h);
      inv.set(h, good, inv.get(h, good) + amount);
    };
    for (const good of Object.keys(inv.spec)) {
      const stock = inv.get(hh, good);
      if (stock <= 0) continue;
      inv.set(hh, good, 0);
      if (heirs.length === 0) {
        give(town, good, stock);
        continue;
      }
      const whole = Math.floor(stock);
      const cut = spouseCutTo === 0 ? 0 : permilleOf(whole, pm);
      give(spouseCutTo, good, cut);
      const shares = splitShares(whole - cut, heirs.length, eldest);
      shares[eldest] = (shares[eldest] ?? 0) + (stock - whole);
      shares.forEach((a, i) => {
        give(heirs[i]?.household ?? 0, good, a);
      });
    }
  }
  return { coins, heirs: heirs.length, heirClass };
}

/**
 * Called by `killPerson` after the dead person left their household's count. When nobody of age (or married)
 * remains, the household dissolves: the minors are placed with guardians, the estate is settled, the wallet
 * is swept (it is already empty unless there were no heirs) and the household entity is despawned.
 * Returns whether the household dissolved. Collect-then-act: never call inside a store iteration.
 */
export function settleHousehold(
  ctx: SystemContext,
  t: LifeTokens,
  wt: EstateWorldTokens,
  p: LifecycleParams,
  fam: Family,
  dec: Deceased,
): boolean {
  const persons = ctx.store(wt.person);
  const households = ctx.store(wt.household);
  const hh = dec.household;
  const remaining: EntityId[] = [];
  persons.forEach((id, i) => {
    if (id !== dec.person && persons.columns.household[i] === hh) remaining.push(id);
  });
  if (remaining.some((x) => fam.isAdult(x))) return false;
  const guardians = placeOrphans(ctx, wt, fam, hh, remaining);
  if (guardians === null) return false;

  const estate = settleEstate(ctx, wt, p, fam, dec, guardians);
  const tally = ctx.resource(t.lifeTally);
  for (const o of remaining) {
    const g = guardians.get(o);
    if (g === undefined) throw new RangeError('estate: orphan without a guardian');
    persons.set(o, 'household', g);
    households.set(hh, 'members', Math.max(0, households.get(hh, 'members') - 1));
    households.set(g, 'members', households.get(g, 'members') + 1);
    ctx.emit({
      type: 'life.fostered',
      actors: [o, g],
      causes: [dec.died],
      payload: { from: hh, guardian: g },
    });
    tally.set('orphaned', tally.get('orphaned') + 1);
  }

  const ledger = ledgerOf(ctx, (s) => ctx.emit(s));
  const treasury = ctx.resource(wt.economy).get('treasury') as EntityId;
  if (ledger.has(hh)) ledger.sweep(hh, treasury);
  ctx.emit({
    type: 'household.dissolved',
    actors: [hh],
    causes: [dec.died],
    payload: {
      estate: estate.coins,
      heirs: estate.heirs,
      heirClass: estate.heirClass,
      rule: p.estate.rule,
    },
  });
  ctx.despawn(hh);
  return true;
}
