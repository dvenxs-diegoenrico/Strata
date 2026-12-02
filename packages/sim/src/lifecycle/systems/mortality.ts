import type { EntityId } from '../../kernel/entity/entityId';
import { idIndex } from '../../kernel/entity/entityId';
import type { System } from '../../kernel/pipeline/system';
import { lineageCols, wealthRanks } from '../context';
import { DEATH_ACCESS, killPerson } from '../death';
import { ageYears } from '../lineage';
import { geneReduction, hungerFactor, scaleHazard, wealthFactor } from '../modifiers';
import { MAX_AGE, atAge, treated } from '../tables';
import type { LineageTokens } from '../tokens';

export const MORTALITY_STREAM = 'life.mortality';

/**
 * Old age, infancy and accidents (spec 5.4), daily. The three hazards compete: one draw per person per day
 * in [0, 1e6) is compared to their stacked ppm (old age, then infant, then accident), so the cause falls out of
 * where the draw lands. Same law as three independent rolls to first order, at a third of the RNG cost.
 * Collect-then-kill: deaths run after the scan in ascending person order.
 */
export function mortalitySystem(t: LineageTokens): System {
  const death = DEATH_ACCESS(t, t, t);
  const m = t.life.mortality.modifiers;
  const g = t.life.genes.effects;
  const tb = t.tables;
  // First age with an old-age hazard: the constitution shift must never pull anyone into a band before it.
  const oldAgeStart = Math.min(
    ...t.life.mortality.bands
      .filter((b) => b.cause === 'old_age' && b.perYearPermille > 0)
      .map((b) => b.fromAge),
  );
  const cOld = tb.causeIndex.get('old_age')!;
  const cInfant = tb.causeIndex.get('infant')!;
  const cAccident = tb.causeIndex.get('accident')!;
  return {
    name: 'life.mortality',
    cadence: 'day',
    reads: [...death.reads, t.town, t.townHealth, t.medicine],
    writes: death.writes,
    streams: [MORTALITY_STREAM],
    mayChangeEntities: true,
    run(ctx) {
      const rng = ctx.rng(MORTALITY_STREAM);
      const persons = ctx.store(t.person);
      const vita = ctx.store(t.vita);
      const res = ctx.store(t.residence);
      const health = ctx.store(t.townHealth);
      const tier = ctx.resource(t.medicine).get('techTier');
      const lc = lineageCols(ctx, t);
      const { household, hunger, employed } = persons.columns;
      const ranks = wealthRanks(ctx, t);
      const care = new Map<number, number>();
      const dying: { id: EntityId; cause: number }[] = [];

      vita.forEach((id, vi) => {
        const li = idIndex(vita.columns.lineage[vi]!);
        const age = ageYears(lc.birthTick[li]!, ctx.tick);
        const pi = idIndex(id);
        const hh = household[pi]! as EntityId;
        const hi = idIndex(hh);
        const town = res.get(hh, 'town') as EntityId;
        let townCare = care.get(town);
        if (townCare === undefined) {
          townCare = health.has(town) ? health.get(town, 'careCapacity') : 0;
          care.set(town, townCare);
        }
        const con = lc.constitution[li]!;
        const shift = Math.trunc(
          (t.life.mortality.modifiers.constitution.longevityShiftYears * (con - 128)) / 127,
        );
        const old =
          age < oldAgeStart
            ? 0
            : atAge(tb.oldAgeDaily, Math.min(MAX_AGE, Math.max(0, age - shift)));
        let infant = atAge(tb.infantDaily, age);
        if (infant > 0) {
          infant = scaleHazard(
            infant,
            hungerFactor(hunger[pi]!, m.hunger.above, m.hunger.infantScalePermille),
            wealthFactor(ranks.get(hi) ?? 500, m.wealth.infantReductionPermille),
          );
          infant = treated(infant, tb, tier, tb.keyInfant, townCare);
        }
        let accident = atAge(tb.accidentDaily, age);
        if (accident > 0) {
          accident = scaleHazard(
            accident,
            employed[pi] === 1 ? m.workWeekFactorPermille : 1000,
            geneReduction(lc.athleticism[li]!, g.athleticismAccidentPermille),
          );
          accident = treated(accident, tb, tier, tb.keyAccident, townCare);
        }
        const total = old + infant + accident;
        if (total <= 0) return;
        const r = rng.nextRange(0, 999_999);
        if (r >= total) return;
        dying.push({ id, cause: r < old ? cOld : r < old + infant ? cInfant : cAccident });
      });

      for (const d of dying)
        if (persons.has(d.id)) killPerson(ctx, t, t, t, t.life, d.id, d.cause, []);
    },
  };
}
