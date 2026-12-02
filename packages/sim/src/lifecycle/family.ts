import type { EntityId } from '../kernel/entity/entityId';
import { ledgerOf } from '../kernel/ledger/ledger';
import type { SystemContext } from '../kernel/pipeline/system';
import { ageYears } from './lineage';
import { atAge } from './tables';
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

/**
 * Moves a newly married couple into one home (spec 5.5): the man's household if he lives alone, else the
 * woman's if she does, else a new household in `town`. Each partner brings their own children who are not yet
 * of a working stage, and anyone who would be left behind in a household with no one of a working stage
 * (a foster child of a widow) comes along too, so a remarriage never strands minors without an adult.
 * Returns the home. Needs read access to vita and lineage on top of `moveTo`'s writes.
 */
export function settleCouple(
  ctx: SystemContext,
  t: LineageTokens,
  woman: EntityId,
  man: EntityId,
  town: number,
): EntityId {
  const persons = ctx.store(t.person);
  const households = ctx.store(t.household);
  const hw = persons.get(woman, 'household') as EntityId;
  const hm = persons.get(man, 'household') as EntityId;
  let home: EntityId;
  if (households.get(hm, 'members') === 1) home = hm;
  else if (households.get(hw, 'members') === 1) home = hw;
  else home = newHousehold(ctx, t, town);
  moveWithDependants(ctx, t, woman, home);
  moveWithDependants(ctx, t, man, home);
  return home;
}

function moveWithDependants(
  ctx: SystemContext,
  t: LineageTokens,
  person: EntityId,
  to: EntityId,
): void {
  const persons = ctx.store(t.person);
  const vita = ctx.store(t.vita);
  const lineage = ctx.store(t.lineage);
  const from = persons.get(person, 'household') as EntityId;
  if (from === to) return;
  const works = t.life.lifecycle.stages.map((s) => s.works);
  const own = vita.get(person, 'lineage');
  const stay: { id: EntityId; works: boolean }[] = [];
  const follow: EntityId[] = [];
  persons.forEach((id, i) => {
    if (id === person || persons.columns.household[i] !== from) return;
    const lin = vita.get(id, 'lineage') as EntityId;
    const age = ageYears(lineage.get(lin, 'birthTick'), ctx.tick);
    const working = works[atAge(t.tables.stageOfAge, age)] === true;
    const child = lineage.get(lin, 'mother') === own || lineage.get(lin, 'father') === own;
    if (child && !working) follow.push(id);
    else stay.push({ id, works: working });
  });
  moveTo(ctx, t, person, to);
  for (const id of follow) moveTo(ctx, t, id, to);
  if (stay.length > 0 && !stay.some((s) => s.works)) for (const s of stay) moveTo(ctx, t, s.id, to);
}
