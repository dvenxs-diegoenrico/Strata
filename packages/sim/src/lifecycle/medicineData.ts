import { z } from 'zod';

const permille = z.number().int().min(0).max(1000);
/** Efficacy of care, permille: 1000 removes the pain, 0 does nothing, negative makes it worse. */
const efficacy = z.number().int().min(-1000).max(1000);
const knowledge = z.number().int().min(0).max(1_000_000);
const u8 = z.number().int().min(0).max(255);

/** Tier ids in ladder order (spec 5.10): T0 folk ... T6 antibiotics. */
export const TIER_IDS = ['T0', 'T1', 'T2', 'T3', 'T4', 'T5', 'T6'] as const;

const TierSchema = z.strictObject({
  id: z.enum(TIER_IDS),
  label: z.string().min(1),
  /** Accumulated town knowledge needed to reach this tier (T0 is 0). Must equal knowledge.thresholds[tier-1]. */
  unlockKnowledge: knowledge,
  /** Per-town sanitation at this tier, permille (negative = crowded hospitals/insanitary towns make things worse). */
  sanitation: efficacy,
  /** Efficacy per declared efficacy key (every key present). */
  efficacyPermille: z.record(z.string(), efficacy),
});

const RoleSchema = z.strictObject({
  /** Value stored in the `practice` column: 1 midwife, 2 healer, 3 physician. */
  practice: z.number().int().min(1).max(3),
  id: z.string().min(1),
  /** Share (permille) of a town's practitioners filling this role; the shares sum to 1000. */
  weightPermille: permille,
  /** Lowest medicine tier index at which the role is staffed. */
  minTier: z.number().int().min(0).max(6),
});

export const MedicineSchema = z
  .strictObject({
    /**
     * Cause/illness ids that care can act on. Illnesses point at one via `causeEfficacyKey`;
     * childbirth, accident and infant are applied by the matching mortality step.
     */
    efficacyKeys: z.array(z.string().min(1)).min(1),
    tiers: z.array(TierSchema).length(TIER_IDS.length),
    knowledge: z.strictObject({
      /** Knowledge points one scholar (intelligence-weighted) adds per year. */
      perScholarPoints: z.number().int().min(1).max(1000),
      /** Accumulated knowledge needed for T1..T6, strictly ascending. */
      thresholds: z.array(knowledge).length(TIER_IDS.length - 1),
      /** Share (permille) of accumulated knowledge lost each year, so the tier can slip back when scholars vanish. */
      decayPermillePerYear: permille,
    }),
    practitioners: z.strictObject({
      /** Target practitioners per 1000 inhabitants of a town. */
      perTownPermille: permille,
      minIntelligence: u8,
      minAge: z.number().int().min(0).max(130),
      /** Fraction (permille) of tier efficacy a household gets from folk care with no practitioner. */
      folkCarePermille: permille,
      /** Towns with at least this many inhabitants get at least `minPerTown` practitioners (a village midwife). */
      minTownPopulation: z.number().int().min(0).max(100_000),
      minPerTown: z.number().int().min(0).max(100),
      roles: z.array(RoleSchema).min(1).max(3),
    }),
  })
  .superRefine((m, ctx) => {
    const bad = (message: string) => ctx.addIssue({ code: 'custom', message });
    if (new Set(m.efficacyKeys).size !== m.efficacyKeys.length) bad('efficacyKeys: duplicate key');
    const sortedKeys = [...m.efficacyKeys].sort((a, b) => (a < b ? -1 : 1));
    m.tiers.forEach((t, i) => {
      if (t.id !== TIER_IDS[i]) bad(`tiers[${i}] must be '${TIER_IDS[i]}'`);
      const have = Object.keys(t.efficacyPermille).sort((a, b) => (a < b ? -1 : 1));
      if (have.join() !== sortedKeys.join())
        bad(`${t.id}: efficacyPermille must have exactly the declared efficacy keys`);
      const prev = m.tiers[i - 1];
      if (prev && t.unlockKnowledge <= prev.unlockKnowledge)
        bad('tier unlockKnowledge must be strictly ascending');
      if (i === 0 && t.unlockKnowledge !== 0) bad('T0 unlockKnowledge must be 0');
      if (i > 0 && m.knowledge.thresholds[i - 1] !== t.unlockKnowledge)
        bad(`${t.id}: unlockKnowledge must equal knowledge.thresholds[${i - 1}]`);
    });
    m.knowledge.thresholds.forEach((v, i) => {
      const prev = m.knowledge.thresholds[i - 1];
      if (prev !== undefined && v <= prev) bad('knowledge thresholds must strictly ascend');
    });
    if (m.practitioners.roles.reduce((a, r) => a + r.weightPermille, 0) !== 1000)
      bad('practitioner role weights must sum to 1000');
  });
export type MedicineData = z.infer<typeof MedicineSchema>;
