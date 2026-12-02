import type { EntityId } from '../kernel/entity/entityId';
import type { World } from '../kernel/world/world';
import { STAGE_IDS } from './dataSchemas';
import { longestChain } from './familyTree';
import { EPOCH_TICKS, YEAR_TICKS } from './lineage';
import { atAge } from './tables';
import type { LineageTokens } from './tokens';

/** Fixed-point value in hundredths (1234 = 12.34), or null when it cannot be derived from stored data. */
export type Fx = number | null;

export interface HouseRow {
  /** The house entity id. */
  readonly id: number;
  /** Index into the surname list. */
  readonly name: number;
  readonly members: number;
  readonly peak: number;
  readonly wealth: number;
  readonly extinct: boolean;
}

export interface LifeSummary {
  readonly tick: number;
  readonly population: number;
  /** Living people per life stage, in STAGE_IDS order. */
  readonly byStage: readonly number[];
  readonly births: number;
  readonly deaths: number;
  readonly deathsByCause: Readonly<Record<string, number>>;
  /** Share of all deaths per cause, permille, same keys as `deathsByCause`. */
  readonly deathSharePermille: Readonly<Record<string, number>>;
  readonly marriages: number;
  readonly capBlocked: number;
  readonly housesAlive: number;
  readonly housesExtinct: number;
  /** Living houses by members, then wealth, then id. */
  readonly topHouses: readonly HouseRow[];
  readonly longestGenerations: number;
  /** Lineage id of the founder at the root of the longest descent (0 = none). */
  readonly longestRoot: number;
  readonly techTier: number;
  readonly knowledge: number;
  /** Period life expectancy at birth, years x100 (null: too few deaths). */
  readonly lifeExpectancyAtBirth: Fx;
  /** True when the run is too short for everybody in the table to have died: the value is a lower bound. */
  readonly lifeTableTruncated: boolean;
  /** Per 1,000 births of the run, x100. */
  readonly infantMortality: Fx;
  readonly mortalityTo5: Fx;
  /** Children per woman born in the run who lived to 45+, x100. */
  readonly completedFertility: Fx;
  readonly completedFertilityWomen: number;
  /** Period total fertility rate, x100. */
  readonly totalFertilityRate: Fx;
  /** Maternal deaths per 1,000 births, x100. */
  readonly maternalDeaths: Fx;
  /** Boys per 1,000 girls at birth (integer), null without births. */
  readonly sexRatioAtBirth: number | null;
  /** Twin deliveries per 1,000 deliveries, x100. */
  readonly twinRate: Fx;
  /**
   * Mean age (years x100) at first marriage of people born in the run who married (archive `firstMarriage`);
   * founders are left out (they may have married before the records began). Null before any such marriage.
   */
  readonly meanAgeAtFirstMarriage: Fx;
  readonly firstMarriages: number;
}

/** Highest age bin of the life table; anyone older is folded into it (stages end at 79, mortality is ~certain by then). */
const MAX_BIN = 110;
const FERTILE_FROM = 15;
const FERTILE_TO = 49;

/** a/b in hundredths, rounded half up; null for an empty denominator. */
function ratioFx(a: number, b: number): Fx {
  return b <= 0 ? null : Math.floor((a * 200 + b) / (2 * b));
}

/** Hundredths with `dec` decimals (0..2), rounded half up, as text. */
export function fx(v: Fx, dec: 0 | 1 | 2 = 2): string {
  if (v === null) return 'n/a';
  const div = dec === 2 ? 1 : dec === 1 ? 10 : 100;
  const r = Math.floor((v + div / 2) / div);
  if (dec === 0) return String(r);
  const m = dec === 2 ? 100 : 10;
  const frac = String(r % m).padStart(dec, '0');
  return `${Math.floor(r / m)}.${frac}`;
}

interface Archive {
  /** Exposure in ticks by single year of age and sex (0 female, 1 male), inside the window [0, now]. */
  readonly exposure: readonly [Float64Array, Float64Array];
  readonly deaths: Float64Array;
}

