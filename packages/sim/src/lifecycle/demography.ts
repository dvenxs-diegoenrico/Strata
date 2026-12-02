import { CAL } from '../kernel/clock/calendar';
import type { EntityId } from '../kernel/entity/entityId';
import type { GameEvent } from '../kernel/events/event';
import type { World } from '../kernel/world/world';
import { STAGE_IDS } from './dataSchemas';
import { EPOCH_TICKS, YEAR_TICKS, ageYears, longestDescent } from './lineage';
import type { LineageTokens } from './tokens';

export interface HouseRow {
  readonly name: string;
  readonly members: number;
  readonly peak: number;
  readonly wealth: number;
  readonly extinct: boolean;
}

export interface LifeSummary {
  readonly population: number;
  /** Living people per life stage (STAGE_IDS order). */
  readonly byStage: readonly number[];
  readonly births: number;
  readonly deaths: number;
  readonly deathsByCause: Readonly<Record<string, number>>;
  /** Mean age at death of people born during the run (cohorts old enough to be nearly gone), else of all the dead. */
  readonly lifeExpectancyAtBirth: number;
  /** Deaths before the first birthday per 1000 births of cohorts at least a year old. */
  readonly infantMortalityPermille: number;
  /** Mean children of women born during the run who reached 50 (or died after 45). */
  readonly completedFertility: number;
  readonly marriages: number;
  readonly housesAlive: number;
  readonly housesExtinct: number;
  readonly topHouses: readonly HouseRow[];
  readonly longestGenerations: number;
  readonly techTier: number;
  readonly tierLabel: string;
}

const real = (stored: number): number => stored - EPOCH_TICKS;

/** Demography of a lineage world, read from the permanent archive. Pure and deterministic. */
export function summarizeLife(world: World, t: LineageTokens): LifeSummary {
  const lin = world.store(t.lineage);
  const tally = world.resource(t.lifeTally);
  const now = world.clock.tick;
  const horizon = now - 60 * YEAR_TICKS;
  const kids = new Map<number, number>();
  lin.forEach((id) => {
    const m = lin.get(id, 'mother');
    if (m !== 0) kids.set(m, (kids.get(m) ?? 0) + 1);
  });
  let ageSum = 0;
  let ageN = 0;
  let allSum = 0;
  let allN = 0;
  let cohort = 0;
  let infant = 0;
  let women = 0;
  let womenKids = 0;
  lin.forEach((id) => {
    const born = real(lin.get(id, 'birthTick'));
    const dead = lin.get(id, 'cause') !== 0;
    const age = Math.floor(((dead ? real(lin.get(id, 'deathTick')) : now) - born) / YEAR_TICKS);
    if (dead) {
      allSum += age;
      allN++;
    }
    if (born < 0) return;
    if (born <= now - YEAR_TICKS) {
      cohort++;
      if (dead && age < 1) infant++;
    }
    if (born <= horizon && dead) {
      ageSum += age;
      ageN++;
    }
    if (born <= horizon && lin.get(id, 'sex') === 0 && (age >= 50 || (dead && age >= 45))) {
      women++;
      womenKids += kids.get(id) ?? 0;
    }
  });
  const byStage = new Array<number>(STAGE_IDS.length).fill(0);
  const vita = world.store(t.vita);
  vita.forEach((id) => {
    const lid = vita.get(id, 'lineage') as EntityId;
    const age = ageYears(lin.get(lid, 'birthTick'), now);
    const s = t.tables.stageOfAge[Math.min(130, Math.max(0, age))] ?? 0;
    byStage[s] = (byStage[s] ?? 0) + 1;
  });
  const deathsByCause: Record<string, number> = {};
  for (const c of t.tables.causeIds) deathsByCause[c] = tally.get(`died_${c}`);
  const houses = houseRows(world, t);
  const tier = world.resource(t.medicine).get('techTier');
  return {
    population: world.store(t.person).count,
    byStage,
    births: tally.get('births'),
    deaths: tally.get('deaths'),
    deathsByCause,
    lifeExpectancyAtBirth: ageN > 0 ? ageSum / ageN : allN > 0 ? allSum / allN : 0,
    infantMortalityPermille: cohort > 0 ? Math.round((infant * 1000) / cohort) : 0,
    completedFertility: women > 0 ? womenKids / women : 0,
    marriages: tally.get('marriages'),
    housesAlive: houses.filter((h) => !h.extinct).length,
    housesExtinct: houses.filter((h) => h.extinct).length,
    topHouses: houses.slice(0, 8),
    longestGenerations: longestDescent(lin).generations,
    techTier: tier,
    tierLabel: t.life.medicine.tiers[tier]?.label ?? '',
  };
}

/** All houses, living first, then by peak size and name index (deterministic). */
export function houseRows(world: World, t: LineageTokens): HouseRow[] {
  const houses = world.store(t.house);
  const rows: (HouseRow & { key: number })[] = [];
  houses.forEach((id, i) => {
    rows.push({
      name: t.life.surnames[houses.columns.name[i] ?? 0] ?? '?',
      members: houses.columns.members[i] ?? 0,
      peak: houses.columns.peakMembers[i] ?? 0,
      wealth: houses.columns.wealth[i] ?? 0,
      extinct: houses.columns.status[i] === 1,
      key: id,
    });
  });
  rows.sort(
    (a, b) =>
      Number(a.extinct) - Number(b.extinct) ||
      b.peak - a.peak ||
      b.members - a.members ||
      a.key - b.key,
  );
  return rows;
}

