import type { EntityId } from '../kernel/entity/entityId';
import { idIndex } from '../kernel/entity/entityId';
import type { ComponentStore } from '../kernel/store/componentStore';
import { GENE_IDS } from './dataSchemas';
import type { GeneRow } from './genes';
import type { LifeTokens } from './schema';

export const YEAR_TICKS = 8064;
/**
 * Stored birth ticks are real birth tick + EPOCH_TICKS (100 years), so founders can be born before
 * tick 0 and every `birthTick` column stays a non-negative number.
 */
export const EPOCH_TICKS = 100 * YEAR_TICKS;

export type LineageStore = ComponentStore<LifeTokens['lineage']['spec']>;

function parentCols(store: LineageStore): { mother: Float64Array; father: Float64Array } {
  return store.columns as unknown as { mother: Float64Array; father: Float64Array };
}

export interface LineageInit {
  /** Lineage id of the mother/father, 0 = founder (unknown). */
  readonly mother: number;
  readonly father: number;
  /** Already offset by EPOCH_TICKS. */
  readonly birthTick: number;
  readonly sex: number;
  readonly house: number;
  readonly genes: GeneRow;
}

/** Whole years lived at `tick` for a stored (epoch-offset) birth tick. */
export function ageYears(storedBirthTick: number, tick: number): number {
  return Math.floor((tick + EPOCH_TICKS - storedBirthTick) / YEAR_TICKS);
}

/**
 * Appends a permanent archive record. `spawn` allocates the entity (World spawn or system context),
 * records are never despawned: the returned EntityId is the stable lineage id.
 * Precondition (fatal if broken): `spawn` must not return id 0. The guard throws after `spawn` has run, so
 * the entity it allocated is leaked; callers must spawn something else first (any world with towns does).
 */
export function addLineage(spawn: () => EntityId, store: LineageStore, rec: LineageInit): EntityId {
  const id = spawn();
  // 0 means 'no parent' in mother/father, so a lineage record must never own id 0 (the world's first entity).
  if (id === 0)
    throw new RangeError(
      'addLineage: entity id 0 is reserved for founders; spawn another entity first (fatal, the spawned entity is leaked)',
    );
  const init: Record<string, number> = {
    mother: rec.mother,
    father: rec.father,
    birthTick: rec.birthTick,
    sex: rec.sex,
    house: rec.house,
  };
  for (const g of GENE_IDS) init[g] = rec.genes[g];
  store.add(id, init);
  return id;
}

/** Ancestors up to `depth` generations back (1 = parents), unique, sorted ascending. */
export function ancestorsOf(store: LineageStore, id: number, depth: number): EntityId[] {
  const seen = new Set<number>();
  let frontier = [id];
  for (let d = 0; d < depth && frontier.length > 0; d++) {
    const next: number[] = [];
    for (const cur of frontier) {
      if (!store.has(cur)) continue;
      const i = idIndex(cur);
      for (const p of [parentCols(store).mother[i] ?? 0, parentCols(store).father[i] ?? 0]) {
        if (p !== 0 && store.has(p) && !seen.has(p)) {
          seen.add(p);
          next.push(p);
        }
      }
    }
    frontier = next;
  }
  return [...seen].sort((a, b) => a - b) as EntityId[];
}

/** Children of `id`: one pass over the archive, ascending by id (never stored). */
export function childrenOf(store: LineageStore, id: number): EntityId[] {
  const out: EntityId[] = [];
  store.forEach((cid, i) => {
    if ((parentCols(store).mother[i] ?? 0) === id || (parentCols(store).father[i] ?? 0) === id)
      out.push(cid);
  });
  return out.sort((a, b) => a - b);
}

interface Memo {
  depth: number;
  root: number;
}

/** Iterative post-order depth with memo: founders have depth 1; tolerates missing parents and cycles. */
function depthOf(store: LineageStore, start: number, memo: Map<number, Memo>): Memo {
  const stack: number[] = [start];
  const onPath = new Set<number>();
  while (stack.length > 0) {
    const cur = stack[stack.length - 1];
    if (cur === undefined) break;
    if (memo.has(cur)) {
      stack.pop();
      continue;
    }
    const i = idIndex(cur);
    const parents = [parentCols(store).mother[i] ?? 0, parentCols(store).father[i] ?? 0].filter(
      (p) => p !== 0 && store.has(p) && !onPath.has(p),
    );
    const pending = parents.filter((p) => !memo.has(p));
    if (pending.length > 0) {
      onPath.add(cur);
      for (const p of pending) stack.push(p);
      continue;
    }
    onPath.delete(cur);
    let best: Memo = { depth: 1, root: cur };
    for (const p of parents) {
      const m = memo.get(p) ?? best;
      if (m.depth + 1 > best.depth || (m.depth + 1 === best.depth && m.root < best.root))
        best = { depth: m.depth + 1, root: m.root };
    }
    memo.set(cur, best);
    stack.pop();
  }
  return memo.get(start) ?? { depth: 1, root: start };
}

/** Longest chain of ancestors including the person (a founder = 1). */
export function generationDepth(store: LineageStore, id: number): number {
  if (!store.has(id)) return 0;
  return depthOf(store, id, new Map()).depth;
}

/** The deepest descent in the archive: the founder at its root and the generation count (ties: lowest ids). */
export function longestDescent(store: LineageStore): { root: EntityId; generations: number } {
  const memo = new Map<number, Memo>();
  let best = { root: 0, generations: 0 };
  store.forEach((id) => {
    const m = depthOf(store, id, memo);
    if (m.depth > best.generations || (m.depth === best.generations && m.root < best.root))
      best = { root: m.root, generations: m.depth };
  });
  return { root: best.root as EntityId, generations: best.generations };
}
