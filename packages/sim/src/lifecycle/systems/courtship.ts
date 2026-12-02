import type { EntityId } from '../../kernel/entity/entityId';
import { idIndex } from '../../kernel/entity/entityId';
import type { EventId } from '../../kernel/events/event';
import { ledgerResource, walletStore } from '../../kernel/ledger/ledger';
import type { System } from '../../kernel/pipeline/system';
import { TRAIT_IDS, VALUE_IDS } from '../../mind/dataSchemas';
import { adjustOpinion, opinionOf } from '../../mind/opinions';
import { lineageCols, wealthRanks } from '../context';
import { homeFor, moveCouple } from '../family';
import { EPOCH_TICKS, ageYears } from '../lineage';
import { atAge, periodPpmFromYearlyPermille } from '../tables';
import type { LineageTokens } from '../tokens';

export const COURT_STREAM = 'life.court';
/** Suitors a seeker weighs per week (a handful of acquaintances, not the whole town). */
export const SUITORS = 5;
const REJECTION_OPINION = -10;

/** Attraction 0..1000 from data weights (spec 5.5). Pure; exported for tests and the UI. */
export function attraction(
  w: {
    personalityFit: number;
    sharedValues: number;
    proximity: number;
    wealth: number;
    ageGap: number;
  },
  parts: { fit: number; values: number; proximity: number; wealth: number; age: number },
): number {
  const total = w.personalityFit + w.sharedValues + w.proximity + w.wealth + w.ageGap;
  if (total === 0) return 500;
  return Math.floor(
    (w.personalityFit * parts.fit +
      w.sharedValues * parts.values +
      w.proximity * parts.proximity +
      w.wealth * parts.wealth +
      w.ageGap * parts.age) /
      total,
  );
}

/**
 * Weekly courtship. Each single woman of marrying age seeks this week with the chance that makes the data's
 * mean first-marriage age come out (yearly 1 / (mean - min), divided by the base acceptance), weighs up to
 * SUITORS distinct single men of her town within the age gap who are not close kin (parents, children,
 * full or half siblings), and proposes to the most attractive: personality fit, shared values, her opinion of
 * him, his household's wealth, and how close his age lead is to the customary one (the data's mean
 * first-marriage ages of men minus women). He accepts with the data base rate scaled by HIS view of her (the
 * same score from his side). A marriage is symmetric, emits `life.marriage`, records each partner's first
 * marriage on the archive (`firstMarriage`) and the marriage event on `kin.marriage` (the cause of a
 * conception), and moves the couple (`homeFor`/`moveCouple`, family.ts). A refusal lowers her opinion of him
 * and emits `life.rejected`.
 */
