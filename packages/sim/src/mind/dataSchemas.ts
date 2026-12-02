import { z } from 'zod';
import { STAGE_IDS } from '../lifecycle/dataSchemas';

/** Fixed vocabularies (DESIGN §4.2). Data files may only weight these; they cannot invent new axes. */
export const NEED_IDS = ['hunger', 'energy', 'social', 'comfort', 'meaning'] as const;
/** Needs the mind owns (hunger lives on the person and is read-only here). */
export const OWN_NEED_IDS = ['energy', 'social', 'comfort', 'meaning'] as const;
export const VALUE_IDS = [
  'wealth',
  'status',
  'family',
  'faith',
  'freedom',
  'order',
  'fairness',
  'loyalty',
  'knowledge',
  'pleasure',
] as const;
export const TRAIT_IDS = [
  'openness',
  'conscientiousness',
  'extraversion',
  'agreeableness',
  'neuroticism',
  'riskAppetite',
  'timePreference',
] as const;
export const MAX_QUIRKS = 3;
export const MAX_CANDIDATES_CAP = 20;

const ID = /^[a-z][a-z0-9_]*$/;
const u8 = z.number().int().min(0).max(255);
const weight = z.number().int().min(-20).max(20);
const weights = <T extends readonly string[]>(ids: T) =>
  z.partialRecord(z.enum(ids as unknown as [string, ...string[]]), weight);

export const MindParamsSchema = z.strictObject({
  needs: z.strictObject({
    energy: z.strictObject({ decayPerDay: u8, start: u8 }),
    social: z.strictObject({ decayPerDay: u8, start: u8 }),
    comfort: z.strictObject({ decayPerDay: u8, start: u8 }),
    meaning: z.strictObject({ decayPerDay: u8, start: u8 }),
  }),
  /** A need becomes a decision key (and its verbs candidates) when its level drops below this. */
  urgentBelow: u8,
  scoring: z.strictObject({
    maxCandidates: z.number().int().min(1).max(MAX_CANDIDATES_CAP),
    noise: z.number().int().min(0).max(100),
    habit: z.number().int().min(0).max(100),
    hungerScale: z.number().int().min(1).max(10),
    needDivisor: z.number().int().min(1).max(255),
    valueDivisor: z.number().int().min(1).max(100),
    traitDivisor: z.number().int().min(1).max(100),
    riskDivisor: z.number().int().min(1).max(100),
  }),
  genesis: z.strictObject({
    /** Cumulative per-mille thresholds for 0, 1, 2 quirks; anything above gets 3. */
    quirkCountCumulativePermille: z.tuple([
      z.number().int().min(0).max(1000),
      z.number().int().min(0).max(1000),
      z.number().int().min(0).max(1000),
    ]),
  }),
  opinion: z.strictObject({
    friendAt: z.number().int().min(1).max(100),
    rivalAt: z.number().int().min(-100).max(-1),
    fadePerWeek: z.number().int().min(0).max(20),
    agreeableDivisor: z.number().int().min(1).max(100),
    /** Chance (per mille) that a bond/gift goes to someone already known rather than a random neighbour. */
    acquaintancePermille: z.number().int().min(0).max(1000),
  }),
});
export type MindParams = z.infer<typeof MindParamsSchema>;

const KEY_RE = /^(need:(hunger|energy|social|comfort|meaning)|place:town|role:villager)$/;

export const VerbSchema = z.strictObject({
  id: z.string().regex(ID),
  name: z.string().min(1),
  /** plain: needs only. bond: also moves opinions with a neighbour. gift: bond plus coins. purchase: pays the town. */
  kind: z.enum(['plain', 'bond', 'gift', 'purchase']),
  /** Whether the week this verb fills counts as employed (feeds production and wages). */
  works: z.boolean(),
  /** Life stages that may choose this verb (lineage world only; absent = every stage). */
  stages: z.array(z.enum(STAGE_IDS)).min(1).optional(),
  /** Index keys: the contexts that make this verb possible (DESIGN §15.9). */
  keys: z.array(z.string().regex(KEY_RE)).min(1),
  utility: z.strictObject({
    needs: weights(NEED_IDS),
    values: weights(VALUE_IDS),
    traits: weights(TRAIT_IDS),
    risk: z.number().int().min(0).max(20),
    /** Standing inclination (duty, habit of life) added to every score regardless of mood. */
    base: z.number().int().min(-100).max(100),
    /** Pull of this verb on a low mood (DESIGN §4.5): scaled by (255 - mood), so unhappy people lean toward it. */
    mood: z.number().int().min(-20).max(20).default(0),
  }),
  effects: z.strictObject({
    needs: z.partialRecord(z.enum(OWN_NEED_IDS), z.number().int().min(-255).max(255)),
    opinion: z.number().int().min(-100).max(100).optional(),
    coinsPercent: z.number().int().min(1).max(100).optional(),
    reserve: z.number().int().nonnegative().optional(),
  }),
});
export type Verb = z.infer<typeof VerbSchema>;

export const QuirkSchema = z.strictObject({
  id: z.string().regex(ID),
  name: z.string().min(1),
  bias: z.record(z.string().regex(ID), z.number().int().min(-50).max(50)),
  blindSpot: z.boolean().optional(),
});
export type Quirk = z.infer<typeof QuirkSchema>;

export interface MindData {
  readonly params: MindParams;
  readonly verbs: readonly Verb[];
  readonly quirks: readonly Quirk[];
}

/** Validates the three people files and their cross references. Pure: callers do the file I/O. */
export function parseMindData(
  paramsJson: unknown,
  verbsJson: unknown,
  quirksJson: unknown,
): MindData {
  const params = MindParamsSchema.parse(paramsJson);
  const verbs = z.array(VerbSchema).min(1).max(250).parse(verbsJson);
  const quirks = z.array(QuirkSchema).min(1).max(250).parse(quirksJson);

  const verbIds = new Set<string>();
  for (const v of verbs) {
    if (verbIds.has(v.id)) throw new RangeError(`verbs: duplicate id '${v.id}'`);
    verbIds.add(v.id);
    const needsMoney = v.kind === 'gift' || v.kind === 'purchase';
    if (needsMoney && v.effects.coinsPercent === undefined)
      throw new RangeError(`verb '${v.id}': kind '${v.kind}' needs effects.coinsPercent`);
    if (!needsMoney && v.effects.coinsPercent !== undefined)
      throw new RangeError(`verb '${v.id}': coinsPercent only applies to gift/purchase verbs`);
    if ((v.kind === 'bond' || v.kind === 'gift') && v.effects.opinion === undefined)
      throw new RangeError(`verb '${v.id}': kind '${v.kind}' needs effects.opinion`);
  }
  const quirkIds = new Set<string>();
  for (const q of quirks) {
    if (quirkIds.has(q.id)) throw new RangeError(`quirks: duplicate id '${q.id}'`);
    quirkIds.add(q.id);
    for (const k of Object.keys(q.bias).sort((a, b) => (a < b ? -1 : 1)))
      if (!verbIds.has(k)) throw new RangeError(`quirk '${q.id}' biases unknown verb '${k}'`);
  }
  const cum = params.genesis.quirkCountCumulativePermille;
  if (!(cum[0] <= cum[1] && cum[1] <= cum[2]))
    throw new RangeError('genesis.quirkCountCumulativePermille must be non-decreasing');
  if (params.opinion.fadePerWeek > params.opinion.friendAt)
    throw new RangeError('opinion.fadePerWeek must stay below friendAt');
  return { params, verbs, quirks };
}
