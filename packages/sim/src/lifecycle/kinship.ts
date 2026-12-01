import type { EntityId } from '../kernel/entity/entityId';
import type { Accessor } from '../kernel/ledger/ledger';
import type { WorldTokens } from '../world/schema';
import { STAGE_IDS } from './dataSchemas';
import type { LifecycleParams } from './dataSchemas';
import { ageYears, childrenOf } from './lineage';
import type { LifeTokens } from './schema';

/**
 * A read-only view of the living family around one death, built once per `killPerson` call (one pass over
 * `vita`). Lineage ids index the permanent archive; person ids are living entities. The deceased is excluded
 * from the living map from the start, so every query already treats them as dead.
 */
export interface Family {
  /** Living person carrying this lineage record, 0 if dead or unknown. */
  person(lineage: number): EntityId | 0;
  /** Lineage record of a living person, 0 if they have none. */
  lineageOf(person: EntityId): number;
  household(person: EntityId): EntityId;
  /** Stored (epoch-offset) birth tick of a lineage record. */
  birth(lineage: number): number;
  sex(lineage: number): number;
  mother(lineage: number): number;
  father(lineage: number): number;
  /** Lineage ids of all children (ascending), living or dead. */
  childrenOf(lineage: number): number[];
  /** Lineage ids sharing at least one known parent (ascending), excluding the record itself. */
  siblingsOf(lineage: number): number[];
  /** Of age (the `young` stage) or married to a living spouse. */
  isAdult(person: EntityId): boolean;
  /** Persons ordered eldest first (earliest birth), ties by lower person id. */
  eldestFirst(persons: readonly EntityId[]): EntityId[];
}

export type FamilyWorldTokens = Pick<WorldTokens, 'person'>;

export function familyView(
  acc: Accessor,
  t: LifeTokens,
  wt: FamilyWorldTokens,
  p: LifecycleParams,
  tick: number,
  deceased: EntityId,
): Family {
  const persons = acc.store(wt.person);
  const vita = acc.store(t.vita);
  const kin = acc.store(t.kin);
  const lineage = acc.store(t.lineage);
  const adultAge = p.stages[STAGE_IDS.indexOf('young')]?.startAge ?? 18;

  const living = new Map<number, EntityId>();
  vita.forEach((id, i) => {
    if (id !== deceased && persons.has(id)) living.set(vita.columns.lineage[i] ?? 0, id);
  });
  const read = (column: string, l: number): number =>
    l !== 0 && lineage.has(l) ? lineage.get(l as EntityId, column) : 0;
  const lineageOf = (person: EntityId): number =>
    vita.has(person) ? vita.get(person, 'lineage') : 0;
  const birthOfPerson = (person: EntityId): number => read('birthTick', lineageOf(person));

  return {
    person: (l) => living.get(l) ?? 0,
    lineageOf,
    household: (person) => persons.get(person, 'household') as EntityId,
    birth: (l) => read('birthTick', l),
    sex: (l) => read('sex', l),
    mother: (l) => read('mother', l),
    father: (l) => read('father', l),
    childrenOf: (l) => (l === 0 ? [] : childrenOf(lineage, l)),
    siblingsOf(l) {
      const m = read('mother', l);
      const f = read('father', l);
      const out: number[] = [];
      if (m === 0 && f === 0) return out;
      lineage.forEach((id) => {
        if (id === l) return;
        if ((m !== 0 && read('mother', id) === m) || (f !== 0 && read('father', id) === f))
          out.push(id);
      });
      return out;
    },
    isAdult(person) {
      const l = lineageOf(person);
      if (l !== 0 && ageYears(read('birthTick', l), tick) >= adultAge) return true;
      if (!kin.has(person)) return false;
      const spouse = kin.get(person, 'spouse');
      return spouse !== 0 && spouse !== deceased && persons.has(spouse);
    },
    eldestFirst: (list) => [...list].sort((a, b) => birthOfPerson(a) - birthOfPerson(b) || a - b),
  };
}
