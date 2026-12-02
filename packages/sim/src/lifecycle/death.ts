import type { EntityId } from '../kernel/entity/entityId';
import { idIndex } from '../kernel/entity/entityId';
import type { EventId } from '../kernel/events/event';
import { ledgerOf, ledgerResource, walletStore } from '../kernel/ledger/ledger';
import type { AccessToken, SystemContext } from '../kernel/pipeline/system';
import { opinionOf } from '../mind/opinions';
import type { MindTokens } from '../mind/schema';
import type { LifecycleParams } from './dataSchemas';
import type { Deceased, EstateWorldTokens } from './estate';
import { settleHousehold } from './estate';
import type { Family } from './kinship';
import { familyView } from './kinship';
import type { LifeData } from './lifeData';
import { EPOCH_TICKS, ageYears } from './lineage';
import type { LifeTokens } from './schema';

/** The data `killPerson` reads: cause labels (mortality) and the estate/bereavement/spacing rules (lifecycle). */
export type DeathData = Pick<LifeData, 'lifecycle' | 'mortality'>;
export type DeathWorldTokens = EstateWorldTokens;
export type DeathMindTokens = Pick<MindTokens, 'mind' | 'psyche'>;

const TICKS_PER_DAY = 24;
/** A child younger than this (whole years) is still breastfed: their death ends the mother's amenorrhoea. */
const NURSING_YEARS = 2;

/**
 * Store and resource access a system needs to call `killPerson`; spread into its declaration and set
 * `mayChangeEntities: true`. Writes include every store a person or household may sit in (despawn clears them).
 */
export function DEATH_ACCESS(
  t: LifeTokens,
  wt: DeathWorldTokens,
  mt: DeathMindTokens,
): { reads: AccessToken[]; writes: AccessToken[] } {
  return {
    reads: [wt.economy],
    writes: [
      wt.person,
      wt.household,
      wt.inventory,
      wt.residence,
      walletStore,
      ledgerResource,
      t.lineage,
      t.vita,
      t.kin,
      t.condition,
      t.house,
      t.lifeTally,
      mt.mind,
      mt.psyche,
    ],
  };
}

type Relation = 'spouse' | 'child' | 'parent';

/**
 * Grief (spec 5.10, ruling: inline, no separate system): each living spouse, child and parent loses mood in
 * proportion to the (positive) opinion they held of the dead and a flat slice of the social need, and gets a
 * `life.bereaved` event caused by the death. Survivors are processed in ascending id order.
 */
function grieve(
  ctx: SystemContext,
  mt: DeathMindTokens,
  p: LifecycleParams,
  fam: Family,
  dead: EntityId,
  lineage: number,
  spouse: EntityId | 0,
  died: EventId,
): void {
  const relation = new Map<EntityId, Relation>();
  if (spouse !== 0) relation.set(spouse, 'spouse');
  for (const c of fam.childrenOf(lineage)) {
    const person = fam.person(c);
    if (person !== 0 && !relation.has(person)) relation.set(person, 'child');
  }
  for (const parent of [fam.mother(lineage), fam.father(lineage)]) {
    const person = parent === 0 ? 0 : fam.person(parent);
    if (person !== 0 && !relation.has(person)) relation.set(person, 'parent');
  }
  const psyche = ctx.store(mt.psyche);
  const b = p.bereavement;
  for (const who of [...relation.keys()].sort((x, y) => x - y)) {
    let opinion = 0;
    let moodHit = 0;
    if (psyche.has(who)) {
      opinion = opinionOf(psyche.columns, idIndex(who), dead);
      moodHit = Math.floor((Math.max(0, opinion) * b.moodHitPerOpinionPermille) / 1000);
      psyche.set(who, 'mood', Math.max(0, psyche.get(who, 'mood') - moodHit));
      psyche.set(who, 'social', Math.max(0, psyche.get(who, 'social') - b.socialHit));
    }
    ctx.emit({
      type: 'life.bereaved',
      actors: [who, dead],
      causes: [died],
      payload: { relation: relation.get(who) ?? 'kin', opinion, moodHit },
    });
  }
}

/**
 * The one death pipeline (spec 5.4): every cause of death calls this. `cause` indexes `d.mortality.causes`;
 * `causes` are the events that led to the death. In order: emits `person.died` (payload: cause label and id,
 * age, household, lineage); writes lineage `deathTick` (real tick + EPOCH_TICKS) and `cause` (index + 1);
 * counts the death; a pregnancy dies with the mother (`life.pregnancyLost`, also caused by the conception);
 * a nursing infant's death pulls the mother's `lastBirthTick` earlier by `breastfeedingShortenDays`
 * (spec 5.10); the spouse is widowed; spouse, children and parents grieve; household and house lose a member
 * (the house records this death as its latest, the cause of its extinction); when no adult remains the
 * household dissolves through the estate rules (estate.ts); finally the person entity is despawned.
 * Returns the `person.died` event id. Collect-then-act: never call inside a store iteration.
 */
