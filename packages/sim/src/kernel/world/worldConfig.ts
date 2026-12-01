import { z } from 'zod';
import { MAX_ENTITIES } from '../entity/entityId';

export const WorldConfigSchema = z.object({
  /** Non-negative safe integer (up to 53 bits). String seeds are hashed to this range at the edge. */
  seed: z.number().int().nonnegative().max(Number.MAX_SAFE_INTEGER),
  /** Fixed entity capacity (no growth in M1: avoids stale column references). */
  maxEntities: z.number().int().min(1).max(MAX_ENTITIES).default(65_536),
  /** false = don't retain the in-memory event log (state/hash are unaffected). */
  keepEventLog: z.boolean().default(true),
});
export type SimConfig = z.input<typeof WorldConfigSchema>;
export type WorldConfig = z.output<typeof WorldConfigSchema>;
