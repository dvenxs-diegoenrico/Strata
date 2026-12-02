import type { EntityId } from '../../kernel/entity/entityId';
import { idIndex } from '../../kernel/entity/entityId';
import type { EventId } from '../../kernel/events/event';
import type { System } from '../../kernel/pipeline/system';
import { STAGE_IDS } from '../dataSchemas';
import { carryingPeople, lineageCols, seasonAt, wealthRanks } from '../context';
import { DEATH_ACCESS, killPerson } from '../death';
import { applyEfficacy } from '../hazard';
import { ageYears } from '../lineage';
import {
  crowdingFactor,
  geneBonus,
  geneReduction,
  hungerFactor,
  scaleHazard,
  stressFactor,
  wealthFactor,
} from '../modifiers';
import { atAge, efficacyAt } from '../tables';
import type { LineageTokens } from '../tokens';

export const SICKNESS_STREAM = 'life.sickness';

/**
 * Sickness (spec 5.4/5.10), daily. Healthy people may fall ill (one illness at a time); the sick worsen,
 * recover or die. Onset per illness is precomputed per town x stage for the day (season, crowding,
 * sanitation, tier prevention), then scaled by the person's hunger, wealth and constitution.
 * Prevention: public measures cut onset by tier efficacy x positive sanitation (vaccination wipes out pox);
 * negative sanitation (T2 hospitals) raises it. Treatment: kill chance falls by tier efficacy x town care,
 * recovery rises with intelligence and care. One draw per person per day.
 */
