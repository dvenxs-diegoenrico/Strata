import { z } from 'zod';
import { MedicineSchema, type MedicineData } from './medicineData';

export const CAUSE_KINDS = ['age', 'hazard', 'condition', 'famine', 'childbirth'] as const;
/** Cause ids the mortality pipeline needs; data may relabel them but not drop them. */
export const REQUIRED_CAUSES = [
  'old_age',
  'famine',
  'infant',
  'childbirth',
  'accident',
  'sickness',
] as const;
/** Causes whose yearly hazard is a banded table by age. */
const BANDED_CAUSES = ['old_age', 'infant', 'accident'] as const;
/** Exclusive upper end of the last age band (ages are whole years, max 130). */
const AGE_END = 131;

const permille = z.number().int().min(0).max(1000);
/** Multiplier in permille where 1000 means x1. */
const factor = z.number().int().min(0).max(10_000);
const age = z.number().int().min(0).max(AGE_END);
const u8 = z.number().int().min(0).max(255);
const stage7 = <T extends z.ZodType>(t: T) => z.tuple([t, t, t, t, t, t, t]);

const CauseSchema = z.strictObject({
  id: z.string().min(1),
  label: z.string().min(1),
  kind: z.enum(CAUSE_KINDS),
});

const HazardBandSchema = z.strictObject({
  cause: z.string().min(1),
  /** Whole years of age, inclusive start and exclusive end. */
  fromAge: age,
  toAge: age,
  /** Chance of dying of this cause per year, permille (converted to per-day with a fixed-point carry). */
  perYearPermille: permille,
});

const IllnessSchema = z.strictObject({
  id: z.string().min(1),
  label: z.string().min(1),
  /** Relative onset weight per season (spring, summer, autumn, winter); sums to 4000 so the yearly rate is unchanged. */
  seasonWeights: z.tuple([factor, factor, factor, factor]),
  /** Chance of falling ill per year, permille, per life stage (STAGE_IDS order). */
  onsetPerYearPermille: stage7(permille),
  /** Severity (0-1000) gained per day of illness. */
  severityStep: permille,
  /** Chance per day of recovering, permille, before care and genes. */
  recoverPermille: permille,
  /** Chance per day of dying at severity 1000, permille; scaled by severity/1000 and reduced by care. */
  killPermille: permille,
  /** A sick person with canWork false drops out of the working census. */
  canWork: z.boolean(),
  /** Key into medicine.efficacyKeys: which tier efficacy acts on this illness. */
  causeEfficacyKey: z.string().min(1),
});

