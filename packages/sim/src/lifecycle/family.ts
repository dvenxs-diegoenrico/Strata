import type { EntityId } from '../kernel/entity/entityId';
import { ledgerOf } from '../kernel/ledger/ledger';
import type { SystemContext } from '../kernel/pipeline/system';
import type { LineageTokens } from './tokens';

/**
 * Household moves for marriage (spec 5.5). Money only moves through the ledger; an emptied household is swept
 * into the destination and despawned. A person takes a per-capita share of the purse and staple goods they leave.
 */
export function moveTo(ctx: SystemContext, t: LineageTokens, person: EntityId, to: EntityId): void {
  const persons = ctx.store(t.person);
  const households = ctx.store(t.household);
  const from = persons.get(person, 'household') as EntityId;
  if (from === to) return;
  const members = households.get(from, 'members');
  const ledger = ledgerOf(ctx, (s) => ctx.emit(s));
  const inv = ctx.store(t.inventory);
  persons.set(person, 'household', to);
  households.set(to, 'members', households.get(to, 'members') + 1);
  households.set(from, 'members', Math.max(0, members - 1));
  if (members <= 1) {
    ledger.sweep(from, to);
    if (inv.has(from) && inv.has(to))
      for (const g of Object.keys(t.inventory.spec)) {
        inv.set(to, g, inv.get(to, g) + inv.get(from, g));
        inv.set(from, g, 0);
      }
    ctx.despawn(from);
    return;
  }
  const share = Math.floor(ledger.balance(from) / members);
  if (share > 0) ledger.post(from, to, share);
  if (inv.has(from) && inv.has(to))
    for (const g of Object.keys(t.inventory.spec)) {
      const units = Math.floor(inv.get(from, g) / members);
      if (units <= 0) continue;
      inv.set(from, g, inv.get(from, g) - units);
      inv.set(to, g, inv.get(to, g) + units);
    }
}

/** A new, empty household in `town` (wallet opened, no money yet). */
export function newHousehold(ctx: SystemContext, t: LineageTokens, town: number): EntityId {
  const hh = ctx.spawn();
  ledgerOf(ctx).open(hh);
  ctx.store(t.household).add(hh, { members: 0 });
  ctx.store(t.residence).add(hh, { town });
  ctx.store(t.inventory).add(hh);
  return hh;
}