export function conditionsSystem(t: LineageTokens): System {
  const death = DEATH_ACCESS(t, t, t);
  const tb = t.tables;
  const mm = t.life.mortality;
  const mod = mm.modifiers;
  const ge = t.life.genes.effects;
  /** `condition.severity` is a u8 in units of `severityUnit` permille; see mortality.json `conditions`. */
  const { severityUnit, severeAtPermille, impairmentLevel } = t.life.mortality.conditions;
  const nIll = tb.illnessIds.length;
  const nStage = STAGE_IDS.length;
  const cSick = tb.causeIndex.get('sickness')!;
  return {
    name: 'life.conditions',
    cadence: 'day',
    reads: [...death.reads, t.town, t.townHealth, t.medicine, t.psyche],
    writes: death.writes,
    streams: [SICKNESS_STREAM],
    mayChangeEntities: true,
    run(ctx) {
      const rng = ctx.rng(SICKNESS_STREAM);
      const persons = ctx.store(t.person);
      const vita = ctx.store(t.vita);
      const cond = ctx.store(t.condition);
      const res = ctx.store(t.residence);
      const psyche = ctx.store(t.psyche);
      const towns = ctx.store(t.town);
      const health = ctx.store(t.townHealth);
      const tally = ctx.resource(t.lifeTally);
      const tier = ctx.resource(t.medicine).get('techTier');
      const sanitation = tb.sanitation[tier]!;
      const season = seasonAt(ctx.tick);
      const lc = lineageCols(ctx, t);
      const { household, hunger } = persons.columns;
      const ranks = wealthRanks(ctx, t);

      // Per town: onset ppm [stage * nIll + illness] for today, and the town's care.
      const townOnset = new Map<number, Int32Array>();
      const townCare = new Map<number, number>();
      const onsetFor = (town: EntityId): Int32Array => {
        let row = townOnset.get(town);
        if (row !== undefined) return row;
        row = new Int32Array(nStage * nIll);
        const crowd = towns.has(town)
          ? crowdingFactor(
              towns.get(town, 'population'),
              carryingPeople(t, towns.get(town, 'capacity')),
              mod.crowding.abovePermille,
              mod.crowding.sicknessScalePermille,
            )
          : 1000;
        const insanitary = sanitation < 0 ? 1000 - sanitation : 1000;
        const prevention = Math.max(0, sanitation);
        for (let s = 0; s < nStage; s++)
          for (let il = 0; il < nIll; il++) {
            const base = scaleHazard(tb.onsetDaily[il]![s * 4 + season]!, crowd, insanitary);
            const eff = efficacyAt(tb, tier, tb.illnessEfficacyKey[il]!);
            row[s * nIll + il] = applyEfficacy(base, Math.max(0, eff), prevention);
          }
        townOnset.set(town, row);
        townCare.set(town, health.has(town) ? health.get(town, 'careCapacity') : 0);
        return row;
      };

      const dying: { id: EntityId; cause: EventId }[] = [];
      vita.forEach((id, vi) => {
        const li = idIndex(vita.columns.lineage[vi]!);
        const pi = idIndex(id);
        const hh = household[pi]! as EntityId;
        const town = res.get(hh, 'town') as EntityId;
        const row = onsetFor(town);
        const illness = cond.has(id) ? cond.get(id, 'illness') : 0;

        if (illness === 0) {
          const stage = atAge(tb.stageOfAge, ageYears(lc.birthTick[li]!, ctx.tick));
          const personal = [
            hungerFactor(hunger[pi]!, mod.hunger.above, mod.hunger.sicknessScalePermille),
            wealthFactor(ranks.get(idIndex(hh)) ?? 500, mod.wealth.sicknessReductionPermille),
            geneReduction(lc.constitution[li]!, ge.constitutionSicknessPermille),
            psyche.has(id)
              ? stressFactor(
                  psyche.get(id, 'mood'),
                  mod.stress.belowMood,
                  mod.stress.perMoodPermille,
                  mod.stress.maxPermille,
                )
              : 1000,
          ];
          let total = 0;
          for (let il = 0; il < nIll; il++) total += row[stage * nIll + il]!;
          if (total <= 0) return;
          const scaled = scaleHazard(total, ...personal);
          if (scaled <= 0) return;
          const r = rng.nextRange(0, 999_999);
          if (r >= scaled) return;
          // Which illness: the draw's position inside the scaled stack maps back onto the unscaled one.
          const target = Math.floor((r * total) / scaled);
          let acc = 0;
          let pick = nIll - 1;
          for (let il = 0; il < nIll; il++) {
            acc += row[stage * nIll + il]!;
            if (target < acc) {
              pick = il;
              break;
            }
          }
          if (!cond.has(id)) cond.add(id);
          cond.set(id, 'illness', pick + 1);
          cond.set(id, 'severity', 0);
          cond.set(id, 'since', ctx.tick);
          const key = `sick_${tb.illnessIds[pick]!}`;
          tally.set(key, tally.get(key) + 1);
          cond.set(
            id,
            'onset',
            ctx.emit({
              type: 'life.sick',
              actors: [id],
              payload: { illness: tb.illnessIds[pick]! },
            }),
          );
          return;
        }

        const il = illness - 1;
        const spec = mm.illnesses[il]!;
        const care = townCare.get(town) ?? 0;
        const eff = efficacyAt(tb, tier, tb.illnessEfficacyKey[il]!);
        const onset = cond.get(id, 'onset') as EventId;
        const sevPermille = Math.min(
          1000,
          cond.get(id, 'severity') * severityUnit + spec.severityStep,
        );
        cond.set(id, 'severity', Math.ceil(sevPermille / severityUnit));
        const kill = applyEfficacy(
          scaleHazard(
            spec.killPermille * sevPermille,
            geneReduction(lc.constitution[li]!, mod.constitution.survivalBonusPermille),
          ),
          eff,
          care,
        );
        const recover = scaleHazard(
          spec.recoverPermille * 1000,
          geneBonus(lc.intelligence[li]!, ge.intelligenceRecoveryPermille),
          1000 + Math.floor((Math.max(0, eff) * care) / 1000),
        );
        const r = rng.nextRange(0, 999_999);
        if (r < kill) {
          dying.push({ id, cause: onset });
        } else if (r < kill + recover) {
          cond.set(id, 'illness', 0);
          cond.set(id, 'severity', 0);
          const severe = sevPermille >= severeAtPermille;
          const ev = ctx.emit({
            type: 'life.recovered',
            actors: [id],
            causes: onset > 0 ? [onset] : [],
            payload: { illness: spec.id },
          });
          // Injuries (illnesses one can work through) leave marks like accidents; others only when severe.
          const chance = severe
            ? mm.impairmentChancePermille.severeIllness
            : spec.canWork
              ? mm.impairmentChancePermille.accident
              : 0;
          // A second, conditional draw: only survivors of severe illness or wounds roll for a lasting impairment.
          if (chance > 0 && rng.nextRange(0, 999) < chance) {
            vita.set(id, 'impairment', Math.min(255, vita.get(id, 'impairment') + impairmentLevel));
            ctx.emit({
              type: 'life.impaired',
              actors: [id],
              causes: [ev],
              payload: { illness: spec.id },
            });
          }
        }
      });

      for (const d of dying)
        if (persons.has(d.id))
          killPerson(ctx, t, t, t, t.life, d.id, cSick, d.cause > 0 ? [d.cause] : []);
    },
  };
}
