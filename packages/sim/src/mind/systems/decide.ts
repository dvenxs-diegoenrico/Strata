import { idIndex } from '../../kernel/entity/entityId';
import type { EntityId } from '../../kernel/entity/entityId';
import type { EventId } from '../../kernel/events/event';
import { isAgentDay } from '../../kernel/clock/calendar';
import { ledgerOf, ledgerResource, walletStore } from '../../kernel/ledger/ledger';
import type { AccessToken, System, SystemContext } from '../../kernel/pipeline/system';
import type { WorldTokens } from '../../world/schema';
import { KIND_BOND, KIND_GIFT, KIND_PURCHASE } from '../compiled';
import type { CompiledMind } from '../compiled';
import { OWN_NEED_IDS, TRAIT_IDS, VALUE_IDS } from '../dataSchemas';
import { adjustOpinion, listOpinions } from '../opinions';
import type { MindTokens } from '../schema';
import { gatherCandidates } from '../verbIndex';
import { chooseVerb, newAgentView } from '../utility';

export const DECIDE_STREAM = 'mind.decide';

/**
 * Optional life-stage gate (lineage world): `stageBit(ctx, person)` is the bit of the person's stage, and a verb
 * is a candidate only if its `stageMask` has that bit. Without a gate every verb is open to everyone (M4).
 */
export interface DecideGate {
  readonly reads: readonly AccessToken[];
  /** Stage bits whose people may work: a person of any other stage is never `employed`, whatever verb they chose. */
  readonly workStages: number;
  stageBit(ctx: SystemContext, person: EntityId): number;
}

/**
 * Staggered utility AI (DESIGN §4.6, §15.9): each person owns a dayOffset and decides once a week, when their
 * day comes round. Candidates come from the verb index (never more than `maxCandidates`), are scored on the
 * person's needs, values and traits, and the winner's effects are applied: needs, employment for the week,
 * opinions, and ledger-checked coin transfers. Runs before the census so the week's employment feeds production.
 */
