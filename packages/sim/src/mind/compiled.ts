import { STAGE_IDS } from '../lifecycle/dataSchemas';
import { NEED_IDS, OWN_NEED_IDS, TRAIT_IDS, VALUE_IDS } from './dataSchemas';
import type { MindData } from './dataSchemas';

export const KIND_PLAIN = 0;
export const KIND_BOND = 1;
export const KIND_GIFT = 2;
export const KIND_PURCHASE = 3;

/**
 * Data compiled to dense typed arrays at load time so decisions never walk objects (DESIGN §15.9).
 * Layout: `needW[v * 5 + k]` follows NEED_IDS, `valueW[v * 10 + k]` VALUE_IDS, `traitW[v * 7 + k]` TRAIT_IDS,
 * `needDelta[v * 4 + k]` OWN_NEED_IDS, `quirkBias[q * verbCount + v]`.
 */
export interface CompiledMind {
  readonly data: MindData;
  readonly verbCount: number;
  readonly verbIds: readonly string[];
  readonly needW: Int16Array;
  readonly valueW: Int16Array;
  readonly traitW: Int16Array;
  readonly needDelta: Int16Array;
  readonly risk: Int16Array;
  readonly base: Int16Array;
  readonly moodW: Int16Array;
  readonly kind: Uint8Array;
  readonly works: Uint8Array;
  /** Bit k set = life stage k (STAGE_IDS order) may choose the verb; 127 = all. */
  readonly stageMask: Uint8Array;
  readonly opinion: Int16Array;
  readonly coinsPercent: Int16Array;
  readonly reserve: Float64Array;
  readonly quirkCount: number;
  readonly quirkBias: Int16Array;
  readonly blindSpot: Uint8Array;
  /** key -> verb indices in catalog order. Keys not present have no verbs. */
  readonly index: ReadonlyMap<string, Uint16Array>;
}

/** Every life stage: the stage mask of a verb with no `stages` filter. */
export const ALL_STAGES = (1 << STAGE_IDS.length) - 1;
const stageBits = (stages: readonly string[]): number =>
  stages.reduce((m, id) => m | (1 << STAGE_IDS.indexOf(id as (typeof STAGE_IDS)[number])), 0);
const KINDS = { plain: KIND_PLAIN, bond: KIND_BOND, gift: KIND_GIFT, purchase: KIND_PURCHASE };

export function compileMind(data: MindData): CompiledMind {
  const n = data.verbs.length;
  const needW = new Int16Array(n * NEED_IDS.length);
  const valueW = new Int16Array(n * VALUE_IDS.length);
  const traitW = new Int16Array(n * TRAIT_IDS.length);
  const needDelta = new Int16Array(n * OWN_NEED_IDS.length);
  const risk = new Int16Array(n);
  const base = new Int16Array(n);
  const moodW = new Int16Array(n);
  const kind = new Uint8Array(n);
  const works = new Uint8Array(n);
  const stageMask = new Uint8Array(n);
  const opinion = new Int16Array(n);
  const coinsPercent = new Int16Array(n);
  const reserve = new Float64Array(n);
  const verbIds = data.verbs.map((v) => v.id);
  const lists = new Map<string, number[]>();

  data.verbs.forEach((v, vi) => {
    NEED_IDS.forEach((id, k) => (needW[vi * NEED_IDS.length + k] = v.utility.needs[id] ?? 0));
    VALUE_IDS.forEach((id, k) => (valueW[vi * VALUE_IDS.length + k] = v.utility.values[id] ?? 0));
    TRAIT_IDS.forEach((id, k) => (traitW[vi * TRAIT_IDS.length + k] = v.utility.traits[id] ?? 0));
    OWN_NEED_IDS.forEach(
      (id, k) => (needDelta[vi * OWN_NEED_IDS.length + k] = v.effects.needs[id] ?? 0),
    );
    risk[vi] = v.utility.risk;
    base[vi] = v.utility.base;
    moodW[vi] = v.utility.mood;
    kind[vi] = KINDS[v.kind];
    works[vi] = v.works ? 1 : 0;
    stageMask[vi] = v.stages === undefined ? ALL_STAGES : stageBits(v.stages);
    opinion[vi] = v.effects.opinion ?? 0;
    coinsPercent[vi] = v.effects.coinsPercent ?? 0;
    reserve[vi] = v.effects.reserve ?? 0;
    for (const key of v.keys) {
      const list = lists.get(key);
      if (list === undefined) lists.set(key, [vi]);
      else if (!list.includes(vi)) list.push(vi);
    }
  });

  const quirkBias = new Int16Array(data.quirks.length * n);
  const blindSpot = new Uint8Array(data.quirks.length);
  data.quirks.forEach((q, qi) => {
    blindSpot[qi] = q.blindSpot === true ? 1 : 0;
    verbIds.forEach((id, vi) => (quirkBias[qi * n + vi] = q.bias[id] ?? 0));
  });

  const index = new Map<string, Uint16Array>();
  for (const [key, list] of lists) index.set(key, Uint16Array.from(list));
  return {
    data,
    verbCount: n,
    verbIds,
    needW,
    valueW,
    traitW,
    needDelta,
    risk,
    base,
    moodW,
    kind,
    works,
    stageMask,
    opinion,
    coinsPercent,
    reserve,
    quirkCount: data.quirks.length,
    quirkBias,
    blindSpot,
    index,
  };
}
