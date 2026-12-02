import type { EntityId } from '../../kernel/entity/entityId';
import { idIndex } from '../../kernel/entity/entityId';
import type { EventId } from '../../kernel/events/event';
import type { System } from '../../kernel/pipeline/system';
import { GENE_IDS } from '../dataSchemas';
import { drawChildMind } from '../childMind';
import { carryingPeople, lineageCols } from '../context';
import { DEATH_ACCESS, killPerson } from '../death';
import { NO_BIRTH_TICK } from '../genesis';
import { inheritGenes, type GeneRow } from '../genes';
import { applyEfficacy } from '../hazard';
import { houseOfChild } from '../houses';
import { EPOCH_TICKS, addLineage, ageYears } from '../lineage';
import { geneReduction, hungerFactor, scaleHazard } from '../modifiers';
import { atAge, efficacyAt } from '../tables';
import type { LineageTokens } from '../tokens';

export const BIRTH_STREAM = 'life.birth';
export const GENE_STREAM = 'life.gene';
/** Births stop (with an event) when the archive and live entities reach this share of capacity. */
export const CAP_PERMILLE = 900;

/**
 * Conception and birth (spec 5.5/5.10), daily.
 * - A married, fertile, non-pregnant woman past her birth spacing conceives with the fertility curve's daily
 *   chance, scaled down by her hunger (food security) and by town crowding above the soft cap.
 *   The father is recorded at conception (`unbornFather`), so his death before term still names him.
 * - At term: twins by data chance; each child gets a lineage record (genes inherited, house by line), a person in
 *   the mother's household, and a mind blended from the parents. The mother then faces the childbirth risk
 *   (age band x parity x constitution, treated by medicine and town care) and may die through `killPerson`.
 * - Near entity capacity a due birth is cancelled with `life.capBlocked` instead of throwing.
 */
