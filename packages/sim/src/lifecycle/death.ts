import type { EntityId } from '../kernel/entity/entityId';
import { idIndex } from '../kernel/entity/entityId';
import type { EventId } from '../kernel/events/event';
import { ledgerOf, ledgerResource, walletStore } from '../kernel/ledger/ledger';
import type { AccessToken, SystemContext } from '../kernel/pipeline/system';
import { OPINION_SLOTS, OPINION_VAL, OPINION_WHO } from '../mind/schema';
import { planEstate, splitAmong } from './estate';
import { ageYears } from './lineage';
import type { LineageTokens } from './tokens';

/** Everything killPerson touches; callers spread it into their own reads/writes. */
export function DEATH_ACCESS(t: LineageTokens): { reads: AccessToken[]; writes: AccessToken[] } {
  return {
    reads: [],
    // Despawning a person or household removes it from every store it is in, so those are writes too.
    writes: [
      t.person,
      t.residence,
      t.mind,
      t.household,
      t.inventory,
      t.economy,
      t.psyche,
      t.lineage,
      t.vita,
      t.kin,
      t.condition,
      t.house,
      t.lifeTally,
      walletStore,
      ledgerResource,
    ],
  };
}

/** Kin of one person among the living, found in one pass over `vita` (ascending, deterministic). */
interface Kin {
  /** Living children, eldest first (ties: lower lineage id). */
  children: EntityId[];
  parents: EntityId[];
  siblings: EntityId[];
}

function livingKin(ctx: SystemContext, t: LineageTokens, person: EntityId): Kin {
  const vita = ctx.store(t.vita);
  const lin = ctx.store(t.lineage);
  const me = vita.get(person, 'lineage');
  const myMother = lin.get(me as EntityId, 'mother');
  const myFather = lin.get(me as EntityId, 'father');
  // The lineage spec is built dynamically (one column per gene), so its fixed columns need naming here.
  const { mother, father, birthTick } = lin.columns as unknown as Record<
    'mother' | 'father' | 'birthTick',
    Float64Array
  >;
  const kids: { id: EntityId; born: number; lin: number }[] = [];
  const parents: EntityId[] = [];
  const siblings: EntityId[] = [];
  vita.forEach((id, i) => {
    if (id === person) return;
    const l = vita.columns.lineage[i]!;
    const li = idIndex(l);
    const m = mother[li]!;
    const f = father[li]!;
    if (m === me || f === me) kids.push({ id, born: birthTick[li]!, lin: l });
    else if (l === myMother || l === myFather) parents.push(id);
    else if ((myMother !== 0 && m === myMother) || (myFather !== 0 && f === myFather))
      siblings.push(id);
  });
  kids.sort((a, b) => a.born - b.born || a.lin - b.lin);
  return { children: kids.map((k) => k.id), parents, siblings };
}

/**
 * The single way anyone dies (spec 5.4/5.6). Emits `person.died`, closes the lineage record, widows the
 * spouse, grieves the close kin, ends a pregnancy, settles the household if no adult is left, despawns.
 * Money only moves through the ledger; the household is swept before it is despawned.
 */
