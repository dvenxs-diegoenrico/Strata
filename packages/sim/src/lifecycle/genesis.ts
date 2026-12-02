import type { EntityId } from '../kernel/entity/entityId';
import { idIndex } from '../kernel/entity/entityId';
import type { Rng } from '../kernel/rng/rng';
import type { World } from '../kernel/world/world';
import type { WorldTokens } from '../world/schema';
import type { LifecycleData } from './dataSchemas';
import { stageOf } from './dataSchemas';
import { drawFounderGenes, inheritGenes } from './genes';
import type { GeneRow } from './genes';
import { addHouse } from './houses';
import { EPOCH_TICKS, YEAR_TICKS, addLineage } from './lineage';
import type { LifeTokens } from './schema';

export const LIFE_GENESIS_STREAM = 'life.genesis';

/** Years above the last stage's start age that founders of that stage may be (65..79 for twilight). */
const LAST_STAGE_SPAN = 14;
/** The couple are 20..40 (woman); the husband is her age plus the data marriage gap, give or take. */
const WIFE_MIN = 20;
const WIFE_MAX = 40;
const GAP_JITTER = 2;
/** Founders without any birth carry a last-birth tick this far in the past (real ticks, may be negative). */
export const NO_BIRTH_TICK = -EPOCH_TICKS;

/** Defined-value accessor (indexed reads are `T | undefined` under strict indexing); a miss is a bug. */
function must<T>(v: T | undefined): T {
  if (v === undefined) throw new RangeError('genesis: internal invariant broken (missing value)');
  return v;
}

interface Plan {
  readonly person: EntityId;
  readonly sex: number;
  readonly age: number;
  readonly child: boolean;
}

/** Age in whole years for a member beyond the couple: stage by `genesis.ageMix`, uniform inside the stage. */
function drawMemberAge(rng: Rng, d: LifecycleData, childCap: number): number {
  const mix = d.lifecycle.genesis.ageMix;
  const stages = d.lifecycle.stages;
  const roll = rng.nextInt(1000);
  let acc = 0;
  let s = mix.length - 1;
  for (let i = 0; i < mix.length; i++) {
    acc += mix[i] ?? 0;
    if (roll < acc) {
      s = i;
      break;
    }
  }
  const lo = stages[s]?.startAge ?? 0;
  const next = stages[s + 1]?.startAge;
  const hi = next === undefined ? lo + LAST_STAGE_SPAN : next - 1;
  const age = rng.nextRange(lo, hi);
  const adultAt = d.lifecycle.stages[3]?.startAge ?? 18;
  // A child must be young enough to be the couple's: redraw uniformly under the cap when the stage is too old.
  return age < adultAt && age > childCap ? rng.nextRange(0, Math.max(0, childCap)) : age;
}

/** Real founding age pyramid for one household: a couple first, then children and elders from the age mix. */
function planHousehold(rng: Rng, d: LifecycleData, members: readonly EntityId[]): Plan[] {
  if (members.length === 1) {
    return [
      { person: must(members[0]), sex: rng.nextInt(2), age: rng.nextRange(20, 60), child: false },
    ];
  }
  const m = d.lifecycle.marriage;
  const gap = Math.max(0, m.meanFirstMarriageMen - m.meanFirstMarriageWomen);
  const firstIsWoman = rng.nextInt(2) === 0;
  const wifeAge = rng.nextRange(WIFE_MIN, WIFE_MAX);
  const husbandAge = Math.max(WIFE_MIN, wifeAge + rng.nextRange(-GAP_JITTER, 2 * gap + GAP_JITTER));
  const plans: Plan[] = [
    {
      person: must(members[0]),
      sex: firstIsWoman ? 0 : 1,
      age: firstIsWoman ? wifeAge : husbandAge,
      child: false,
    },
    {
      person: must(members[1]),
      sex: firstIsWoman ? 1 : 0,
      age: firstIsWoman ? husbandAge : wifeAge,
      child: false,
    },
  ];
  const cap = Math.min(wifeAge, husbandAge) - m.minMarryAge;
  const adultAt = d.lifecycle.stages[3]?.startAge ?? 18;
  for (let i = 2; i < members.length; i++) {
    const age = drawMemberAge(rng, d, cap);
    plans.push({
      person: must(members[i]),
      sex: rng.nextInt(2),
      age,
      child: age < adultAt,
    });
  }
  return plans;
}

/**
 * Founder genesis (spec 5.2/5.6): runs after `seedMinds`. Every household becomes a real pre-industrial
 * household: the first two members are a couple (one woman, one man, young adult to prime), the rest are
 * children (the couple's, with genes inherited) or elders and other adults (founders, parents 0). Each household
 * founds a `house` with a distinct surname while surnames last. Draws come from `life.genesis` only.
 * Stored birth ticks are real + EPOCH_TICKS with real <= 0, so `ageYears(stored, 0)` is the drawn age.
 */