export function killPerson(
  ctx: SystemContext,
  t: LifeTokens,
  wt: DeathWorldTokens,
  mt: DeathMindTokens,
  d: DeathData,
  person: EntityId,
  cause: number,
  causes: readonly EventId[],
): EventId {
  const persons = ctx.store(wt.person);
  if (!persons.has(person)) throw new RangeError(`killPerson: ${person} is not a living person`);
  const def = d.mortality.causes[cause];
  if (def === undefined) throw new RangeError(`killPerson: unknown cause index ${cause}`);
  const tick = ctx.tick;
  const vita = ctx.store(t.vita);
  const lineage = ctx.store(t.lineage);
  const kin = ctx.store(t.kin);
  const households = ctx.store(wt.household);
  const houses = ctx.store(t.house);
  const tally = ctx.resource(t.lifeTally);
  const hh = persons.get(person, 'household') as EntityId;
  const lid = vita.has(person) ? vita.get(person, 'lineage') : 0;
  const rec = lid as EntityId;
  const known = lid !== 0 && lineage.has(lid);
  const storedBirth = known ? lineage.get(rec, 'birthTick') : 0;
  const age = known ? ageYears(storedBirth, tick) : 0;

  const died = ctx.emit({
    type: 'person.died',
    actors: [person],
    causes,
    payload: { cause: def.label, causeId: def.id, age, household: hh, lineage: lid },
    label: def.label,
  });
  if (known) {
    lineage.set(rec, 'deathTick', tick + EPOCH_TICKS);
    lineage.set(rec, 'cause', cause + 1);
  }
  tally.set('deaths', tally.get('deaths') + 1);
  tally.set(`died_${def.id}`, tally.get(`died_${def.id}`) + 1);

  const fam = familyView(ctx, t, wt, d.lifecycle, tick, person);

  const due = kin.has(person) ? kin.get(person, 'pregnantUntil') : 0;
  if (due > 0) {
    const conceived = kin.get(person, 'conceived') as EventId;
    ctx.emit({
      type: 'life.pregnancyLost',
      actors: [person],
      causes: conceived > 0 ? [died, conceived] : [died],
      payload: { dueTick: due, fatherLineage: kin.get(person, 'unbornFather') },
    });
  }

  if (known && age < NURSING_YEARS) {
    const mother = fam.person(fam.mother(lid));
    // Only the youngest child's death ends breastfeeding (twins: the second death finds the tick already moved).
    if (mother !== 0 && vita.has(mother)) {
      const last = vita.get(mother, 'lastBirthTick');
      if (last === storedBirth - EPOCH_TICKS)
        vita.set(
          mother,
          'lastBirthTick',
          last - d.lifecycle.breastfeedingShortenDays * TICKS_PER_DAY,
        );
    }
  }

  const tied = kin.has(person) ? (kin.get(person, 'spouse') as EntityId) : 0;
  const spouse = tied !== 0 && persons.has(tied) && kin.has(tied) ? tied : 0;
  if (spouse !== 0) {
    kin.set(spouse, 'spouse', 0);
    tally.set('widowed', tally.get('widowed') + 1);
  }
  if (known) grieve(ctx, mt, d.lifecycle, fam, person, lid, spouse, died);

  if (households.has(hh))
    households.set(hh, 'members', Math.max(0, households.get(hh, 'members') - 1));
  const house = known ? (lineage.get(rec, 'house') as EntityId) : 0;
  if (house !== 0 && houses.has(house)) {
    houses.set(house, 'members', Math.max(0, houses.get(house, 'members') - 1));
    // the latest member death: the yearly houses system cites it when the house ends
    houses.set(house, 'lastDeath', died);
    houses.set(house, 'lastMember', lid);
  }

  // Never despawn a funded account: a personal wallet (none today) goes to the household or the treasury.
  const ledger = ledgerOf(ctx, (s) => ctx.emit(s));
  if (ledger.has(person) && ledger.balance(person) > 0) {
    const to =
      households.has(hh) && ledger.has(hh)
        ? hh
        : (ctx.resource(wt.economy).get('treasury') as EntityId);
    ledger.sweep(person, to);
  }
  if (households.has(hh)) {
    const dec: Deceased = { person, lineage: lid, household: hh, spouse, died };
    settleHousehold(ctx, t, wt, d.lifecycle, fam, dec);
  }
  ctx.despawn(person);
  return died;
}