export function killPerson(
  ctx: SystemContext,
  t: LineageTokens,
  person: EntityId,
  cause: number,
  causes: readonly EventId[],
): EventId {
  const persons = ctx.store(t.person);
  const vita = ctx.store(t.vita);
  const kin = ctx.store(t.kin);
  const lin = ctx.store(t.lineage);
  const tally = ctx.resource(t.lifeTally);
  const linId = vita.get(person, 'lineage') as EntityId;
  const age = ageYears(lin.get(linId, 'birthTick'), ctx.tick);
  const causeId = t.tables.causeIds[cause] ?? 'unknown';

  const died = ctx.emit({
    type: 'person.died',
    actors: [person, linId],
    causes,
    payload: { cause: causeId, age },
    label: `died of ${t.life.mortality.causes[cause]?.label ?? causeId} aged ${age}`,
  });
  lin.set(linId, 'deathTick', ctx.tick);
  lin.set(linId, 'cause', cause + 1);
  tally.set('deaths', tally.get('deaths') + 1);
  const key = `died_${causeId}`;
  tally.set(key, tally.get(key) + 1);

  if (kin.get(person, 'pregnantUntil') > ctx.tick)
    ctx.emit({ type: 'life.birth', actors: [person], causes: [died], payload: { lost: true } });

  const family = livingKin(ctx, t, person);
  // A baby's death ends breastfeeding, so the mother's next birth can come sooner (spec 5.10).
  if (age < 2)
    for (const p of family.parents)
      if (lin.get(vita.get(p, 'lineage') as EntityId, 'sex') === 0)
        vita.set(
          p,
          'lastBirthTick',
          vita.get(p, 'lastBirthTick') - t.life.lifecycle.breastfeedingShortenDays * 24,
        );
  const spouse = kin.get(person, 'spouse') as EntityId;
  const bereaved: EntityId[] = [...family.children, ...family.parents];
  if (spouse !== 0 && kin.has(spouse)) {
    kin.set(spouse, 'spouse', 0);
    tally.set('widowed', tally.get('widowed') + 1);
    bereaved.unshift(spouse);
  }
  for (const b of bereaved) grieve(ctx, t, b, person, died);

  const houses = ctx.store(t.house);
  const house = lin.get(linId, 'house') as EntityId;
  if (house !== 0 && houses.has(house))
    houses.set(house, 'members', Math.max(0, houses.get(house, 'members') - 1));

  const hh = persons.get(person, 'household') as EntityId;
  const households = ctx.store(t.household);
  households.set(hh, 'members', Math.max(0, households.get(hh, 'members') - 1));
  ctx.despawn(person);
  settleIfHeadless(ctx, t, hh, family, spouse, died);
  return died;
}

/** Bereavement (spec 5.6): mood falls with the love held for the dead, social need dips; the slot is freed. */
function grieve(
  ctx: SystemContext,
  t: LineageTokens,
  who: EntityId,
  dead: EntityId,
  died: EventId,
): void {
  const psyche = ctx.store(t.psyche);
  if (!psyche.has(who)) return;
  const b = t.life.lifecycle.bereavement;
  let held = 0;
  for (let k = 0; k < OPINION_SLOTS; k++) {
    const w = OPINION_WHO[k]!;
    if (psyche.get(who, w) !== dead) continue;
    held = Math.max(0, psyche.get(who, OPINION_VAL[k]!));
    psyche.set(who, w, 0);
    psyche.set(who, OPINION_VAL[k]!, 0);
  }
  const hit = Math.floor((held * b.moodHitPerOpinionPermille) / 1000);
  psyche.set(who, 'mood', Math.max(0, psyche.get(who, 'mood') - hit));
  psyche.set(who, 'social', Math.max(0, psyche.get(who, 'social') - b.socialHit));
  ctx.emit({
    type: 'life.bereaved',
    actors: [who, dead],
    causes: [died],
    payload: { moodHit: hit },
  });
}

/** Living members of a household, ascending id, and whether any of them is an adult. */
function membersOf(
  ctx: SystemContext,
  t: LineageTokens,
  hh: EntityId,
): { ids: EntityId[]; adult: boolean } {
  const persons = ctx.store(t.person);
  const vita = ctx.store(t.vita);
  const lin = ctx.store(t.lineage);
  const adultAge = t.life.lifecycle.marriage.minMarryAge;
  const ids: EntityId[] = [];
  let adult = false;
  persons.forEach((id, i) => {
    if (persons.columns.household[i] !== hh) return;
    ids.push(id);
    const born = lin.get(vita.get(id, 'lineage') as EntityId, 'birthTick');
    if (ageYears(born, ctx.tick) >= adultAge) adult = true;
  });
  return { ids, adult };
}

/**
 * If no adult is left: orphans move to the nearest kin household (grandparent, adult sibling, aunt/uncle) or else
 * the smallest household of the town; the estate follows them, else goes to the heirs' households (spouse share
 * first), else to the treasury. The emptied household is swept and despawned.
 */
