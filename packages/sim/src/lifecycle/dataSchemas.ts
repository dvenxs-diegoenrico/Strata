import { z } from 'zod';

/** Fixed life stages (DESIGN §5). Data files set where each begins and what it allows; they cannot add stages. */
export const STAGE_IDS = [
  'infant',
  'child',
  'youth',
  'young',
  'prime',
  'elder',
  'twilight',
] as const;
export type StageId = (typeof STAGE_IDS)[number];
/** Heritable traits stored 0-255 on each lineage record. */
export const GENE_IDS = [
  'intelligence',
  'athleticism',
  'constitution',
  'build',
  'complexion',
  'hair',
  'eyes',
] as const;

const u8 = z.number().int().min(0).max(255);
const permille = z.number().int().min(0).max(1000);
const days = z.number().int().min(0).max(100_000);
const age = z.number().int().min(0).max(130);

const StageSchema = z.strictObject({
  id: z.enum(STAGE_IDS),
  /** First age (whole years of the 336-day calendar) of the stage. */
  startAge: age,
  /** May hold a job and enter the working census. */
  works: z.boolean(),
  /** Labour productivity of a working person at this stage (permille of an adult); must be 0 exactly when `works` is false. */
  workPermille: permille,
  /**
   * Daily food need in adult equivalents (permille of an adult ration, 1..1000). Children and the old eat less;
   * infants are mostly breastfed and need little bought grain (FAO/WHO adult-equivalent scales).
   */
  rationPermille: z.number().int().min(1).max(1000),
  /** May court and marry (still gated by marriage.minMarryAge). */
  marries: z.boolean(),
  /** May conceive (women) or father (men), scaled by the fertility curve. */
  fertile: z.boolean(),
  /** Which verb family the decision loop draws from (verbs may later filter on it). */
  verbSet: z.enum(['infant', 'child', 'adult', 'elder']),
});

export const LifecycleParamsSchema = z
  .strictObject({
    stages: z.array(StageSchema).length(STAGE_IDS.length),
    /** Pregnancy length in days (tick = hour, 24 h/day). 252 = 9 months of 28 days. */
    gestationDays: days,
    /** Chance (per mille of births) that a birth is twins. */
    twinsPermille: permille,
    /** Sex ratio at birth: boys per 1000 girls (human populations ~1050; plausible 800..1300 for data checks). */
    sexRatioPermille: z.number().int().min(800).max(1300),
    /**
     * Fecundability: chance per 28-day month (permille) that a fertile, partnered woman who is not nursing
     * conceives a pregnancy that goes to term, linearly interpolated by age (compounded to a daily chance).
     * Its fall after 30 stands for the rising share of couples who can no longer have children.
     */
    fertility: z
      .array(z.strictObject({ age, perMonthPermille: permille }))
      .min(2)
      .max(40),
    /**
     * Days after a birth before the mother can conceive again (postpartum breastfeeding amenorrhoea; 336 =
     * 12 months). The birth interval is this pause + the wait to conceive + gestation (~2.5 years at 25).
     */
    minBirthSpacingDays: days,
    /** Days a dead infant (< 2 years) pulls the mother's last-birth tick earlier, shortening her next interval. */
    breastfeedingShortenDays: days,
    marriage: z.strictObject({
      /** Earliest age (years) at which anyone may marry. */
      minMarryAge: age,
      /** Guidance for genesis and calibration: mean age at first marriage (years), women and men. */
      meanFirstMarriageWomen: age,
      meanFirstMarriageMen: age,
    }),
    courtship: z.strictObject({
      /**
       * Attraction weights (0-100 each): personality fit, shared values, proximity, wealth/status, and how
       * close the man's age lead is to the customary one (meanFirstMarriageMen - meanFirstMarriageWomen).
       */
      weights: z.strictObject({
        personalityFit: z.number().int().min(0).max(100),
        sharedValues: z.number().int().min(0).max(100),
        proximity: z.number().int().min(0).max(100),
        wealth: z.number().int().min(0).max(100),
        ageGap: z.number().int().min(0).max(100),
      }),
      /** Largest accepted age difference (years) between partners. */
      maxAgeGap: age,
      /** Baseline chance (permille) a proposal is accepted before attraction adjusts it. */
      acceptBasePermille: permille,
    }),
    estate: z.strictObject({
      rule: z.enum(['equalSplit', 'primogeniture']),
      /** Share (permille) of the estate the surviving spouse keeps before heirs divide the rest. */
      spouseSharePermille: permille,
    }),
    houseLine: z.enum(['patrilineal', 'matrilineal']),
    /** Town population per mille of capacity above which fertility is throttled (1000 = at capacity). */
    softCapPerTownPermille: z.number().int().min(100).max(5000),
    bereavement: z.strictObject({
      /** Mood lost per opinion point held of the dead, in permille (opinion 50 at 600 = 30 mood). */
      moodHitPerOpinionPermille: z.number().int().min(0).max(5000),
      /** Flat hit to the social need (0-255) of the bereaved. */
      socialHit: u8,
    }),
    provision: z.strictObject({
      /**
       * Share (permille) of each town's daily payout that is split among households by mouths (ration-weighted)
       * instead of by workers: the family's in-kind share of the harvest (land held per household, gleaning,
       * food as part of pay). The rest goes to the employed of working stages. 0 = wages only.
       */
      eaterSharePermille: permille,
    }),
    genesis: z.strictObject({
      /** Per-stage permille weights (STAGE_IDS order) for household members beyond the first two adults. */
      ageMix: z.tuple([permille, permille, permille, permille, permille, permille, permille]),
    }),
  })
  .superRefine((p, ctx) => {
    const bad = (message: string) => ctx.addIssue({ code: 'custom', message });
    p.stages.forEach((s, i) => {
      if (s.id !== STAGE_IDS[i]) bad(`stages[${i}] must be '${STAGE_IDS[i]}'`);
      if (s.works === (s.workPermille === 0))
        bad(`stages[${i}]: workPermille must be 0 exactly when works is false`);
      if (i === 0 && s.startAge !== 0) bad('first stage must start at age 0');
      const prev = p.stages[i - 1];
      if (prev && s.startAge <= prev.startAge) bad('stage start ages must be strictly ascending');
    });
    p.fertility.forEach((pt, i) => {
      const prev = p.fertility[i - 1];
      if (prev && pt.age <= prev.age) bad('fertility curve must be strictly ascending by age');
    });
    if (p.genesis.ageMix.reduce((a, b) => a + b, 0) !== 1000)
      bad('genesis.ageMix must sum to 1000');
  });
