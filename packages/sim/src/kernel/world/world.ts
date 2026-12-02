import { Clock } from '../clock/clock';
import type { CommandDef } from '../commands/command';
import { EntityAllocator } from '../entity/allocator';
import { idIndex } from '../entity/entityId';
import type { EntityId } from '../entity/entityId';
import { EventBus } from '../events/eventBus';
import { Hasher } from '../hash';
import { RngStreams } from '../rng/streams';
import { ComponentStore } from '../store/componentStore';
import { GridStore } from '../store/gridStore';
import { ResourceStore } from '../store/resourceStore';
import type { ColumnSpec } from '../store/columns';
import type { GridToken, ResourceToken, StoreToken } from './tokens';
import { WorldConfigSchema } from './worldConfig';
import type { SimConfig, WorldConfig } from './worldConfig';

export const BUILTIN_EVENT_TYPES = ['command.issued', 'command.rejected'] as const;

export interface WorldSchema {
  readonly stores: readonly StoreToken[];
  readonly resources: readonly ResourceToken[];
  /** Dense grids (map tiles). Optional. */
  readonly grids?: readonly GridToken[];
  readonly eventTypes: readonly string[];
  readonly commands: readonly CommandDef[];
  /** Extra consistency checks run by assertConsistent() (verify mode, tests). */
  readonly invariants?: readonly ((world: World) => void)[];
}

const specSig = (h: Hasher, spec: ColumnSpec): void => {
  const cols = Object.keys(spec);
  h.u32(cols.length);
  for (const c of cols) h.str(c).str(spec[c]!);
};

/** All simulation state. Systems never touch this directly; they get a restricted context. */
export class World {
  readonly config: WorldConfig;
  readonly clock = new Clock();
  readonly rng: RngStreams;
  readonly entities: EntityAllocator;
  readonly events: EventBus;
  readonly schemaSignature: string;
  readonly storeList: readonly ComponentStore<ColumnSpec>[];
  readonly resourceList: readonly ResourceStore<ColumnSpec>[];
  readonly gridList: readonly GridStore<ColumnSpec>[];
  private readonly storeByName = new Map<string, ComponentStore<ColumnSpec>>();
  private readonly resourceByName = new Map<string, ResourceStore<ColumnSpec>>();
  private readonly gridByName = new Map<string, GridStore<ColumnSpec>>();

  constructor(
    config: SimConfig,
    readonly schema: WorldSchema,
  ) {
    this.config = WorldConfigSchema.parse(config);
    this.rng = new RngStreams(this.config.seed);
    this.entities = new EntityAllocator(this.config.maxEntities);
    this.events = new EventBus([...BUILTIN_EVENT_TYPES, ...schema.eventTypes], {
      keepLog: this.config.keepEventLog,
    });

    const stores: ComponentStore<ColumnSpec>[] = [];
    for (const t of schema.stores) {
      if (this.storeByName.has(t.name) || this.resourceByName.has(t.name))
        throw new RangeError(`duplicate schema name '${t.name}'`);
      const s = new ComponentStore(t.name, t.spec, this.entities);
      this.storeByName.set(t.name, s);
      stores.push(s);
    }
    const resources: ResourceStore<ColumnSpec>[] = [];
    for (const t of schema.resources) {
      if (this.storeByName.has(t.name) || this.resourceByName.has(t.name))
        throw new RangeError(`duplicate schema name '${t.name}'`);
      const r = new ResourceStore(t.name, t.spec);
      this.resourceByName.set(t.name, r);
      resources.push(r);
    }
    const grids: GridStore<ColumnSpec>[] = [];
    for (const t of schema.grids ?? []) {
      if (
        this.storeByName.has(t.name) ||
        this.resourceByName.has(t.name) ||
        this.gridByName.has(t.name)
      ) {
        throw new RangeError(`duplicate schema name '${t.name}'`);
      }
      const g = new GridStore(t.name, t.spec, t.size);
      this.gridByName.set(t.name, g);
      grids.push(g);
    }
    this.storeList = stores;
    this.resourceList = resources;
    this.gridList = grids;

    const h = new Hasher().str('schema.v1');
    h.u32(stores.length);
    for (const s of stores) {
      h.str(s.name);
      specSig(h, s.spec);
    }
    h.u32(resources.length);
    for (const r of resources) {
      h.str(r.name);
      specSig(h, r.spec);
    }
    // Grids are appended to the signature only when present, so schemas without grids keep their signature.
    if (grids.length > 0) {
      h.str('grids').u32(grids.length);
      for (const g of grids) {
        h.str(g.name).u32(g.size);
        specSig(h, g.spec);
      }
    }
    h.u32(this.events.types.length);
    for (const t of this.events.types) h.str(t);
    h.u32(schema.commands.length);
    for (const c of schema.commands) h.str(c.type);
    this.schemaSignature = h.digest();
  }

  store<S extends ColumnSpec>(token: StoreToken<S>): ComponentStore<S> {
    const s = this.storeByName.get(token.name);
    if (s === undefined) throw new RangeError(`unknown store '${token.name}' (not in schema)`);
    return s as unknown as ComponentStore<S>;
  }

  resource<S extends ColumnSpec>(token: ResourceToken<S>): ResourceStore<S> {
    const r = this.resourceByName.get(token.name);
    if (r === undefined) throw new RangeError(`unknown resource '${token.name}' (not in schema)`);
    return r as unknown as ResourceStore<S>;
  }

  grid<S extends ColumnSpec>(token: GridToken<S>): GridStore<S> {
    const g = this.gridByName.get(token.name);
    if (g === undefined) throw new RangeError(`unknown grid '${token.name}' (not in schema)`);
    return g as unknown as GridStore<S>;
  }

  spawn(): EntityId {
    return this.entities.allocate();
  }

  /** Removes the entity from every store (declared order) and frees its id. False if not alive. */
  despawn(id: EntityId): boolean {
    if (!this.entities.isAlive(id)) return false;
    const index = idIndex(id);
    for (const s of this.storeList) s.removeIndex(index);
    this.entities.free(id);
    return true;
  }

  /** Invariant check used in verify mode and tests. */
  assertConsistent(): void {
    for (const s of this.storeList) s.assertConsistent();
    let alive = 0;
    this.entities.forEachAlive(() => alive++);
    if (alive !== this.entities.aliveCount) throw new Error('allocator alive count mismatch');
    for (const inv of this.schema.invariants ?? []) inv(this);
  }
}