function settleIfHeadless(
  ctx: SystemContext,
  t: LineageTokens,
  hh: EntityId,
  family: Kin,
  spouse: EntityId,
  died: EventId,
): void {
  const households = ctx.store(t.household);
  if (!households.has(hh)) return;
  const { ids: left, adult } = membersOf(ctx, t, hh);
  if (adult) return;
  const persons = ctx.store(t.person);
  const tally = ctx.resource(t.lifeTally);
  const homeOf = (p: EntityId): EntityId => persons.get(p, 'household') as EntityId;
  const elsewhere = (p: EntityId): boolean => persons.has(p) && homeOf(p) !== hh;

  let heirs: EntityId[];
  let spouseHome: EntityId | 0 = 0;
  if (left.length > 0) {
    const guardian =
      [...family.parents, ...family.children, ...family.siblings].find(elsewhere) ??
      smallestHouseholdInTown(ctx, t, hh);
    // Nobody to take them in (the only household left): the children keep the house and its purse.
    if (guardian === 0) return;
    const to = persons.has(guardian) ? homeOf(guardian) : guardian;
    for (const orphan of left) persons.set(orphan, 'household', to);
    households.set(to, 'members', households.get(to, 'members') + left.length);
    households.set(hh, 'members', 0);
    tally.set('orphaned', tally.get('orphaned') + left.length);
    heirs = [to];
  } else {
    heirs = unique(family.children.filter(elsewhere).map(homeOf));
    if (heirs.length === 0) heirs = unique(family.siblings.filter(elsewhere).map(homeOf));
    if (spouse !== 0 && elsewhere(spouse)) spouseHome = homeOf(spouse);
  }

  const ledger = ledgerOf(ctx, (s) => ctx.emit(s));
  const treasury = ctx.resource(t.economy).get('treasury') as EntityId;
  const rule = t.life.lifecycle.estate;
  const plan = planEstate(
    ledger.balance(hh),
    heirs.length,
    spouseHome !== 0,
    rule.rule,
    rule.spouseSharePermille,
  );
  if (spouseHome !== 0 && plan.spouse > 0) ledger.post(hh, spouseHome, plan.spouse);
  plan.heirs.forEach((amount, k) => {
    if (amount > 0) ledger.post(hh, heirs[k]!, amount);
  });
  ledger.sweep(hh, treasury);

  const inv = ctx.store(t.inventory);
  if (inv.has(hh)) {
    const goodsTo = heirs.length > 0 ? heirs : spouseHome !== 0 ? [spouseHome] : [];
    for (const good of Object.keys(t.inventory.spec)) {
      const units = Math.floor(inv.get(hh, good));
      if (units <= 0) continue;
      splitAmong(units, goodsTo.length, rule.rule).forEach((u, k) => {
        const to = goodsTo[k]!;
        if (u > 0 && inv.has(to)) inv.set(to, good, inv.get(to, good) + u);
      });
    }
  }
  ctx.emit({
    type: 'household.dissolved',
    actors: [hh],
    causes: [died],
    payload: { heirs: heirs.length, orphans: left.length },
  });
  ctx.despawn(hh);
}

const unique = (ids: EntityId[]): EntityId[] => [...new Set(ids)].sort((a, b) => a - b);

/** Fewest members in the same town (ties: lowest id), excluding `hh`; 0 if none. */
function smallestHouseholdInTown(ctx: SystemContext, t: LineageTokens, hh: EntityId): EntityId | 0 {
  const res = ctx.store(t.residence);
  const households = ctx.store(t.household);
  const town = res.get(hh, 'town');
  let best: EntityId | 0 = 0;
  let bestMembers = Infinity;
  households.forEach((id, i) => {
    if (id === hh || !res.has(id) || res.get(id, 'town') !== town) return;
    const m = households.columns.members[i]!;
    if (m < bestMembers) {
      best = id;
      bestMembers = m;
    }
  });
  return best;
}
