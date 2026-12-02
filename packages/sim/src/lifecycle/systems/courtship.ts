import type { EntityId } from '../../kernel/entity/entityId';
import { idIndex } from '../../kernel/entity/entityId';
import type { EventId } from '../../kernel/events/event';
import { ledgerResource, walletStore } from '../../kernel/ledger/ledger';
import type { System } from '../../kernel/pipeline/system';
import { TRAIT_IDS, VALUE_IDS } from '../../mind/dataSchemas';
import { adjustOpinion, opinionOf } from '../../mind/opinions';
import { lineageCols, wealthRanks } from '../context';
import { moveTo, newHousehold } from '../family';
import { ageYears } from '../lineage';
import { atAge, periodPpmFromYearlyPermille } from '../tables';
import type { LineageTokens } from '../tokens';

export const COURT_STREAM = 'life.court';
/** Suitors a seeker weighs per week (a handful of acquaintances, not the whole town). */
export const SUITORS = 5;
const REJECTION_OPINION = -10;

/** Attraction 0..1000 from data weights (spec 5.5). Pure; exported for tests and the UI. */
export function attraction(
  w: { personalityFit: number; sharedValues: number; proximity: number; wealth: number },
  parts: { fit: number; values: number; proximity: number; wealth: number },
): number {
  const total = w.personalityFit + w.sharedValues + w.proximity + w.wealth;
  if (total === 0) return 500;
  return Math.floor(
    (w.personalityFit * parts.fit +
      w.sharedValues * parts.values +
      w.proximity * parts.proximity +
      w.wealth * parts.wealth) /
      total,
  );
}

/**
 * Weekly courtship. Each single woman of marrying age seeks this week with the chance that makes the data's
 * mean first-marriage age come out (yearly 1 / (mean - min), divided by the base acceptance), weighs up to SUITORS single men of her town within
 * the age gap who are not close kin (parents, children, siblings), and proposes to the most attractive; acceptance
 * scales the data base rate by attraction. A marriage is symmetric, emits `life.marriage` and moves the couple:
 * into the man's or woman's household if one lives alone, else into a new household in her town with each
 * bringing a per-capita share. A rejection lowers her opinion of him.
 */
export function courtshipSystem(t: LineageTokens): System {
  const lc = t.life.lifecycle;
  const cw = lc.courtship.weights;
  const minAge = lc.marriage.minMarryAge;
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
    reads: [t.mind, t.town, t.vita, t.lineage],
    writes: [
      t.person,
      t.household,
      t.residence,
      t.inventory,
      t.psyche,
      t.kin,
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
        const lin = vita.columns.lineage[vi]!;
        const li = idIndex(lin);
        const age = ageYears(col.birthTick[li]!, ctx.tick);
        if (age < minAge || !marries[atAge(t.tables.stageOfAge, age)]) return;
        const town = res.get(persons.get(id, 'household') as EntityId, 'town');
        const s = { id, li, age, mother: col.mother[li]!, father: col.father[li]!, lin, town };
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
        for (let k = 0; k < looks; k++) {
          const m = pool[rng.nextInt(pool.length)]!;
          const op = opinionOf(psyche.columns, idIndex(w.id), m.id);
          const score = attraction(cw, {
            fit: diff(w.id, m.id, TRAIT_IDS, ''),
            values: diff(w.id, m.id, VALUE_IDS, 'v_'),
            proximity: 500 + op * 5,
            wealth: ranks.get(idIndex(persons.get(m.id, 'household'))) ?? 500,
          });
          if (score > bestScore || (score === bestScore && best !== undefined && m.id < best.id)) {
            best = m;
            bestScore = score;
          }
        }
        if (best === undefined) continue;
        const accept = Math.min(
          1000,
          Math.floor((lc.courtship.acceptBasePermille * bestScore) / 500),
        );
        if (rng.nextRange(0, 999) >= accept) {
          adjustOpinion(psyche.columns, idIndex(w.id), best.id, REJECTION_OPINION);
          continue;
        }
        taken.add(best.id);
        marry(w.id, best.id, w.town);
      }

      function marry(woman: EntityId, man: EntityId, town: number): void {
        kin.set(woman, 'spouse', man);
        kin.set(man, 'spouse', woman);
        tally.set('marriages', tally.get('marriages') + 1);
        const hw = persons.get(woman, 'household') as EntityId;
        const hm = persons.get(man, 'household') as EntityId;
        const households = ctx.store(t.household);
        let home: EntityId;
        if (households.get(hm, 'members') === 1) home = hm;
        else if (households.get(hw, 'members') === 1) home = hw;
        else home = newHousehold(ctx, t, town);
        moveTo(ctx, t, woman, home);
        moveTo(ctx, t, man, home);
        const causes = [persons.get(woman, 'lastEvent'), persons.get(man, 'lastEvent')].filter(
          (e) => e > 0,
        ) as EventId[];
        const ev = ctx.emit({
          type: 'life.marriage',
          actors: [woman, man],
          causes,
          payload: { household: home },
        });
        persons.set(woman, 'lastEvent', ev);
        persons.set(man, 'lastEvent', ev);
      }
    },
  };
}