export type LifecycleParams = z.infer<typeof LifecycleParamsSchema>;

export const GeneParamsSchema = z.strictObject({
  ids: z.tuple([
    z.literal('intelligence'),
    z.literal('athleticism'),
    z.literal('constitution'),
    z.literal('build'),
    z.literal('complexion'),
    z.literal('hair'),
    z.literal('eyes'),
  ]),
  /** Founders draw each gene from a bell around mean with this spread (0-255 gene scale). */
  founder: z.strictObject({ mean: u8, spread: u8 }),
  heredity: z.strictObject({
    /** Per-parent random offset, +- this many gene points. */
    segregation: u8,
    /** Pull (permille) of the blended child gene toward the population mean. */
    regressionPermille: permille,
    /** Chance (permille) per gene of a mutation at birth. */
    mutationPermille: permille,
    /** Mutation size, +- this many gene points. */
    mutationStep: u8,
  }),
  effects: z.strictObject({
    /** Labour yield bonus (permille) at athleticism 255 relative to 128. */
    athleticismYieldPermille: permille,
    /** Labour weight lost (permille) by a worker at impairment 255, linear below that. */
    impairmentYieldPermille: permille,
    /** Accident hazard reduction (permille) at athleticism 255. */
    athleticismAccidentPermille: permille,
    /** Weight (0-20) of intelligence in the study verb score. */
    intelligenceStudyWeight: z.number().int().min(0).max(20),
    /** Illness recovery bonus (permille) at intelligence 255. */
    intelligenceRecoveryPermille: permille,
    /** Sickness onset reduction (permille) at constitution 255. */
    constitutionSicknessPermille: permille,
    /** Childbirth risk reduction (permille) at constitution 255. */
    constitutionBirthPermille: permille,
  }),
  stunting: z.strictObject({
    /** Childhood hunger level (0-255) above which expressed genes are stunted. */
    hungerAbove: u8,
    /** Largest one-time gene points lost to stunting. */
    maxPenalty: u8,
  }),
  childMind: z.strictObject({
    /** Share (permille) of a child's personality traits that follows the parents' mean; the rest is a fresh draw. */
    personalityHeritabilityPermille: permille,
    /** Share (permille) of a child's values that follows the parents' mean (household culture); the rest is a fresh draw. */
    valueDriftPermille: permille,
  }),
});
export type GeneParams = z.infer<typeof GeneParamsSchema>;

export const SurnamesSchema = z.array(z.string().min(1)).min(20).max(2000);

export interface LifecycleData {
  readonly lifecycle: LifecycleParams;
  readonly genes: GeneParams;
  readonly surnames: readonly string[];
}

/** Validates the lifecycle, gene and surname files. Pure: callers do the file I/O. */
export function parseLifecycleData(
  lifecycle: unknown,
  genes: unknown,
  surnames: unknown,
): LifecycleData {
  const names = SurnamesSchema.parse(surnames);
  if (new Set(names).size !== names.length) throw new RangeError('surnames: duplicate entry');
  return {
    lifecycle: LifecycleParamsSchema.parse(lifecycle),
    genes: GeneParamsSchema.parse(genes),
    surnames: names,
  };
}

/** Index into STAGE_IDS for an age in whole years. */
export function stageOf(ageYears: number, p: LifecycleParams): number {
  let idx = 0;
  for (let i = 1; i < p.stages.length; i++) {
    const st = p.stages[i];
    if (st !== undefined && ageYears >= st.startAge) idx = i;
    else break;
  }
  return idx;
}