export function courtshipSystem(t: LineageTokens): System {
  const lc = t.life.lifecycle;
  const cw = lc.courtship.weights;
  const minAge = lc.marriage.minMarryAge;
  const lead = lc.marriage.meanFirstMarriageMen - lc.marriage.meanFirstMarriageWomen;
  const gapRange = Math.max(1, lc.courtship.maxAgeGap);
  // Effective yearly marriage hazard 1 / (mean - min) once acceptance (~ the base rate) is accounted for.
  const seekPpm = periodPpmFromYearlyPermille(
    Math.min(
      1000,
      Math.floor(
        1_000_000 /
          (Math.max(1, lc.marriage.meanFirstMarriageWomen - minAge) *
            Math.max(1, lc.courtship.acceptBasePermille)),
      ),
    ),
    48,
  );
  const marries = lc.stages.map((s) => s.marries);
  return {
    name: 'life.courtship',
    cadence: 'week',
    reads: [t.mind, t.vita],
    writes: [
      t.person,
      t.household,
      t.residence,
      t.inventory,
      t.psyche,
      t.kin,
      t.lineage,
      t.lifeTally,
      walletStore,
      ledgerResource,
    ],
    streams: [COURT_STREAM],
    mayChangeEntities: true,
    run(ctx) {
      const rng = ctx.rng(COURT_STREAM);
      const persons = ctx.store(t.person);
      const vita = ctx.store(t.vita);
      const kin = ctx.store(t.kin);
      const lin = ctx.store(t.lineage);
      const minds = ctx.store(t.mind);
      const psyche = ctx.store(t.psyche);
      const res = ctx.store(t.residence);
      const tally = ctx.resource(t.lifeTally);
      const col = lineageCols(ctx, t);
      const ranks = wealthRanks(ctx, t);

      interface Single {
        id: EntityId;
        li: number;
        age: number;
        mother: number;
        father: number;
        lin: number;
        town: number;
      }
      const women: Single[] = [];
      const menByTown = new Map<number, Single[]>();
      vita.forEach((id, vi) => {
        if (kin.get(id, 'spouse') !== 0) return;
        const l = vita.columns.lineage[vi]!;
        const li = idIndex(l);
        const age = ageYears(col.birthTick[li]!, ctx.tick);
        if (age < minAge || !marries[atAge(t.tables.stageOfAge, age)]) return;
        const town = res.get(persons.get(id, 'household') as EntityId, 'town');
        const s = { id, li, age, mother: col.mother[li]!, father: col.father[li]!, lin: l, town };
        if (col.sex[li] === 0) women.push(s);
        else {
          const list = menByTown.get(town);
          if (list) list.push(s);
          else menByTown.set(town, [s]);
        }
      });

      const taken = new Set<number>();
      const related = (a: Single, b: Single): boolean =>
        a.mother === b.lin ||
        a.father === b.lin ||
        b.mother === a.lin ||
        b.father === a.lin ||
        (a.mother !== 0 && a.mother === b.mother) ||
        (a.father !== 0 && a.father === b.father);
      const diff = (a: EntityId, b: EntityId, keys: readonly string[], prefix: string): number => {
        let d = 0;
        for (const k of keys) d += Math.abs(minds.get(a, prefix + k) - minds.get(b, prefix + k));
        return 1000 - Math.min(1000, Math.floor((d * 1000) / (keys.length * 100)));
      };
      /** 1000 when his age lead is the customary one, falling linearly to 0 a full age gap away. */
      const ageFit = (w: Single, m: Single): number =>
        1000 - Math.min(1000, Math.floor((Math.abs(m.age - w.age - lead) * 1000) / gapRange));
      /** How `from` sees `to` (both directions share fit, values and age; opinion and wealth are personal). */
      const score = (from: Single, to: Single, w: Single, m: Single): number =>
        attraction(cw, {
          fit: diff(from.id, to.id, TRAIT_IDS, ''),
          values: diff(from.id, to.id, VALUE_IDS, 'v_'),
          proximity: 500 + opinionOf(psyche.columns, idIndex(from.id), to.id) * 5,
          wealth: ranks.get(idIndex(persons.get(to.id, 'household'))) ?? 500,
          age: ageFit(w, m),
        });

      for (const w of women) {
        if (rng.nextRange(0, 999_999) >= seekPpm) continue;
        const pool = (menByTown.get(w.town) ?? []).filter(
          (m) =>
            !taken.has(m.id) && Math.abs(m.age - w.age) <= lc.courtship.maxAgeGap && !related(w, m),
        );
        if (pool.length === 0) continue;
        let best: Single | undefined;
        let bestScore = -1;
        const looks = Math.min(SUITORS, pool.length);
        // distinct suitors: a partial Fisher-Yates shuffle of the pool (copy, stable input order)
        for (let k = 0; k < looks; k++) {
          const j = k + rng.nextInt(pool.length - k);
          const m = pool[j]!;
          pool[j] = pool[k]!;
          pool[k] = m;
          const sc = score(w, m, w, m);
          if (sc > bestScore || (sc === bestScore && best !== undefined && m.id < best.id)) {
            best = m;
            bestScore = sc;
          }
        }
        if (best === undefined) continue;
        const accept = Math.min(
          1000,
          Math.floor((lc.courtship.acceptBasePermille * score(best, w, w, best)) / 500),
        );
        if (rng.nextRange(0, 999) >= accept) {
          adjustOpinion(psyche.columns, idIndex(w.id), best.id, REJECTION_OPINION);
          ctx.emit({
            type: 'life.rejected',
            actors: [w.id, best.id],
            payload: { opinion: REJECTION_OPINION, acceptPermille: accept },
          });
          continue;
        }
        taken.add(best.id);
        marry(w, best);
      }

      function marry(w: Single, m: Single): void {
        const woman = w.id;
        const man = m.id;
        kin.set(woman, 'spouse', man);
        kin.set(man, 'spouse', woman);
        tally.set('marriages', tally.get('marriages') + 1);
        const home = homeFor(ctx, t, woman, man, w.town);
        const causes = [persons.get(woman, 'lastEvent'), persons.get(man, 'lastEvent')].filter(
          (e) => e > 0,
        ) as EventId[];
        const ev = ctx.emit({
          type: 'life.marriage',
          actors: [woman, man],
          causes,
          payload: { household: home },
        });
        for (const p of [w, m]) {
          kin.set(p.id, 'marriage', ev);
          persons.set(p.id, 'lastEvent', ev);
          if (lin.get(p.lin as EntityId, 'firstMarriage') === 0)
            lin.set(p.lin as EntityId, 'firstMarriage', ctx.tick + EPOCH_TICKS);
        }
        moveCouple(ctx, t, woman, man, home, ev);
      }
    },
  };
}
