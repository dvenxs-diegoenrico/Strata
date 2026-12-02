import type { EntityId } from '../kernel/entity/entityId';
import type { Accessor } from '../kernel/ledger/ledger';
import type { WorldTokens } from '../world/schema';
import type { Family } from './kinship';

export type GuardianWorldTokens = Pick<WorldTokens, 'household' | 'residence'>;

/**
 * Nearest kin household for an orphan (pre-industrial practice: kin took orphans in first): a living parent
 * elsewhere, then a grandparent, then an adult sibling, then an aunt or uncle (parents' siblings). Within a tier
 * the eldest living adult wins. Households equal to `from` (the one being dissolved) never count. 0 = no kin.
 */
export function kinGuardian(
  acc: Accessor,
  wt: GuardianWorldTokens,
  fam: Family,
  orphan: EntityId,
  from: EntityId,
): EntityId | 0 {
  const households = acc.store(wt.household);
  const lid = fam.lineageOf(orphan);
  if (lid === 0) return 0;
  const homeOf = (l: number): EntityId | 0 => {
    const p = fam.person(l);
    if (p === 0 || !fam.isAdult(p)) return 0;
    const h = fam.household(p);
    return h !== from && households.has(h) ? h : 0;
  };
  const firstHome = (lids: readonly number[]): EntityId | 0 => {
    const byPerson = new Map<EntityId, EntityId>();
    for (const l of lids) {
      const h = homeOf(l);
      const p = fam.person(l);
      if (h !== 0 && p !== 0) byPerson.set(p, h);
    }
    const eldest = fam.eldestFirst([...byPerson.keys()])[0];
    return eldest === undefined ? 0 : (byPerson.get(eldest) ?? 0);
  };
  const parents = [fam.mother(lid), fam.father(lid)].filter((x) => x !== 0);
  const grandparents = parents
    .flatMap((x) => [fam.mother(x), fam.father(x)])
    .filter((x) => x !== 0);
  const parentSet = new Set(parents);
  const auntsUncles = parents.flatMap((x) => fam.siblingsOf(x)).filter((x) => !parentSet.has(x));
  return (
    firstHome(parents) ||
    firstHome(grandparents) ||
    firstHome(fam.siblingsOf(lid)) ||
    firstHome(auntsUncles)
  );
}

/**
 * Fallback guardian when no kin can take a child in: the household of the same town with the fewest members
 * (ties: lower id), else the smallest household anywhere. Computed once per death so siblings stay together.
 */
export function fallbackGuardian(
  acc: Accessor,
  wt: GuardianWorldTokens,
  from: EntityId,
): EntityId | 0 {
  const households = acc.store(wt.household);
  const residence = acc.store(wt.residence);
  const town = residence.has(from) ? residence.get(from, 'town') : -1;
  const best = { local: 0, localN: Number.MAX_SAFE_INTEGER, any: 0, anyN: Number.MAX_SAFE_INTEGER };
  households.forEach((id) => {
    if (id === from) return;
    const n = households.get(id, 'members');
    if (n < best.anyN) {
      best.any = id;
      best.anyN = n;
    }
    if (town >= 0 && residence.has(id) && residence.get(id, 'town') === town && n < best.localN) {
      best.local = id;
      best.localN = n;
    }
  });
  return (best.local || best.any) as EntityId | 0;
}

/**
 * Guardian household for every orphan (ascending ids). Returns null when some child cannot be placed at all
 * (no other household exists): the household then survives with its children.
 */
export function placeOrphans(
  acc: Accessor,
  wt: GuardianWorldTokens,
  fam: Family,
  from: EntityId,
  orphans: readonly EntityId[],
): Map<EntityId, EntityId> | null {
  const out = new Map<EntityId, EntityId>();
  if (orphans.length === 0) return out;
  const fallback = fallbackGuardian(acc, wt, from);
  for (const o of orphans) {
    const g = kinGuardian(acc, wt, fam, o, from) || fallback;
    if (g === 0) return null;
    out.set(o, g);
  }
  return out;
}