export const MortalitySchema = z
  .strictObject({
    causes: z.array(CauseSchema).min(REQUIRED_CAUSES.length),
    /** Banded yearly hazards for old_age, infant and accident. Per cause: contiguous, ascending, 0..131. */
    bands: z.array(HazardBandSchema).min(3),
    childbirth: z.strictObject({
      /** Risk of the mother dying per birth, permille, by her age. Contiguous, 0..131. */
      ageBands: z
        .array(z.strictObject({ fromAge: age, toAge: age, perBirthPermille: permille }))
        .min(1),
      /** Risk multiplier (1000 = x1) for first birth, second to third, fourth and later. */
      parityFactorPermille: z.tuple([factor, factor, factor]),
      /**
       * Risk that a newborn dies at birth (perinatal/early neonatal loss), permille per child, before medicine.
       * Part of infant mortality: the `infant` hazard band for age 0 covers the rest of the first year.
       */
      infantPerBirthPermille: permille,
      /** The same risk when the mother dies in childbirth (no one to nurse the child), permille. */
      infantMotherLostPermille: permille,
    }),
    illnesses: z.array(IllnessSchema).min(1),
    modifiers: z.strictObject({
      /** Accident hazard multiplier (1000 = x1) in a week the person's verb is work. */
      workWeekFactorPermille: factor,
      hunger: z.strictObject({
        /** Infant hazard multiplier at household hunger 255 (linear from `above`). */
        infantScalePermille: factor,
        /** Sickness onset multiplier at hunger 255 (linear from `above`). */
        sicknessScalePermille: factor,
        /** Hunger level (0-255) below which there is no penalty. */
        above: u8,
        /**
         * Daily hunger gain multiplier (1000 = x1) per life stage when a person goes unfed: the very young and
         * very old starve first. Keyed by stage id; every stage is required. (The fields above are HAZARD
         * modifiers used by the infant-mortality and sickness systems, not by the daily hunger system.)
         */
        stageScalePermille: z.strictObject({
          infant: factor,
          child: factor,
          youth: factor,
          young: factor,
          prime: factor,
          elder: factor,
          twilight: factor,
        }),
      }),
      crowding: z.strictObject({
        /** Town population / capacity (permille) above which sickness rises. */
        abovePermille: factor,
        /** Sickness onset multiplier at twice that crowding. */
        sicknessScalePermille: factor,
      }),
      wealth: z.strictObject({
        /** Sickness onset reduction at the top of the wealth ranking. */
        sicknessReductionPermille: permille,
        /** Infant hazard reduction at the top of the wealth ranking. */
        infantReductionPermille: permille,
      }),
      /** Stress raises sickness onset: bereavement and misery lower mood (psyche), low mood raises onset. */
      stress: z.strictObject({
        /** Mood (0-255) at or above which there is no penalty. */
        belowMood: u8,
        /** Onset multiplier gained per mood point below `belowMood`, permille. */
        perMoodPermille: permille,
        /** Cap on the extra multiplier, permille (1000 = onset doubles). */
        maxPermille: factor,
      }),
      constitution: z.strictObject({
        /** Kill-chance reduction at constitution 255 (symmetrically worse at 0). */
        survivalBonusPermille: permille,
        /** Old-age band shift in years at constitution 255 (earlier at 0). */
        longevityShiftYears: z.number().int().min(0).max(20),
      }),
    }),
    /** Illness progression constants. */
    conditions: z.strictObject({
      /** Permille per step of the u8 `condition.severity` column; at least 4 so severity 1000 fits in 255. */
      severityUnit: z.number().int().min(4).max(100),
      /** Severity (permille) from which a recovery counts as a severe illness (may leave an impairment). */
      severeAtPermille: permille,
      /** One lasting impairment adds this much to the u8 `vita.impairment` score. */
      impairmentLevel: z.number().int().min(1).max(255),
    }),
    /** Chance (permille) a survivor of an accident or severe illness keeps a lasting impairment. */
    impairmentChancePermille: z.strictObject({ accident: permille, severeIllness: permille }),
  })
  .superRefine((m, ctx) => {
    const bad = (message: string) => ctx.addIssue({ code: 'custom', message });
    const ids = m.causes.map((c) => c.id);
    if (new Set(ids).size !== ids.length) bad('causes: duplicate id');
    for (const id of REQUIRED_CAUSES) if (!ids.includes(id)) bad(`causes: missing '${id}'`);
    const contiguous = (what: string, rows: readonly { fromAge: number; toAge: number }[]) => {
      let at = 0;
      for (const r of rows) {
        if (r.fromAge !== at || r.toAge <= r.fromAge) {
          bad(`${what}: age bands must be contiguous, ascending and cover 0..${AGE_END}`);
          return;
        }
        at = r.toAge;
      }
      if (at !== AGE_END) bad(`${what}: age bands must be contiguous and cover 0..${AGE_END}`);
    };
    for (const b of m.bands)
      if (!(BANDED_CAUSES as readonly string[]).includes(b.cause))
        bad(`bands: '${b.cause}' is not a banded cause`);
    for (const cause of BANDED_CAUSES) {
      const rows = m.bands.filter((b) => b.cause === cause);
      if (rows.length === 0) bad(`bands: no bands for '${cause}'`);
      else contiguous(`bands(${cause})`, rows);
    }
    contiguous('childbirth.ageBands', m.childbirth.ageBands);
    const seen = new Set<string>();
    for (const il of m.illnesses) {
      if (seen.has(il.id)) bad(`illnesses: duplicate id '${il.id}'`);
      seen.add(il.id);
      if (il.seasonWeights.reduce((a, b) => a + b, 0) !== 4000)
        bad(`illnesses(${il.id}): seasonWeights must sum to 4000`);
    }
  });
export type MortalityData = z.infer<typeof MortalitySchema>;

/** Validates the mortality and medicine files and the keys that join them. Pure: callers do the file I/O. */
export function parseMortalityData(
  mortality: unknown,
  medicine: unknown,
): { mortality: MortalityData; medicine: MedicineData } {
  const m = MortalitySchema.parse(mortality);
  const d = MedicineSchema.parse(medicine);
  for (const il of m.illnesses)
    if (!d.efficacyKeys.includes(il.causeEfficacyKey))
      throw new RangeError(
        `illness '${il.id}': causeEfficacyKey '${il.causeEfficacyKey}' is not a declared efficacy key`,
      );
  const illnessIds = new Set(m.illnesses.map((il) => il.id));
  for (const key of ['childbirth', 'accident', 'infant'])
    if (!d.efficacyKeys.includes(key))
      throw new RangeError(`medicine: missing required efficacy key '${key}'`);
  for (const key of d.efficacyKeys)
    if (!illnessIds.has(key) && !(REQUIRED_CAUSES as readonly string[]).includes(key))
      throw new RangeError(
        `medicine: efficacy key '${key}' is neither an illness id nor a required cause`,
      );
  return { mortality: m, medicine: d };
}
