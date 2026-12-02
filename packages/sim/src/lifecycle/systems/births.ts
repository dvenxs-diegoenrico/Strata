import type { EntityId } from '../../kernel/entity/entityId';
import { idIndex } from '../../kernel/entity/entityId';
import type { EventId } from '../../kernel/events/event';
import type { System, SystemContext } from '../../kernel/pipeline/system';
import { GENE_IDS } from '../dataSchemas';
import { CAP_PERMILLE, DELIVERY_ENTITIES, belowCap, fits } from '../capacity';
import { drawChildMind } from '../childMind';
import { carryingPeople, lineageCols } from '../context';
import { DEATH_ACCESS, killPerson } from '../death';
import { NO_BIRTH_TICK } from '../genesis';
import { inheritGenes, type GeneRow } from '../genes';
import { applyEfficacy } from '../hazard';
import { houseOfChild } from '../houses';
import { familyView, type Family } from '../kinship';
import { EPOCH_TICKS, addLineage, ageYears, childrenOf } from '../lineage';
import { geneReduction, hungerFactor, scaleHazard } from '../modifiers';
import { atAge, efficacyAt } from '../tables';
import type { LineageTokens } from '../tokens';

export const BIRTH_STREAM = 'life.birth';
export const GENE_STREAM = 'life.gene';
export { CAP_PERMILLE };