export function seedLineage(
  world: World,
  t: LifeTokens,
  wt: Pick<WorldTokens, 'person'>,
  d: LifecycleData,
): void {
  const rng = world.rng.stream(LIFE_GENESIS_STREAM);
  const lineage = world.store(t.lineage);
  const vita = world.store(t.vita);
  const kin = world.store(t.kin);
  const houses = world.store(t.house);
  const byHousehold = new Map<number, EntityId[]>();
  world.store(wt.person).forEach((pid, i) => {
    const hh = world.store(wt.person).columns.household[i] ?? 0;
    const list = byHousehold.get(hh);
    if (list) list.push(pid);
    else byHousehold.set(hh, [pid]);
  });
  const houseCol = lineage.columns.house as unknown as Float64Array;
  const usedNames = new Set<number>();
  const spawn = (): EntityId => world.spawn();

  for (const hh of [...byHousehold.keys()].sort((a, b) => a - b)) {
    const members = (byHousehold.get(hh) ?? []).sort((a, b) => a - b);
    const plans = planHousehold(rng, d, members);
    const birth = (age: number): number => -(age * YEAR_TICKS + rng.nextRange(0, YEAR_TICKS - 1));
    const lineageOf = new Map<EntityId, EntityId>();
    const geneOf = new Map<EntityId, GeneRow>();
    const couple = members.length >= 2 ? plans.slice(0, 2) : [];
    const wife = couple.find((p) => p.sex === 0);
    const husband = couple.find((p) => p.sex === 1);
    let house = 0;
    const lastBirth = new Map<EntityId, number>();

    const found = (
      p: Plan,
      mother: number,
      father: number,
      genes: GeneRow,
      real: number,
    ): EntityId => {
      const id = addLineage(spawn, lineage, {
        mother,
        father,
        birthTick: real + EPOCH_TICKS,
        sex: p.sex,
        house,
        genes,
      });
      lineageOf.set(p.person, id);
      geneOf.set(p.person, genes);
      return id;
    };

    // The couple (or the lone founder) first, so the house can name its founder.
    const firsts = couple.length > 0 ? couple : plans.slice(0, 1);
    for (const p of firsts) found(p, 0, 0, drawFounderGenes(rng, d.genes), birth(p.age));
    const patri = d.lifecycle.houseLine === 'patrilineal';
    const head = couple.length > 0 ? (patri ? husband : wife) : plans[0];
    const nameCount = d.surnames.length;
    let name = rng.nextInt(nameCount);
    while (usedNames.has(name) && usedNames.size < nameCount) name = (name + 1) % nameCount;
    usedNames.add(name);
    house = addHouse(world, t, must(lineageOf.get(must(head).person)), name);
    for (const p of firsts) houseCol[idIndex(must(lineageOf.get(p.person)))] = house;

    const motherId = wife ? must(lineageOf.get(wife.person)) : 0;
    const fatherId = husband ? must(lineageOf.get(husband.person)) : 0;
    for (const p of plans.slice(firsts.length)) {
      const real = birth(p.age);
      if (p.child && wife && husband) {
        const g = inheritGenes(
          rng,
          must(geneOf.get(wife.person)),
          must(geneOf.get(husband.person)),
          d.genes,
        );
        found(p, motherId, fatherId, g, real);
        const prev = lastBirth.get(wife.person);
        if (prev === undefined || real > prev) lastBirth.set(wife.person, real);
      } else found(p, 0, 0, drawFounderGenes(rng, d.genes), real);
    }

    const personCols = world.store(wt.person).columns;
    for (const p of plans) {
      // M3 init employs everyone; people of a non-working stage start out of work (decide keeps it so).
      if (d.lifecycle.stages[stageOf(p.age, d.lifecycle)]?.works !== true)
        personCols.employed[idIndex(p.person)] = 0;
      vita.add(p.person, {
        lineage: must(lineageOf.get(p.person)),
        practice: 0,
        impairment: 0,
        stunting: 0,
        lastBirthTick: lastBirth.get(p.person) ?? NO_BIRTH_TICK,
      });
      kin.add(p.person, {
        spouse: 0,
        pregnantUntil: 0,
        unbornFather: 0,
      });
    }
    if (wife && husband) {
      kin.columns.spouse[idIndex(wife.person)] = husband.person;
      kin.columns.spouse[idIndex(husband.person)] = wife.person;
    }
    const hi = idIndex(house);
    houses.columns.members[hi] = plans.length;
    houses.columns.peakMembers[hi] = plans.length;
  }
}