export function renderDemography(s: LifeSummary): string[] {
  const total = Math.max(1, s.deaths);
  const causes = Object.entries(s.deathsByCause)
    .filter(([, n]) => n > 0)
    .sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))
    .map(([c, n]) => `${c} ${Math.round((n * 100) / total)}%`)
    .join(', ');
  return [
    `demography: ${s.population} alive | ${s.births} births, ${s.deaths} deaths, ${s.marriages} marriages`,
    `  by stage: ${STAGE_IDS.map((id, i) => `${id} ${s.byStage[i] ?? 0}`).join(' | ')}`,
    `  life expectancy at birth ${s.lifeExpectancyAtBirth.toFixed(1)} y | infant mortality ${s.infantMortalityPermille} per mille | completed fertility ${s.completedFertility.toFixed(2)}`,
    `  deaths by cause: ${causes || 'none'}`,
    `  houses: ${s.housesAlive} alive, ${s.housesExtinct} extinct | longest family line ${s.longestGenerations} generations | medicine: ${s.tierLabel} (T${s.techTier})`,
  ];
}

export function renderHouses(rows: readonly HouseRow[], top: number): string[] {
  const out = ['houses:'];
  for (const h of rows.slice(0, top))
    out.push(
      `  House ${h.name.padEnd(14)} ${h.extinct ? 'extinct' : `${String(h.members).padStart(3)} living`} | peak ${String(h.peak).padStart(3)} | wealth ${h.wealth}`,
    );
  return out;
}

/**
 * ASCII descendant tree of one lineage record (one line per person, 2-space indent per generation), cut at
 * `maxGenerations` below the root. `root` 0 picks the founder of the longest descent.
 */
export function renderTree(
  world: World,
  t: LineageTokens,
  root: number,
  maxGenerations: number,
): string[] {
  const lin = world.store(t.lineage);
  const start = root === 0 ? longestDescent(lin).root : (root as EntityId);
  if (!lin.has(start)) return [`no lineage record ${root}`];
  const children = new Map<number, EntityId[]>();
  lin.forEach((id) => {
    for (const p of [lin.get(id, 'mother'), lin.get(id, 'father')]) {
      if (p === 0) continue;
      const list = children.get(p);
      if (list === undefined) children.set(p, [id]);
      else if (!list.includes(id)) list.push(id);
    }
  });
  const houses = world.store(t.house);
  const line = (id: EntityId, depth: number): string => {
    const born = Math.floor(real(lin.get(id, 'birthTick')) / YEAR_TICKS);
    const cause = lin.get(id, 'cause');
    const died =
      cause === 0
        ? 'alive'
        : `d.${Math.floor(real(lin.get(id, 'deathTick')) / YEAR_TICKS)} ${t.tables.causeIds[cause - 1] ?? '?'}`;
    const h = lin.get(id, 'house') as EntityId;
    const surname = houses.has(h) ? (t.life.surnames[houses.get(h, 'name')] ?? '?') : '?';
    const sex = lin.get(id, 'sex') === 0 ? 'F' : 'M';
    return `${'  '.repeat(depth)}${surname} #${id} ${sex} b.${born} ${died}`;
  };
  const out: string[] = [];
  const walk = (id: EntityId, depth: number): void => {
    out.push(line(id, depth));
    if (depth >= maxGenerations - 1) return;
    for (const c of (children.get(id) ?? []).sort((a, b) => a - b)) walk(c, depth + 1);
  };
  walk(start, 0);
  out.unshift(
    `family tree of #${start} (${generationDepthBelow(children, start)} generations below):`,
  );
  return out;
}

function generationDepthBelow(children: Map<number, EntityId[]>, root: number): number {
  let best = 0;
  const stack: [number, number][] = [[root, 0]];
  while (stack.length > 0) {
    const [id, d] = stack.pop() ?? [0, 0];
    best = Math.max(best, d);
    for (const c of children.get(id) ?? []) stack.push([c, d + 1]);
  }
  return best;
}

/** Yearly births/deaths/marriages plus medicine advances and the end of big houses, from the event log. */
export function lineageChronicle(events: readonly GameEvent[]): string[] {
  const years = new Map<
    number,
    { b: number; d: number; m: number; notes: string[]; causes: Map<string, number> }
  >();
  const slot = (tick: number) => {
    const y = Math.floor(tick / CAL.hoursPerYear) + 1;
    let s = years.get(y);
    if (s === undefined) {
      s = { b: 0, d: 0, m: 0, notes: [], causes: new Map() };
      years.set(y, s);
    }
    return s;
  };
  for (const e of events) {
    if (e.type === 'life.birth') slot(e.tick).b++;
    else if (e.type === 'life.marriage') slot(e.tick).m++;
    else if (e.type === 'person.died') {
      const s = slot(e.tick);
      s.d++;
      const c = String(e.payload.causeId ?? e.payload.cause);
      s.causes.set(c, (s.causes.get(c) ?? 0) + 1);
    } else if (e.type === 'life.techTier')
      slot(e.tick).notes.push(
        `medicine ${Number(e.payload.to) > Number(e.payload.from) ? 'advances' : 'slips back'} to tier T${String(e.payload.to)}`,
      );
    else if (e.type === 'life.houseExtinct' && Number(e.payload.peak) >= 6)
      slot(e.tick).notes.push(`${e.label} (it once counted ${String(e.payload.peak)})`);
  }
  const lines: string[] = [];
  for (const y of [...years.keys()].sort((a, b) => a - b)) {
    const s = years.get(y);
    if (s === undefined) continue;
    const top = [...s.causes.entries()].sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))[0];
    lines.push(
      `Year ${y}: ${s.b} born, ${s.d} died${top ? ` (mostly ${top[0]})` : ''}, ${s.m} married`,
    );
    for (const n of s.notes) lines.push(`  ! ${n}`);
  }
  return lines;
}