/**
 * One pass over the permanent archive.
 *
 * Life expectancy at birth is a PERIOD life table (Chiang/Preston): for every single year of age a, exposure E_a
 * (person-years lived at that age inside the window [tick 0, now]) and deaths D_a give the death probability
 * q_a = D_a / (E_a + D_a / 2). Survivors l_{a+1} = l_a (1 - q_a), person-years L_a = l_a - d_a / 2, and
 * e0 = sum(L_a) / l_0. Founders (born before tick 0) count for their exposure, so the table is valid from the
 * first years, with no cohort needing to be extinct. Exposure is kept in exact integer ticks; only the final
 * divisions use IEEE `/`. When exposure stops before everybody died (a run shorter than a lifetime and no one
 * old enough) the table ends there and the result is flagged as a lower bound; with no deaths it is n/a.
 */
function scanArchive(world: World, t: LineageTokens, now: number): Archive {
  const lin = world.store(t.lineage);
  const exposure: [Float64Array, Float64Array] = [
    new Float64Array(MAX_BIN + 1),
    new Float64Array(MAX_BIN + 1),
  ];
  const deaths = new Float64Array(MAX_BIN + 1);
  lin.forEach((id) => {
    const birth = lin.get(id, 'birthTick') - EPOCH_TICKS;
    const cause = lin.get(id, 'cause');
    const end = cause !== 0 ? lin.get(id, 'deathTick') - EPOCH_TICKS : now;
    const sex = lin.get(id, 'sex') === 0 ? 0 : 1;
    const lo = Math.max(birth, 0);
    const hi = Math.min(end, now);
    if (hi > lo) {
      const from = Math.min(MAX_BIN, Math.floor((lo - birth) / YEAR_TICKS));
      const to = Math.min(MAX_BIN, Math.floor((hi - 1 - birth) / YEAR_TICKS));
      const ex = exposure[sex];
      for (let a = from; a <= to; a++) {
        const segLo = Math.max(lo, birth + a * YEAR_TICKS);
        const segHi = a === MAX_BIN ? hi : Math.min(hi, birth + (a + 1) * YEAR_TICKS);
        ex[a] = (ex[a] ?? 0) + (segHi - segLo);
      }
    }
    if (cause !== 0 && end >= 0 && end <= now) {
      const a = Math.min(MAX_BIN, Math.floor((end - birth) / YEAR_TICKS));
      deaths[a] = (deaths[a] ?? 0) + 1;
    }
  });
  return { exposure, deaths };
}

function lifeTable(a: Archive): { e0: Fx; truncated: boolean } {
  let totalDeaths = 0;
  for (const d of a.deaths) totalDeaths += d;
  if (totalDeaths === 0) return { e0: null, truncated: false };
  let l = 1;
  let person = 0;
  let truncated = false;
  for (let age = 0; age <= MAX_BIN; age++) {
    const e = ((a.exposure[0][age] ?? 0) + (a.exposure[1][age] ?? 0)) / YEAR_TICKS;
    const d = a.deaths[age] ?? 0;
    if (e === 0) {
      truncated = l > 0.02;
      break;
    }
    const q = Math.min(1, d / (e + d / 2));
    const dead = l * q;
    person += l - dead / 2;
    l -= dead;
  }
  return { e0: Math.floor(person * 100 + 0.5), truncated };
}

