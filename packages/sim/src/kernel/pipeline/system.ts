import type { Cadence } from '../clock/calendar';
import type { EntityId } from '../entity/entityId';
import type { EmitSpec, EventId } from '../events/event';
import type { Rng } from '../rng/rng';
import type { ComponentStore } from '../store/componentStore';
import type { ResourceStore } from '../store/resourceStore';
import type { ColumnSpec } from '../store/columns';
import type { GridStore } from '../store/gridStore';
import type { GridToken, ResourceToken, StoreToken } from '../world/tokens';

export type AccessToken = StoreToken | ResourceToken | GridToken;

/** What a system is allowed to see. Anything not declared here is unreachable (or detected in verify mode). */
export interface SystemContext {
  readonly tick: number;
  /** Cadence bitmask for this tick; test with flagsHas(). */
  readonly flags: number;
  store<S extends ColumnSpec>(token: StoreToken<S>): ComponentStore<S>;
  resource<S extends ColumnSpec>(token: ResourceToken<S>): ResourceStore<S>;
  grid<S extends ColumnSpec>(token: GridToken<S>): GridStore<S>;
  /** Only streams listed in `System.streams`. */
  rng(name: string): Rng;
  emit(spec: EmitSpec): EventId;
  /** Only if `mayChangeEntities` is set. */
  spawn(): EntityId;
  despawn(id: EntityId): boolean;
  /**
   * Live entities and the world's fixed entity capacity (read-only, any system): lets a system that spawns
   * stop short of the capacity instead of throwing.
   */
  entityCount(): { alive: number; capacity: number };
}

/**
 * A system runs at a fixed position in the pipeline, on a cadence, and must keep ALL its state in
 * stores / resources / RNG streams (never in its closure) so snapshots are complete.
 */
export interface System {
  readonly name: string;
  readonly cadence: Cadence;
  readonly reads: readonly AccessToken[];
  readonly writes: readonly AccessToken[];
  readonly streams: readonly string[];
  readonly mayChangeEntities?: boolean;
  run(ctx: SystemContext): void;
}
