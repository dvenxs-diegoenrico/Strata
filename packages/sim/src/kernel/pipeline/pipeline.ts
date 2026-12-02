import { flagsHas } from '../clock/calendar';
import type { EntityId } from '../entity/entityId';
import type { EmitSpec, EventId } from '../events/event';
import { Hasher, hashBytes } from '../hash';
import { assertStreamName } from '../rng/streams';
import type { Rng } from '../rng/rng';
import { BinaryWriter } from '../snapshot/binary';
import type { ColumnSpec } from '../store/columns';
import type { ComponentStore } from '../store/componentStore';
import type { ResourceStore } from '../store/resourceStore';
import type { GridStore } from '../store/gridStore';
import type { GridToken, ResourceToken, StoreToken } from '../world/tokens';
import type { World, WorldSchema } from '../world/world';
import type { System, SystemContext } from './system';

const NAME_RE = /^[a-z][a-z0-9_.]*$/;

class BoundContext implements SystemContext {
  tick = 0;
  flags = 0;
  constructor(
    private readonly world: World,
    private readonly system: System,
    private readonly allowed: ReadonlySet<string>,
    private readonly streams: ReadonlySet<string>,
  ) {}
  store<S extends ColumnSpec>(token: StoreToken<S>): ComponentStore<S> {
    this.check(token.name, 'store');
    return this.world.store(token);
  }
  resource<S extends ColumnSpec>(token: ResourceToken<S>): ResourceStore<S> {
    this.check(token.name, 'resource');
    return this.world.resource(token);
  }
  grid<S extends ColumnSpec>(token: GridToken<S>): GridStore<S> {
    this.check(token.name, 'grid');
    return this.world.grid(token);
  }
  rng(name: string): Rng {
    if (!this.streams.has(name))
      throw new RangeError(`system '${this.system.name}': rng stream '${name}' not declared`);
    return this.world.rng.stream(name);
  }
  emit(spec: EmitSpec): EventId {
    return this.world.events.emit(spec);
  }
  spawn(): EntityId {
    this.assertEntities('spawn');
    return this.world.spawn();
  }
  despawn(id: EntityId): boolean {
    this.assertEntities('despawn');
    return this.world.despawn(id);
  }
  entityCount(): { alive: number; capacity: number } {
    return { alive: this.world.entities.aliveCount, capacity: this.world.entities.capacity };
  }
  private check(name: string, kind: string): void {
    if (!this.allowed.has(name))
      throw new RangeError(
        `system '${this.system.name}': ${kind} '${name}' not declared in reads/writes`,
      );
  }
  private assertEntities(op: string): void {
    if (this.system.mayChangeEntities !== true)
      throw new RangeError(`system '${this.system.name}': ${op} not declared (mayChangeEntities)`);
  }
}

/** The fixed, declared system order. Construction validates the declaration against the schema. */
export class Pipeline {
  readonly signature: string;
  private readonly bound = new WeakMap<World, BoundContext[]>();

  constructor(
    readonly systems: readonly System[],
    schema: WorldSchema,
  ) {
    const known = new Set<string>([
      ...schema.stores.map((s) => s.name),
      ...schema.resources.map((r) => r.name),
      ...(schema.grids ?? []).map((g) => g.name),
    ]);
    const names = new Set<string>();
    const h = new Hasher().str('pipeline.v1').u32(systems.length);
    for (const s of systems) {
      if (!NAME_RE.test(s.name)) throw new RangeError(`invalid system name '${s.name}'`);
      if (names.has(s.name)) throw new RangeError(`duplicate system name '${s.name}'`);
      names.add(s.name);
      for (const t of [...s.reads, ...s.writes]) {
        if (!known.has(t.name))
          throw new RangeError(`system '${s.name}' references unknown '${t.name}'`);
      }
      for (const st of s.streams) assertStreamName(st);
      h.str(s.name).str(s.cadence).u32(s.reads.length);
      for (const t of s.reads) h.str(t.name);
      h.u32(s.writes.length);
      for (const t of s.writes) h.str(t.name);
      h.u32(s.streams.length);
      for (const st of s.streams) h.str(st);
      h.u32(s.mayChangeEntities === true ? 1 : 0);
    }
    this.signature = h.digest();
  }

  private bind(world: World): BoundContext[] {
    const ctxs = this.systems.map(
      (s) =>
        new BoundContext(
          world,
          s,
          new Set([...s.reads, ...s.writes].map((t) => t.name)),
          new Set(s.streams),
        ),
    );
    this.bound.set(world, ctxs);
    return ctxs;
  }

  runTick(world: World, tick: number, flags: number, verifyAccess: boolean): void {
    const ctxs = this.bound.get(world) ?? this.bind(world);
    for (let i = 0; i < this.systems.length; i++) {
      const sys = this.systems[i]!;
      if (!flagsHas(flags, sys.cadence)) continue;
      const ctx = ctxs[i]!;
      ctx.tick = tick;
      ctx.flags = flags;
      if (verifyAccess) this.runVerified(world, sys, ctx);
      else sys.run(ctx);
    }
  }

  private runVerified(world: World, sys: System, ctx: SystemContext): void {
    const writable = new Set(sys.writes.map((t) => t.name));
    const own = new Set(sys.streams);
    const entities = sys.mayChangeEntities === true;
    const before = this.fingerprint(world, writable, own, entities);
    sys.run(ctx);
    const after = this.fingerprint(world, writable, own, entities);
    for (const [key, h] of before) {
      if (after.get(key) !== h) throw new Error(`system '${sys.name}': undeclared write to ${key}`);
    }
  }

  private fingerprint(
    world: World,
    writable: ReadonlySet<string>,
    own: ReadonlySet<string>,
    entities: boolean,
  ): Map<string, string> {
    const out = new Map<string, string>();
    const hashOf = (f: (w: BinaryWriter) => void): string => {
      const w = new BinaryWriter();
      f(w);
      return hashBytes(w.finish());
    };
    for (const s of world.storeList)
      if (!writable.has(s.name))
        out.set(
          `store '${s.name}'`,
          hashOf((w) => s.write(w)),
        );
    for (const r of world.resourceList)
      if (!writable.has(r.name))
        out.set(
          `resource '${r.name}'`,
          hashOf((w) => r.write(w)),
        );
    for (const g of world.gridList) {
      if (!writable.has(g.name))
        out.set(
          `grid '${g.name}'`,
          hashOf((w) => g.write(w)),
        );
    }
    if (!entities)
      out.set(
        'entity allocator',
        hashOf((w) => world.entities.write(w)),
      );
    const streams = world.rng.exportStates().filter((s) => !own.has(s.name));
    out.set(
      'rng streams',
      hashOf((w) => {
        for (const s of streams) {
          w.str(s.name);
          for (const x of s.state) w.u32(x);
        }
      }),
    );
    return out;
  }
}