/** Birth-cohort figures, children per woman and fertility rates, all from the permanent archive. */
function cohortStats(world: World, t: LineageTokens, now: number, ar: Archive) {
  const lin = world.store(t.lineage);
  let infantBirths = 0;
  let infantDeaths = 0;
  let u5Births = 0;
  let u5Deaths = 0;
  let boys = 0;
  let girls = 0;
  const kids = new Map<number, number>();
  const deliveries = new Map<string, number>();
  const asfrBirths = new Float64Array(FERTILE_TO + 1);
  lin.forEach((id) => {
    const birth = lin.get(id, 'birthTick') - EPOCH_TICKS;
    if (birth < 0) return;
    const cause = lin.get(id, 'cause');
    const lived = cause !== 0 ? lin.get(id, 'deathTick') - EPOCH_TICKS - birth : now - birth;
    if (birth <= now - YEAR_TICKS) {
      infantBirths++;
      if (cause !== 0 && lived < YEAR_TICKS) infantDeaths++;
    }
    if (birth <= now - 5 * YEAR_TICKS) {
      u5Births++;
      if (cause !== 0 && lived < 5 * YEAR_TICKS) u5Deaths++;
    }
    if (lin.get(id, 'sex') === 0) girls++;
    else boys++;
    const m = lin.get(id, 'mother');
    if (m === 0) return;
    kids.set(m, (kids.get(m) ?? 0) + 1);
    const key = `${m}:${birth}`;
    deliveries.set(key, (deliveries.get(key) ?? 0) + 1);
    if (lin.has(m)) {
      const age = Math.floor(
        (birth - (lin.get(m as EntityId, 'birthTick') - EPOCH_TICKS)) / YEAR_TICKS,
      );
      if (age >= FERTILE_FROM && age <= FERTILE_TO) asfrBirths[age] = (asfrBirths[age] ?? 0) + 1;
    }
  });
  let women = 0;
  let womenKids = 0;
  let wed = 0;
  let wedTicks = 0;
  lin.forEach((id) => {
    const birth = lin.get(id, 'birthTick') - EPOCH_TICKS;
    if (birth < 0) return;
    const first = lin.get(id, 'firstMarriage');
    if (first !== 0 && first - EPOCH_TICKS <= now) {
      wed++;
      wedTicks += first - EPOCH_TICKS - birth;
    }
    if (lin.get(id, 'sex') !== 0) return;
    const end = lin.get(id, 'cause') !== 0 ? lin.get(id, 'deathTick') - EPOCH_TICKS : now;
    if (end - birth >= 45 * YEAR_TICKS) {
      women++;
      womenKids += kids.get(id) ?? 0;
    }
  });
  let tfr: Fx = 0;
  for (let a = FERTILE_FROM; a <= FERTILE_TO && tfr !== null; a++) {
    const e = ar.exposure[0][a] ?? 0;
    if (e === 0) tfr = null;
    else tfr += Math.floor(((asfrBirths[a] ?? 0) * YEAR_TICKS * 100) / e);
  }
  let twinSets = 0;
  for (const n of deliveries.values()) if (n >= 2) twinSets++;
  return {
    infant: ratioFx(infantDeaths * 1000, infantBirths),
    to5: ratioFx(u5Deaths * 1000, u5Births),
    women,
    fertility: ratioFx(womenKids, women),
    tfr,
    sexRatio: girls === 0 ? null : Math.floor((boys * 2000 + girls) / (2 * girls)),
    twins: ratioFx(twinSets * 1000, deliveries.size),
    marriageAge: ratioFx(wedTicks, wed * YEAR_TICKS),
    firstMarriages: wed,
  };
}

/** Everything the demography/house reports print, in one deterministic pass (no state is written). */
export function summarizeLife(world: World, t: LineageTokens, tick: number): LifeSummary {
  const tally = world.resource(t.lifeTally);
  const med = world.resource(t.medicine);
  const lin = world.store(t.lineage);
  const vita = world.store(t.vita);
  const persons = world.store(t.person);
  const byStage = STAGE_IDS.map(() => 0);
  persons.forEach((p) => {
    if (!vita.has(p)) return;
    const lid = vita.get(p, 'lineage') as EntityId;
    if (!lin.has(lid)) return;
    const age = Math.floor((tick + EPOCH_TICKS - lin.get(lid, 'birthTick')) / YEAR_TICKS);
    const s = atAge(t.tables.stageOfAge, age);
    byStage[s] = (byStage[s] ?? 0) + 1;
  });
  const deaths = tally.get('deaths');
  const deathsByCause: Record<string, number> = {};
  const deathSharePermille: Record<string, number> = {};
  for (const c of t.tables.causeIds) {
    const n = tally.get(`died_${c}`);
    deathsByCause[c] = n;
    deathSharePermille[c] = deaths > 0 ? Math.floor((n * 2000 + deaths) / (2 * deaths)) : 0;
  }
  const rows: HouseRow[] = [];
  let extinct = 0;
  const houses = world.store(t.house);
  houses.forEach((id) => {
    const dead = houses.get(id, 'status') !== 0;
    if (dead) extinct++;
    else
      rows.push({
        id,
        name: houses.get(id, 'name'),
        members: houses.get(id, 'members'),
        peak: houses.get(id, 'peakMembers'),
        wealth: houses.get(id, 'wealth'),
        extinct: false,
      });
  });
  rows.sort((a, b) => b.members - a.members || b.wealth - a.wealth || a.id - b.id);
  const ar = scanArchive(world, t, tick);
  const table = lifeTable(ar);
  const c = cohortStats(world, t, tick, ar);
  const births = tally.get('births');
  const chain = longestChain(world, t);
  return {
    tick,
    population: persons.count,
    byStage,
    births,
    deaths,
    deathsByCause,
    deathSharePermille,
    marriages: tally.get('marriages'),
    capBlocked: tally.get('capBlocked'),
    housesAlive: rows.length,
    housesExtinct: extinct,
    topHouses: rows,
    longestGenerations: chain.length,
    longestRoot: chain[0] ?? 0,
    techTier: med.get('techTier'),
    knowledge: med.get('knowledge'),
    lifeExpectancyAtBirth: table.e0,
    lifeTableTruncated: table.truncated,
    infantMortality: c.infant,
    mortalityTo5: c.to5,
    completedFertility: c.fertility,
    completedFertilityWomen: c.women,
    totalFertilityRate: c.tfr,
    maternalDeaths: ratioFx((deathsByCause.childbirth ?? 0) * 1000, births),
    sexRatioAtBirth: c.sexRatio,
    twinRate: c.twins,
    meanAgeAtFirstMarriage: c.marriageAge,
    firstMarriages: c.firstMarriages,
  };
}

