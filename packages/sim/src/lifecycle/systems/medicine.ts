import { idIndex } from '../../kernel/entity/entityId';
import type { System } from '../../kernel/pipeline/system';
import type { MindTokens } from '../../mind/schema';
import type { WorldTokens } from '../../world/schema';
import type { LifecycleData } from '../dataSchemas';
import { stageOf } from '../dataSchemas';
import { expressed } from '../genes';
import { EPOCH_TICKS, YEAR_TICKS } from '../lineage';
import { tierForKnowledge } from '../medicine';
import type { MedicineData } from '../medicineData';
import type { LifeTokens } from '../schema';
import { at, colOf } from './at';

/** Verbs whose last choice makes a person a scholar (study) or a practitioner candidate (help or study). */
const STUDY = 'study';
const CANDIDATE_VERBS = ['help', STUDY] as const;

/**
 * Yearly medicine (spec 5.10).
 * (a) World knowledge: k' = k - floor(k * decay / 1000) + floor(perScholarPoints * sum(intelligence) / 128) over
 *     persons whose last verb is `study`; the tech tier follows the knowledge up AND down (`life.techTier`).
 * (b) Each town's `sanitation` comes from the tier data.
 * (c) Practitioners are recomputed from the store each year: dead people are gone with their vita; people in the
 *     last life stage (twilight) retire. Free slots (target minus the
 *     current practitioners; target = max(floor(population * perTownPermille / 1000), minPerTown for towns of
 *     at least minTownPopulation)) go to candidates: last verb help/study, expressed intelligence >= minIntelligence,
 *     age >= minAge in a working stage that is not the last, no practice yet. Candidates are ranked by one
 *     `life.practice` draw each; the role is drawn by weight among roles staffed at the current tier.
 *     Practitioners keep `person.employed = 1`. `careCapacity` = the practitioner count of the town.
 */
export function medicineSystem(
  t: LifeTokens,
  wt: Pick<WorldTokens, 'person' | 'residence' | 'town'>,
  mt: Pick<MindTokens, 'psyche'>,
  d: Pick<LifecycleData, 'lifecycle'> & { readonly medicine: MedicineData },
  verbIds: readonly string[],
): System {
  const m = d.medicine;
  const studyIdx = verbIds.indexOf(STUDY);
  if (studyIdx < 0) throw new RangeError(`medicineSystem: verb '${STUDY}' is not in the catalog`);
  const candidateCodes = CANDIDATE_VERBS.map((v) => {
    const i = verbIds.indexOf(v);
    if (i < 0) throw new RangeError(`medicineSystem: verb '${v}' is not in the catalog`);
    return i + 1;
  });
  const stages = d.lifecycle.stages;
  const lastStage = stages.length - 1;
  const { perTownPermille, minTownPopulation, minPerTown, minIntelligence, minAge, roles } =
    m.practitioners;
  const perScholar = m.knowledge.perScholarPoints;
  const decay = m.knowledge.decayPermillePerYear;
  return {
    name: 'life.medicine',
    cadence: 'year',
    reads: [wt.residence, wt.town, t.lineage, mt.psyche],
    writes: [wt.person, t.vita, t.townHealth, t.medicine],
    streams: ['life.practice'],
    run(ctx) {
      const persons = ctx.store(wt.person);
      const towns = ctx.store(wt.town);
      const health = ctx.store(t.townHealth);
      const vita = ctx.store(t.vita);
      const res = ctx.resource(t.medicine);
      const lastVerb = colOf(ctx.store(mt.psyche).columns, 'lastVerb');
      const { household, employed } = persons.columns;
      const { town: home } = ctx.store(wt.residence).columns;
      const { lineage: link, stunting, practice } = vita.columns;
      const lineageCols = ctx.store(t.lineage).columns;
      const birthTick = colOf(lineageCols, 'birthTick');
      const intelligence = colOf(lineageCols, 'intelligence');

      // Pass 1: scholars, town populations, current practitioners, candidates.
      let scholarInt = 0;
      const population = new Map<number, number>();
      const practising = new Map<number, number>();
      const candidates = new Map<number, number[]>();
      persons.forEachIndex((i) => {
        const li = idIndex(at(link, i));
        const ti = idIndex(at(home, idIndex(at(household, i))));
        population.set(ti, (population.get(ti) ?? 0) + 1);
        const intel = expressed(at(intelligence, li), at(stunting, i));
        const verb = at(lastVerb, i);
        if (verb === studyIdx + 1) scholarInt += intel;
        const age = Math.floor((ctx.tick + EPOCH_TICKS - at(birthTick, li)) / YEAR_TICKS);
        const stage = stageOf(age, d.lifecycle);
        if (at(practice, i) > 0) {
          if (stage >= lastStage) {
            practice[i] = 0; // retired
          } else {
            practising.set(ti, (practising.get(ti) ?? 0) + 1);
            employed[i] = 1;
          }
          return;
        }
        const st = stages[stage];
        if (st === undefined || !st.works || stage >= lastStage || age < minAge) return;
        if (intel < minIntelligence || !candidateCodes.includes(verb)) return;
        const list = candidates.get(ti);
        if (list === undefined) candidates.set(ti, [i]);
        else list.push(i);
      });

      // (a) knowledge and tier.
      const old = res.get('knowledge');
      const knowledge =
        old - Math.floor((old * decay) / 1000) + Math.floor((perScholar * scholarInt) / 128);
      res.set('knowledge', knowledge);
      const oldTier = res.get('techTier');
      const tier = tierForKnowledge(knowledge, m);
      if (tier !== oldTier) {
        res.set('techTier', tier);
        ctx.emit({
          type: 'life.techTier',
          payload: { from: oldTier, to: tier, knowledge },
          label: tier > oldTier ? 'knowledge-rose' : 'knowledge-fell',
        });
      }

      // (c) apprenticeship, per town in ascending index order.
      const open = roles.filter((r) => r.minTier <= tier);
      const openWeight = open.reduce((a, r) => a + r.weightPermille, 0);
      const rng = ctx.rng('life.practice');
      towns.forEachIndex((ti) => {
        const pop = population.get(ti) ?? 0;
        const target = Math.max(
          Math.floor((pop * perTownPermille) / 1000),
          pop >= minTownPopulation ? minPerTown : 0,
        );
        const slots = target - (practising.get(ti) ?? 0);
        const list = candidates.get(ti);
        if (slots <= 0 || list === undefined || openWeight <= 0) return;
        const ranked = list
          .map((i) => ({ i, draw: rng.nextU32() }))
          .sort((a, b) => a.draw - b.draw || a.i - b.i);
        for (const { i } of ranked.slice(0, slots)) {
          let pick = rng.nextInt(openWeight);
          let role = open[0];
          for (const r of open) {
            role = r;
            if (pick < r.weightPermille) break;
            pick -= r.weightPermille;
          }
          practice[i] = role?.practice ?? 0;
          employed[i] = 1;
          practising.set(ti, (practising.get(ti) ?? 0) + 1);
        }
      });

      // (b) per-town sanitation and care capacity.
      const sanitation = m.tiers[tier]?.sanitation ?? 0;
      towns.forEach((id, ti) => {
        if (!health.has(id)) health.add(id);
        health.columns.sanitation[ti] = sanitation;
        health.columns.careCapacity[ti] = practising.get(ti) ?? 0;
      });
    },
  };
}