export function decideSystem(
  c: CompiledMind,
  t: WorldTokens & MindTokens,
  gate?: DecideGate,
): System {
  const p = c.data.params;
  const ownLevels = OWN_NEED_IDS.length;
  const traitIdx = (id: (typeof TRAIT_IDS)[number]): number => TRAIT_IDS.indexOf(id);
  const agreeable = traitIdx('agreeableness');
  const choseKeys = c.verbIds.map((id) => `chose_${id}`);
  return {
    name: 'mind.decide',
    cadence: 'day',
    reads: [t.mind, t.residence, ...(gate?.reads ?? [])],
    writes: [t.psyche, t.person, t.tally, walletStore, ledgerResource],
    streams: [DECIDE_STREAM],
    run(ctx) {
      const minds = ctx.store(t.mind);
      const psyche = ctx.store(t.psyche);
      const persons = ctx.store(t.person);
      const tally = ctx.resource(t.tally);
      const rng = ctx.rng(DECIDE_STREAM);
      const ledger = ledgerOf(ctx);
      const { household, hunger, employed } = persons.columns;
      const { town: home } = ctx.store(t.residence).columns;
      const mc = minds.columns;
      const pc = psyche.columns;
      const a = newAgentView();
      // Column handles resolved once per run, not per agent (template-string lookups were a hot spot).
      const needCols = OWN_NEED_IDS.map((id) => pc[id] as Uint8Array);
      const valueCols = VALUE_IDS.map((id) => mc[`v_${id}`]!);
      const traitCols = TRAIT_IDS.map((id) => mc[id]!);
      const quirkCols = [mc.quirk0!, mc.quirk1!, mc.quirk2!];
      const dayOffset = mc.dayOffset!;
      const lastVerbCol = pc.lastVerb!;
      const moodCol = pc.mood!;
      const keyUrg = new Int32Array(1 + ownLevels);
      const cands = new Uint16Array(p.scoring.maxCandidates);
      const seen = new Uint8Array(c.verbCount);
      let byTown: Map<number, number[]> | undefined;
      const townOf = (i: number): number => idIndex(home[idIndex(household[i]!)]!);
      const townList = (): Map<number, number[]> => {
        if (byTown === undefined) {
          const m = new Map<number, number[]>();
          psyche.forEachIndex((i) => {
            const ti = townOf(i);
            const list = m.get(ti);
            if (list === undefined) m.set(ti, [i]);
            else list.push(i);
          });
          byTown = m;
        }
        return byTown;
      };

      /** Someone already known (with chance `acquaintancePermille`), else a random neighbour; -1 if alone. */
      const pickTarget = (i: number): number => {
        if (rng.nextRange(0, 999) < p.opinion.acquaintancePermille) {
          const known = listOpinions(pc, i).filter((o) => psyche.has(o.who));
          if (known.length > 0) return idIndex(known[rng.nextInt(known.length)]!.who);
        }
        return pickNeighbour(i, townList().get(townOf(i)), rng);
      };

      minds.forEachIndex((i) => {
        if (!isAgentDay(ctx.tick, dayOffset[i]!)) return;
        // --- build the agent view (reused buffers)
        a.urgency[0] = Math.min(255, hunger[i]! * p.scoring.hungerScale);
        keyUrg[0] = hunger[i]! > 0 ? Math.max(1, a.urgency[0]) : 0;
        for (let k = 0; k < ownLevels; k++) {
          const level = needCols[k]![i]!;
          a.urgency[k + 1] = 255 - level;
          keyUrg[k + 1] = level < p.urgentBelow ? 255 - level : 0;
        }
        for (let k = 0; k < valueCols.length; k++) a.values[k] = valueCols[k]![i]!;
        for (let k = 0; k < traitCols.length; k++) a.traits[k] = traitCols[k]![i]!;
        for (let q = 0; q < 3; q++) a.quirks[q] = quirkCols[q]![i]! - 1;
        a.lastVerb = lastVerbCol[i]! - 1;
        a.mood = moodCol[i]!;

        let n = gatherCandidates(c, keyUrg, p.scoring.maxCandidates, cands, seen);
        let mayWork = true;
        if (gate !== undefined) {
          const bit = gate.stageBit(ctx, psyche.idAt(i));
          mayWork = (gate.workStages & bit) !== 0;
          let kept = 0;
          for (let j = 0; j < n; j++)
            if ((c.stageMask[cands[j]!]! & bit) !== 0) cands[kept++] = cands[j]!;
          n = kept;
          if (n === 0) return;
        }
        if (n > tally.get('candidatesMax')) tally.set('candidatesMax', n);
        const v = chooseVerb(c, a, cands, n, rng);
        tally.set('decisions', tally.get('decisions') + 1);
        const chose = choseKeys[v]!;
        tally.set(chose, tally.get(chose) + 1);
        lastVerbCol[i] = v + 1;
        employed[i] = mayWork ? c.works[v]! : 0;

        const hh = household[i]! as EntityId;
        const kind = c.kind[v]!;
        let paid = true;
        if (kind === KIND_PURCHASE || kind === KIND_GIFT) {
          const pct = c.coinsPercent[v]!;
          const balance = ledger.balance(hh);
          const amount = Math.min(
            Math.floor((balance * pct) / 100),
            Math.max(0, balance - c.reserve[v]!),
          );
          paid = amount > 0;
          if (!paid) tally.set('refused', tally.get('refused') + 1);
          else if (kind === KIND_PURCHASE) {
            ledger.post(hh, home[idIndex(hh)]! as EntityId, amount);
          } else {
            const target = pickTarget(i);
            if (target < 0) paid = false;
            else {
              const to = household[target]! as EntityId;
              if (to !== hh) ledger.post(hh, to, amount);
              tally.set('gifts', tally.get('gifts') + 1);
              tally.set('giftCoins', tally.get('giftCoins') + (to !== hh ? amount : 0));
              const g = ctx.emit({
                type: 'mind.gift',
                actors: [psyche.idAt(i), psyche.idAt(target)],
                payload: { amount: to !== hh ? amount : 0 },
                label: 'a neighbour helped',
              });
              bond(ctx, i, target, c.opinion[v]!, g);
            }
          }
        } else if (kind === KIND_BOND) {
          const target = pickTarget(i);
          if (target >= 0) {
            const lift =
              c.opinion[v]! > 0
                ? Math.trunc((a.traits[agreeable]! - 50) / p.opinion.agreeableDivisor)
                : 0;
            bond(ctx, i, target, c.opinion[v]! + lift, 0);
          }
        }
        if (paid) {
          for (let k = 0; k < ownLevels; k++) {
            const col = needCols[k]!;
            col[i] = Math.max(0, Math.min(255, col[i]! + c.needDelta[v * ownLevels + k]!));
          }
        }
      });

      /** Both people feel `delta` about each other; crossing the friend/rival line is an event. */
      function bond(cx: SystemContext, i: number, j: number, delta: number, cause: number): void {
        for (const [from, to] of [
          [i, j],
          [j, i],
        ] as const) {
          const [before, after] = adjustOpinion(pc, from, psyche.idAt(to), delta);
          const crossedUp = before < p.opinion.friendAt && after >= p.opinion.friendAt;
          const crossedDown = before > p.opinion.rivalAt && after <= p.opinion.rivalAt;
          if (!crossedUp && !crossedDown) continue;
          const key = crossedUp ? 'friendships' : 'rivalries';
          tally.set(key, tally.get(key) + 1);
          cx.emit({
            type: crossedUp ? 'mind.friendship' : 'mind.rivalry',
            actors: [psyche.idAt(from), psyche.idAt(to)],
            causes: cause > 0 ? [cause as EventId] : [],
            payload: { opinion: after },
            label: crossedUp ? 'became friends' : 'became rivals',
          });
        }
      }
    },
  };
}

/** A random other person of the same town (stable: the list is ascending by index), or -1 if alone. */
function pickNeighbour(
  self: number,
  list: readonly number[] | undefined,
  rng: { nextInt(n: number): number },
): number {
  if (list === undefined || list.length < 2) return -1;
  const r = rng.nextInt(list.length - 1);
  const cand = list[r]!;
  return cand === self ? list[list.length - 1]! : cand;
}
