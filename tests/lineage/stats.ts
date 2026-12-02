import type { LineageSim } from './helpers';
import { YEAR } from './helpers';

/** Demographic statistics straight from the archive (test-side; the CLI has its own summary). */
export interface VitalStats {
  population: number;
  births: number;
  deaths: number;
  /** Mean age at death (years) of people born during the run whose fate is known (dead), born early enough. */
  lifeExpectancy: number;
  /** Deaths before age 1 per 1000 births (births in the first part of the run). */
  infantMortality: number;
  /** Mean children ever born to women born during the run who reached 50 or died after 45. */
  completedFertility: number;
  causeShare: Record<string, number>;
  /** Living people under 30 / living people 50+. */
  youngOverOld: number;
}

export function vitalStats(s: LineageSim): VitalStats {
  const t = s.def.tokens;
  const lin = s.world.store(t.lineage);
  const tally = s.world.resource(t.lifeTally);
  const now = s.tick;
  const EPOCH = 100 * YEAR;
  const horizon = now - 60 * YEAR; // cohorts born before this have (nearly) all died
  let ageSum = 0;
  let ageN = 0;
  let infantDeaths = 0;
  let cohortBirths = 0;
  const kids = new Map<number, number>();
  lin.forEach((id) => {
    const m = lin.get(id, 'mother');
    if (m !== 0) kids.set(m, (kids.get(m) ?? 0) + 1);
  });
  let womenN = 0;
  let womenKids = 0;
  let young = 0;
  let old = 0;
  lin.forEach((id) => {
    const born = lin.get(id, 'birthTick') - EPOCH;
    const cause = lin.get(id, 'cause');
    const died = lin.get(id, 'deathTick') - EPOCH;
    const age = Math.floor(((cause !== 0 ? died : now) - born) / YEAR);
    if (cause === 0) {
      if (age < 30) young++;
      else if (age >= 50) old++;
    }
    if (born < 0) return;
    if (born <= now - YEAR) {
      cohortBirths++;
      if (cause !== 0 && age < 1) infantDeaths++;
    }
    if (born <= horizon) {
      ageSum += age;
      ageN++;
      if (lin.get(id, 'sex') === 0 && (age >= 50 || (cause !== 0 && age >= 45))) {
        womenN++;
        womenKids += kids.get(id) ?? 0;
      }
    }
  });
  const deaths = tally.get('deaths');
  const causeShare: Record<string, number> = {};
  for (const c of t.tables.causeIds)
    causeShare[c] = deaths > 0 ? tally.get(`died_${c}`) / deaths : 0;
  return {
    population: s.world.store(t.person).count,
    births: tally.get('births'),
    deaths,
    lifeExpectancy: ageN > 0 ? ageSum / ageN : NaN,
    infantMortality: cohortBirths > 0 ? (infantDeaths * 1000) / cohortBirths : NaN,
    completedFertility: womenN > 0 ? womenKids / womenN : NaN,
    causeShare,
    youngOverOld: old > 0 ? young / old : Infinity,
  };
}