export function renderDemography(s: LifeSummary): string[] {
  const lines: string[] = [];
  lines.push(`demography (year ${Math.floor(s.tick / YEAR_TICKS)}):`);
  lines.push(
    `  population ${s.population} | ${STAGE_IDS.map((id, i) => `${id} ${s.byStage[i] ?? 0}`).join(', ')}`,
  );
  lines.push(
    `  births ${s.births} | deaths ${s.deaths} | marriages ${s.marriages} | births blocked by capacity ${s.capBlocked}`,
  );
  const causes = Object.keys(s.deathsByCause)
    .filter((c) => (s.deathsByCause[c] ?? 0) > 0)
    .sort((a, b) => (s.deathsByCause[b] ?? 0) - (s.deathsByCause[a] ?? 0) || (a < b ? -1 : 1));
  lines.push(
    `  deaths by cause: ${causes.length === 0 ? 'none' : causes.map((c) => `${c} ${s.deathsByCause[c] ?? 0} (${fx((s.deathSharePermille[c] ?? 0) * 10, 1)}%)`).join(', ')}`,
  );
  const lb = s.lifeTableTruncated ? ' (lower bound: the run is shorter than a lifetime)' : '';
  lines.push(
    `  life expectancy at birth ${fx(s.lifeExpectancyAtBirth)} years (period life table)${s.lifeExpectancyAtBirth === null ? '' : lb}`,
  );
  lines.push(
    `  infant mortality ${fx(s.infantMortality, 1)} per 1000 | mortality to age 5 ${fx(s.mortalityTo5, 1)} per 1000 (births of the run)`,
  );
  lines.push(
    `  completed fertility ${fx(s.completedFertility)} children per woman (${s.completedFertilityWomen} women reaching 45) | period TFR ${fx(s.totalFertilityRate)}`,
  );
  lines.push(
    `  maternal deaths ${fx(s.maternalDeaths, 1)} per 1000 births | sex ratio at birth ${s.sexRatioAtBirth === null ? 'n/a' : `${s.sexRatioAtBirth} boys per 1000 girls`} | twins ${fx(s.twinRate, 1)} per 1000 deliveries`,
  );
  lines.push(
    `  mean age at first marriage ${s.meanAgeAtFirstMarriage === null ? 'n/a (nobody born in the run has married yet)' : `${fx(s.meanAgeAtFirstMarriage)} years (${s.firstMarriages} first marriages of people born in the run)`}`,
  );
  lines.push(
    `  houses ${s.housesAlive} alive, ${s.housesExtinct} extinct | longest descent ${s.longestGenerations} generations (founder #${s.longestRoot})`,
  );
  lines.push(`  medicine tier ${s.techTier} (knowledge ${s.knowledge})`);
  return lines;
}