/**
 * Conception and birth (spec 5.5/5.10), daily.
 * - A married, fertile, non-pregnant woman past her postpartum pause conceives with the fertility curve's
 *   chance (per month, compounded to a day), scaled down by her hunger (food security) and by town crowding
 *   above the soft cap. Conception emits `life.conceived` (caused by the marriage) and records the father's
 *   lineage (`unbornFather`), so his death before term still names him.
 * - At term (exactly `gestationDays` later): twins by data chance; each child gets a lineage record (genes
 *   inherited, house by line, reviving a house already marked extinct), a person in the mother's household
 *   and a mind blended from the parents, and a `life.birth` caused by the conception. The mother then faces
 *   the childbirth risk (age band x parity by her previous deliveries x constitution, treated by medicine and
 *   town care); each newborn faces the risk of dying at birth, far higher if the mother died. Deaths go
 *   through `killPerson` and cite the birth.
 * - Near entity capacity (CAP_PERMILLE of the world's live entities) no pregnancy starts; a due birth that
 *   would not fit is cancelled. Each blocked case is counted; one `life.capBlocked` marks the episode.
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
  const cInfant = tb.causeIndex.get('infant')!;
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
      const tally = ctx.resource(t.lifeTally);
      const col = lineageCols(ctx, t);
      const { household, hunger } = persons.columns;
      const open = belowCap(ctx, DELIVERY_ENTITIES);
      if (open && tally.get('capBlockedSince') !== 0) tally.set('capBlockedSince', 0);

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
        if (!open) {
          blocked(ctx, t, id);
          return;
        }
        conceive(id, spouse as EntityId);
      });

      let fam: Family | undefined;
      for (const mother of due) deliver(mother);

      function conceive(mother: EntityId, husband: EntityId): void {
        const father = vita.get(husband, 'lineage');
        const dueTick = ctx.tick + gestation;
        const wed = kin.get(mother, 'marriage');
        const prior = persons.get(mother, 'lastEvent');
        const cause = wed > 0 ? wed : prior;
        const ev = ctx.emit({
          type: 'life.conceived',
          actors: [mother, husband],
          causes: cause > 0 ? [cause as EventId] : [],
          payload: { dueTick, fatherLineage: father },
        });
        kin.set(mother, 'pregnantUntil', dueTick);
        kin.set(mother, 'unbornFather', father);
        kin.set(mother, 'conceived', ev);
      }

      function deliver(mother: EntityId): void {
        if (!fits(ctx, DELIVERY_ENTITIES)) {
          endPregnancy(mother);
          blocked(ctx, t, mother);
          return;
        }
        const geneRng = ctx.rng(GENE_STREAM);
        const mLin = vita.get(mother, 'lineage') as EntityId;
        const fLin = kin.get(mother, 'unbornFather') as EntityId;
        const conceived = kin.get(mother, 'conceived') as EventId;
        const genesOf = (l: EntityId): GeneRow => {
          const row = {} as Record<(typeof GENE_IDS)[number], number>;
          for (const g of GENE_IDS)
            row[g] = l !== 0 && lin.has(l) ? lin.get(l, g) : t.life.genes.founder.mean;
          return row;
        };
        const parity = tb.parityFactor[parityIndex(previousDeliveries(mLin))];
        const twins = rng.nextRange(0, 999) < lc.twinsPermille ? 2 : 1;
        const hh = persons.get(mother, 'household') as EntityId;
        const house = houseOfChild(lin, mLin, fLin, lc.houseLine);
        const minds = ctx.store(t.mind);
        const motherMind = mindRow(mother);
        fam ??= familyView(ctx, t, t, lc, ctx.tick, 0 as EntityId);
        const father = fLin === 0 ? 0 : fam.person(fLin);
        const fatherMind = father === 0 ? motherMind : mindRow(father);
        const born: { child: EntityId; birth: EventId }[] = [];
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
          joinHouse(house);
          const prior = persons.get(mother, 'lastEvent');
          const cause = conceived > 0 ? conceived : (prior as EventId);
          const birth = ctx.emit({
            type: 'life.birth',
            actors: [child, mother],
            causes: cause > 0 ? [cause] : [],
            payload: { twins: twins === 2, lineage: childLin },
          });
          persons.set(child, 'lastEvent', birth);
          tally.set('births', tally.get('births') + 1);
          born.push({ child, birth });
        }
        endPregnancy(mother);
        vita.set(mother, 'lastBirthTick', ctx.tick);

        // Childbirth risk for the mother (per delivery, not per day), then each newborn's risk at birth.
        const age = ageYears(lin.get(mLin, 'birthTick'), ctx.tick);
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
        const last = born[born.length - 1]!.birth;
        const motherDied =
          rng.nextRange(0, 999_999) < risk
            ? killPerson(ctx, t, t, t, t.life, mother, cChildbirth, [last])
            : (0 as EventId);
        const infantRisk = applyEfficacy(
          motherDied > 0 ? tb.infantMotherLost : tb.infantPerBirth,
          efficacyAt(tb, tier, tb.keyInfant),
          care,
        );
        for (const b of born) {
          // one draw per newborn whatever happens, so the stream position does not depend on outcomes
          const dies = rng.nextRange(0, 999_999) < infantRisk;
          if (dies && persons.has(b.child))
            killPerson(
              ctx,
              t,
              t,
              t,
              t.life,
              b.child,
              cInfant,
              motherDied > 0 ? [b.birth, motherDied] : [b.birth],
            );
        }
      }

      function endPregnancy(mother: EntityId): void {
        kin.set(mother, 'pregnantUntil', 0);
        kin.set(mother, 'unbornFather', 0);
        kin.set(mother, 'conceived', 0);
      }

      /** A living member joins the house: counts, peak, and an extinct house comes back to life. */
      function joinHouse(house: number): void {
        const houses = ctx.store(t.house);
        if (house === 0 || !houses.has(house)) return;
        const hid = house as EntityId;
        const n = houses.get(hid, 'members') + 1;
        houses.set(hid, 'members', n);
        if (n > houses.get(hid, 'peakMembers')) houses.set(hid, 'peakMembers', n);
        if (houses.get(hid, 'status') !== 0) {
          houses.set(hid, 'status', 0);
          houses.set(hid, 'extinctTick', 0);
        }
      }

      /** Earlier deliveries of a mother: distinct birth ticks among her children in the archive. */
      function previousDeliveries(mLin: EntityId): number {
        const ticks = new Set<number>();
        for (const c of childrenOf(lin, mLin)) {
          if (lin.get(c, 'mother') === mLin) ticks.add(lin.get(c, 'birthTick'));
        }
        return ticks.size;
      }

      function mindRow(p: EntityId): Record<string, number> {
        const minds = ctx.store(t.mind);
        const row: Record<string, number> = {};
        for (const k of Object.keys(t.mind.spec)) row[k] = minds.get(p, k);
        return row;
      }
    },
  };
}

/** Parity factor index: first delivery, second to third, fourth and later. */
export const parityIndex = (previous: number): 0 | 1 | 2 =>
  previous === 0 ? 0 : previous <= 2 ? 1 : 2;

/** Counts a birth stopped by the entity cap; the first of an episode emits `life.capBlocked`. */
function blocked(ctx: SystemContext, t: LineageTokens, mother: EntityId): void {
  const tally = ctx.resource(t.lifeTally);
  tally.set('capBlocked', tally.get('capBlocked') + 1);
  if (tally.get('capBlockedSince') !== 0) return;
  // stored as tick + 1 so that 0 keeps meaning "not blocked" at tick 0
  tally.set('capBlockedSince', ctx.tick + 1);
  const { alive, capacity } = ctx.entityCount();
  ctx.emit({
    type: 'life.capBlocked',
    actors: [mother],
    payload: { capPermille: CAP_PERMILLE, alive, capacity },
  });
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
