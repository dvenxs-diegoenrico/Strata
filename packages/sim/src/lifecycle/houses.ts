import type { EntityId } from '../kernel/entity/entityId';
import { idIndex } from '../kernel/entity/entityId';
import type { World } from '../kernel/world/world';
import type { LifecycleParams } from './dataSchemas';
import type { LineageStore } from './lineage';
import type { LifeTokens } from './schema';

/** Founds a house (permanent entity). `founder` is a lineage id, `name` a surname index; counts start at 0. */
export function addHouse(world: World, t: LifeTokens, founder: EntityId, name: number): EntityId {
  const id = world.spawn();
  world.store(t.house).add(id, {
    name,
    founder,
    members: 0,
    peakMembers: 0,
    wealth: 0,
    status: 0,
    extinctTick: 0,
  });
  return id;
}

/**
 * The house a newborn belongs to: the father's under `patrilineal`, the mother's under `matrilineal`;
 * if that parent is unknown (0) or has no house, the other parent's. 0 = no house.
 */
export function houseOfChild(
  lineage: LineageStore,
  mother: number,
  father: number,
  rule: LifecycleParams['houseLine'],
): number {
  const houseOf = (p: number): number =>
    p !== 0 && lineage.has(p)
      ? ((lineage.columns.house as unknown as Float64Array)[idIndex(p)] ?? 0)
      : 0;
  const first = rule === 'patrilineal' ? father : mother;
  const second = rule === 'patrilineal' ? mother : father;
  return houseOf(first) || houseOf(second);
}
