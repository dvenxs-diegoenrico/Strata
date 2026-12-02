import type { SystemContext } from '../kernel/pipeline/system';

/** New lives and homes stop (with an event) once live entities reach this share of the world capacity. */
export const CAP_PERMILLE = 900;
/** Entities one delivery may spawn: twins, each a lineage record and a person. */
export const DELIVERY_ENTITIES = 4;

/**
 * True while `extra` more entities keep the world's live entity count (allocator, every kind of entity:
 * persons, archive records, households, houses, towns, the treasury...) under `CAP_PERMILLE` of capacity.
 */
export function belowCap(ctx: SystemContext, extra: number): boolean {
  const { alive, capacity } = ctx.entityCount();
  return (alive + extra) * 1000 < capacity * CAP_PERMILLE;
}

/** True when `extra` more entities still fit at all (the hard limit: spawning past it throws). */
export function fits(ctx: SystemContext, extra: number): boolean {
  const { alive, capacity } = ctx.entityCount();
  return alive + extra <= capacity;
}