export function birthsSystem(t: LineageTokens): System {
  const lc = t.life.lifecycle;
  const tb = t.tables;
  const death = DEATH_ACCESS(t, t, t);
  const fertile = lc.stages.map((s) => s.fertile);
  const spacing = lc.minBirthSpacingDays * 24;
  const gestation = lc.gestationDays * 24;
  const hm = t.life.mortality.modifiers.hunger;
  const cChildbirth = tb.causeIndex.get('childbirth')!;
  return {
    name: 'life.births',
    cadence: 'day',
    reads: [...death.reads, t.town, t.townHealth, t.medicine],
    writes: [...death.writes],
    streams: [BIRTH_STREAM, GENE_STREAM],
    mayChangeEntities: true,
    run(ctx) {
      const rng = ctx.rng(BIRTH_STREAM);
      const persons = ctx.store(t.person);
      const vita = ctx.store(t.vita);
      const kin = ctx.store(t.kin);
      const lin = ctx.store(t.lineage);
      const towns = ctx.store(t.town);
      const res = ctx.store(t.residence);
      const col = lineageCols(ctx, t);
      const { household, hunger } = persons.columns;

      const due: EntityId[] = [];
      const crowd = new Map<number, number>();
      vita.forEach((id, vi) => {
        const li = idIndex(vita.columns.lineage[vi]!);
        if (col.sex[li] !== 0) return;
        const until = kin.get(id, 'pregnantUntil');
        if (until > 0) {
          if (until <= ctx.tick) due.push(id);
          return;
        }
        const spouse = kin.get(id, 'spouse');
        if (spouse === 0) return;
        const age = ageYears(col.birthTick[li]!, ctx.tick);
        if (!fertile[atAge(tb.stageOfAge, age)]) return;
        if (ctx.tick - vita.columns.lastBirthTick[vi]! < spacing) return;
        const base = atAge(tb.conceptionDaily, age);
        if (base <= 0) return;
        const pi = idIndex(id);
        const town = res.get(household[pi]! as EntityId, 'town');
        let throttle = crowd.get(town);
        if (throttle === undefined) {
          throttle = towns.has(town)
            ? softCapFactor(
                towns.get(town as EntityId, 'population'),
                carryingPeople(t, towns.get(town as EntityId, 'capacity')),
                lc.softCapPerTownPermille,
              )
            : 1000;
          crowd.set(town, throttle);
        }
        // Food security: the hunger ramp turned upside down (1000 when fed, toward 0 when starving).
        const fed = Math.max(0, 2000 - hungerFactor(hunger[pi]!, hm.above, 2000));
        const ppm = scaleHazard(base, fed, throttle);
        if (rng.nextRange(0, 999_999) >= ppm) return;
        kin.set(id, 'pregnantUntil', ctx.tick + gestation);
        kin.set(id, 'unbornFather', vita.get(spouse as EntityId, 'lineage'));
      });

      for (const mother of due) deliver(mother);

      function deliver(mother: EntityId): void {
        const tally = ctx.resource(t.lifeTally);
        if (!capacityLeft(2)) {
          kin.set(mother, 'pregnantUntil', 0);
          tally.set('capBlocked', tally.get('capBlocked') + 1);
          ctx.emit({
            type: 'life.capBlocked',
            actors: [mother],
            payload: { capPermille: CAP_PERMILLE },
          });
          return;
        }
        const geneRng = ctx.rng(GENE_STREAM);
        const mLin = vita.get(mother, 'lineage') as EntityId;
        const fLin = kin.get(mother, 'unbornFather') as EntityId;
        const genesOf = (l: EntityId): GeneRow => {
          const row = {} as Record<(typeof GENE_IDS)[number], number>;
          for (const g of GENE_IDS)
            row[g] = l !== 0 && lin.has(l) ? lin.get(l, g) : t.life.genes.founder.mean;
          return row;
        };
        const twins = rng.nextRange(0, 999) < lc.twinsPermille ? 2 : 1;
        const hh = persons.get(mother, 'household') as EntityId;
        const house = houseOfChild(lin, mLin, fLin, lc.houseLine);
        const minds = ctx.store(t.mind);
        const motherMind = mindRow(mother);
        const father = livingPerson(fLin);
        const fatherMind = father === 0 ? motherMind : mindRow(father);
        let birthEvent = 0 as EventId;
        for (let k = 0; k < twins; k++) {
          const genes = inheritGenes(geneRng, genesOf(mLin), genesOf(fLin), t.life.genes);
          const childLin = addLineage(() => ctx.spawn(), lin, {
            mother: mLin,
            father: fLin,
            birthTick: ctx.tick + EPOCH_TICKS,
            // one draw per child, as before: a boy (1) with odds sexRatioPermille : 1000
            sex: rng.nextInt(1000 + lc.sexRatioPermille) < lc.sexRatioPermille ? 1 : 0,
            house,
            genes,
          });
          const child = ctx.spawn();
          persons.add(child, { household: hh, employed: 0 });
          vita.add(child, { lineage: childLin, lastBirthTick: NO_BIRTH_TICK });
          kin.add(child);
          const seed = drawChildMind(
            t.compiled,
            rng,
            motherMind,
            fatherMind,
            t.life.genes.childMind.personalityHeritabilityPermille,
            t.life.genes.childMind.valueDriftPermille,
          );
          minds.add(child, seed.mind);
          ctx.store(t.psyche).add(child, seed.psyche);
          const households = ctx.store(t.household);
          households.set(hh, 'members', households.get(hh, 'members') + 1);
          const houses = ctx.store(t.house);
          if (house !== 0 && houses.has(house)) {
            const hid = house as EntityId;
            const n = houses.get(hid, 'members') + 1;
            houses.set(hid, 'members', n);
            if (n > houses.get(hid, 'peakMembers')) houses.set(hid, 'peakMembers', n);
          }
          const prior = persons.get(mother, 'lastEvent');
          birthEvent = ctx.emit({
            type: 'life.birth',
            actors: [child, mother],
            causes: prior > 0 ? [prior as EventId] : [],
            payload: { twins: twins === 2, lineage: childLin },
          });
          persons.set(child, 'lastEvent', birthEvent);
          tally.set('births', tally.get('births') + 1);
        }
        const firstBirth = vita.get(mother, 'lastBirthTick') === NO_BIRTH_TICK;
        kin.set(mother, 'pregnantUntil', 0);
        kin.set(mother, 'unbornFather', 0);
        vita.set(mother, 'lastBirthTick', ctx.tick);

        // Childbirth risk for the mother (per birth, not per day).
        const age = ageYears(lin.get(mLin, 'birthTick'), ctx.tick);
        const parity = tb.parityFactor[firstBirth ? 0 : 1];
        const town = res.get(hh, 'town') as EntityId;
        const health = ctx.store(t.townHealth);
        const care = health.has(town) ? health.get(town, 'careCapacity') : 0;
        const tier = ctx.resource(t.medicine).get('techTier');
        const risk = applyEfficacy(
          scaleHazard(
            atAge(tb.childbirthPerBirth, age),
            parity,
            geneReduction(
              lin.get(mLin, 'constitution'),
              t.life.genes.effects.constitutionBirthPermille,
            ),
          ),
          efficacyAt(tb, tier, tb.keyChildbirth),
          care,
        );
        if (rng.nextRange(0, 999_999) < risk)
          killPerson(ctx, t, t, t, t.life, mother, cChildbirth, [birthEvent]);
      }

      function mindRow(p: EntityId): Record<string, number> {
        const minds = ctx.store(t.mind);
        const row: Record<string, number> = {};
        for (const k of Object.keys(t.mind.spec)) row[k] = minds.get(p, k);
        return row;
      }

      function livingPerson(l: EntityId): EntityId | 0 {
        if (l === 0) return 0;
        let found: EntityId | 0 = 0;
        vita.forEach((id, vi) => {
          if (found === 0 && vita.columns.lineage[vi] === l) found = id;
        });
        return found;
      }

      /** Live persons + archive + households + houses + towns, against the store capacity. */
      function capacityLeft(extra: number): boolean {
        const cap = col.mother.length;
        const used =
          lin.count +
          persons.count +
          ctx.store(t.household).count +
          ctx.store(t.house).count +
          towns.count +
          2;
        return (used + extra * 2) * 1000 < cap * CAP_PERMILLE;
      }
    },
  };
}

/** Fertility throttle: 1000 up to the soft cap (permille of capacity), falling linearly to 0 at twice the cap. */
export function softCapFactor(
  population: number,
  capacity: number,
  softCapPermille: number,
): number {
  if (capacity <= 0) return 1000;
  const load = Math.floor((population * 1000) / capacity);
  if (load <= softCapPermille) return 1000;
  return Math.max(0, 1000 - Math.floor(((load - softCapPermille) * 1000) / softCapPermille));
}
