import { z } from 'zod';
import { defineCommand } from '../kernel/commands/command';
import type { EntityId } from '../kernel/entity/entityId';
import type { EventId } from '../kernel/events/event';
import type { World } from '../kernel/world/world';
import { SCHEDULE_STREAM, scheduleStore, walkerStore } from './demoSchema';

/** Creates a walker with a random day offset (from the kernel.schedule stream) and a 'spawned' event. */
export function spawnWalker(
  world: World,
  x: number,
  y: number,
  cause?: EventId,
  label = '',
): EntityId {
  const id = world.spawn();
  const offset = world.rng.stream(SCHEDULE_STREAM).nextInt(7);
  world.store(scheduleStore).add(id, { dayOffset: offset });
  const walkers = world.store(walkerStore);
  walkers.add(id, { x, y });
  const ev = world.events.emit({
    type: 'walker.spawned',
    actors: [id],
    causes: cause === undefined ? [] : [cause],
    payload: { x, y, dayOffset: offset },
    label,
  });
  walkers.set(id, 'lastEvent', ev);
  return id;
}

export const spawnWalkerCommand = defineCommand({
  type: 'walker.spawn',
  schema: z.object({ x: z.number().int(), y: z.number().int() }),
  apply(world, p, cause) {
    spawnWalker(world, p.x, p.y, cause, 'player command');
    return { ok: true };
  },
});

export const despawnWalkerCommand = defineCommand({
  type: 'walker.despawn',
  schema: z.object({ id: z.number().int().nonnegative() }),
  apply(world, p, cause) {
    const walkers = world.store(walkerStore);
    if (!walkers.has(p.id)) return { ok: false, reason: 'stale or unknown entity' };
    world.events.emit({ type: 'walker.removed', actors: [p.id as EntityId], causes: [cause] });
    world.despawn(p.id as EntityId);
    return { ok: true };
  },
});
