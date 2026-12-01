import type { EntityId } from '../../kernel/entity/entityId';
import { idIndex } from '../../kernel/entity/entityId';
import type { System } from '../../kernel/pipeline/system';
import { lineageCols } from '../context';
import { ageYears } from '../lineage';
import {
  advanceKnowledge,
  practitionerTarget,
  roleSplit,
  tierForKnowledge,
  townCarePermille,
} from '../medicine';
import type { LineageTokens } from '../tokens';

/**
 * Yearly medicine (spec 5.10, the thin practitioner hook):
 * 1. Knowledge decays, then grows with this year's scholars (people whose current verb is `study`), weighted by
 *    intelligence; the tech tier follows the data thresholds both ways and a change emits `life.techTier`.
 * 2. Per town: practitioners who died are simply gone; the shortfall to the data target is filled by the most
 *    intelligent eligible adults (verb `study` or `help`, intelligence and age gates), ties by id, no RNG; roles
 *    are filled by the tier's role split. Surplus practitioners keep practising (no forced retirement).
 * 3. `careCapacity` = folk care + practitioner coverage (permille); `sanitation` mirrors the tier (0..250, /4).
 */
export function medicineSystem(t: LineageTokens): System {
  const m = t.life.medicine;
  const verbIds = t.compiled.verbIds;
  const study = verbIds.indexOf('study') + 1;
  const help = verbIds.indexOf('help') + 1;
  return {
    name: 'life.medicine',
    cadence: 'year',
    reads: [t.person, t.residence, t.psyche, t.lineage, t.town],
    writes: [t.vita, t.townHealth, t.medicine],
    streams: [],
    run(ctx) {
      const persons = ctx.store(t.person);
      const vita = ctx.store(t.vita);
      const psyche = ctx.store(t.psyche);
      const res = ctx.store(t.residence);
      const towns = ctx.store(t.town);
      const health = ctx.store(t.townHealth);
      const med = ctx.resource(t.medicine);
      const lc = lineageCols(ctx, t);
      const lastVerb = psyche.columns.lastVerb!;

      interface TownRow {
        pop: number;
        practitioners: number;
        candidates: { id: EntityId; iq: number }[];
      }
      const rows = new Map<number, TownRow>();
      let scholarIq = 0;
      vita.forEach((id, vi) => {
        const li = idIndex(vita.columns.lineage[vi]!);
        const iq = lc.intelligence[li]!;
        const verb = psyche.has(id) ? lastVerb[idIndex(id)]! : 0;
        if (verb === study && study > 0) scholarIq += iq;
        const town = res.get(persons.get(id, 'household') as EntityId, 'town');
        let row = rows.get(town);
        if (row === undefined) {
          row = { pop: 0, practitioners: 0, candidates: [] };
          rows.set(town, row);
        }
        row.pop++;
        if (vita.columns.practice[vi]! > 0) row.practitioners++;
        else if (
          (verb === study || verb === help) &&
          verb > 0 &&
          iq >= m.practitioners.minIntelligence &&
          ageYears(lc.birthTick[li]!, ctx.tick) >= m.practitioners.minAge
        )
          row.candidates.push({ id, iq });
      });

      const before = med.get('techTier');
      const knowledge = advanceKnowledge(med.get('knowledge'), scholarIq, m);
      const tier = tierForKnowledge(knowledge, t.tables);
      med.set('knowledge', knowledge);
      if (tier !== before) {
        med.set('techTier', tier);
        ctx.emit({
          type: 'life.techTier',
          payload: { tier, from: before, label: m.tiers[tier]!.label },
          label: `medicine ${tier > before ? 'advances' : 'slips back'} to ${m.tiers[tier]!.label}`,
        });
      }

      const sanitation = Math.max(0, Math.min(250, Math.floor(t.tables.sanitation[tier]! / 4)));
      towns.forEach((town) => {
        const row = rows.get(town) ?? { pop: 0, practitioners: 0, candidates: [] };
        const need = practitionerTarget(row.pop, m) - row.practitioners;
        if (need > 0 && row.candidates.length > 0) {
          row.candidates.sort((a, b) => b.iq - a.iq || a.id - b.id);
          const chosen = row.candidates.slice(0, need);
          const split = roleSplit(chosen.length, tier, m);
          let k = 0;
          split.forEach((count, ri) => {
            for (let c = 0; c < count; c++)
              vita.set(chosen[k++]!.id, 'practice', m.practitioners.roles[ri]!.practice);
          });
          row.practitioners += chosen.length;
        }
        if (!health.has(town)) health.add(town);
        health.set(town, 'careCapacity', townCarePermille(row.practitioners, row.pop, m));
        health.set(town, 'sanitation', sanitation);
      });
    },
  };
}
