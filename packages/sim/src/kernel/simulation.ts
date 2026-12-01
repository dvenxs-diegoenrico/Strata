import { cadenceFlags, ticksForDays, ticksForYears } from './clock/calendar';
import type { Command, CommandDef } from './commands/command';
import { CommandLog } from './commands/commandLog';
import { hashBytes } from './hash';
import { Pipeline } from './pipeline/pipeline';
import type { System } from './pipeline/system';
import { BinaryReader, BinaryWriter, SnapshotError } from './snapshot/binary';
import { decodeSnapshot, encodeSnapshot } from './snapshot/snapshot';
import { readWorld, writeWorld } from './snapshot/worldCodec';
import { World } from './world/world';
import type { WorldSchema } from './world/world';
import { WorldConfigSchema } from './world/worldConfig';
import type { SimConfig } from './world/worldConfig';

/** Everything that defines a simulation except its seed: schema, fixed system order, initial world. */
export interface SimDefinition<T = undefined> {
  readonly schema: WorldSchema;
  /** Declared order IS the execution order. */
  readonly systems: readonly System[];
  /** World generation: a pure function of the world (seeded streams only). Skipped when loading snapshots. */
  readonly init?: (world: World) => void;
  /** Typed access handles for callers (tests, CLI, UI). */
  readonly tokens: T;
}

export interface SimOptions {
  /** Per-tick invariant + undeclared-access checks. Slow; for tests and debugging. */
  readonly verify?: boolean;
}

export class Simulation<T = undefined> {
  private readonly pipeline: Pipeline;
  private readonly log: CommandLog;
  private nextCmd: number;
  private readonly defsByType: Map<string, CommandDef>;

  private constructor(
    readonly def: SimDefinition<T>,
    readonly world: World,
    private readonly options: SimOptions,
    log: CommandLog,
  ) {
    this.pipeline = new Pipeline(def.systems, def.schema);
    this.log = log;
    this.nextCmd = log.indexAtOrAfter(world.clock.tick);
    this.defsByType = new Map(def.schema.commands.map((c) => [c.type, c] as const));
  }

  static create<T>(
    def: SimDefinition<T>,
    config: SimConfig,
    options: SimOptions = {},
  ): Simulation<T> {
    const world = new World(config, def.schema);
    def.init?.(world);
    return new Simulation(def, world, options, new CommandLog());
  }

  /** Rebuilds a simulation from seed + inputs and runs it to `untilTick`. */
  static replay<T>(
    def: SimDefinition<T>,
    config: SimConfig,
    commands: readonly Command[],
    untilTick: number,
    options: SimOptions = {},
  ): Simulation<T> {
    const sim = Simulation.create(def, config, options);
    for (const c of commands) sim.log.append(c.tick, c.type, c.payload);
    sim.advanceUntil(untilTick);
    return sim;
  }

  static loadSnapshot<T>(
    def: SimDefinition<T>,
    bytes: Uint8Array,
    opts: { commands?: CommandLog; keepEventLog?: boolean; verify?: boolean } = {},
  ): Simulation<T> {
    const parts = decodeSnapshot(bytes);
    const pipeline = new Pipeline(def.systems, def.schema);
    const probe = new World({ seed: 0 }, def.schema);
    if (parts.schemaSignature !== probe.schemaSignature)
      throw new SnapshotError('schema signature mismatch (different stores/events/commands)');
    if (parts.pipelineSignature !== pipeline.signature)
      throw new SnapshotError('pipeline signature mismatch (different systems or order)');
    const head = new BinaryReader(parts.body);
    const seed = head.f64();
    const maxEntities = head.u32();
    const config = WorldConfigSchema.parse({
      seed,
      maxEntities,
      keepEventLog: opts.keepEventLog ?? true,
    });
    const world = new World(config, def.schema);
    readWorld(world, new BinaryReader(parts.body));
    const log = new CommandLog();
    for (const c of opts.commands?.all() ?? []) log.append(c.tick, c.type, c.payload);
    return new Simulation(
      def,
      world,
      opts.verify === undefined ? {} : { verify: opts.verify },
      log,
    );
  }

  get tick(): number {
    return this.world.clock.tick;
  }

  commandLog(): CommandLog {
    return this.log;
  }

  /** Queues an input. Default: takes effect on the next tick to run. Throws on past ticks / bad payloads. */
  submit(type: string, payload: unknown, atTick?: number): Command {
    const def = this.defsByType.get(type);
    if (def === undefined) throw new RangeError(`unknown command type '${type}'`);
    const tick = atTick ?? this.tick;
    if (tick < this.tick)
      throw new RangeError(`cannot submit a command for past tick ${tick} (now at ${this.tick})`);
    return this.log.append(tick, type, def.schema.parse(payload));
  }

  /** One tick: clock flags -> commands for this tick -> systems in fixed order -> clock++. */
  step(): void {
    const tick = this.world.clock.tick;
    this.world.events.beginTick(tick);
    this.applyCommands(tick);
    this.pipeline.runTick(this.world, tick, cadenceFlags(tick), this.options.verify === true);
    this.world.clock.tick = tick + 1;
    if (this.options.verify === true) this.world.assertConsistent();
  }

  private applyCommands(tick: number): void {
    for (;;) {
      const cmd = this.log.at(this.nextCmd);
      if (cmd === undefined || cmd.tick > tick) return;
      this.nextCmd++;
      if (cmd.tick < tick)
        throw new RangeError(`command seq ${cmd.seq} was scheduled for past tick ${cmd.tick}`);
      const def = this.defsByType.get(cmd.type);
      if (def === undefined) throw new RangeError(`unknown command type '${cmd.type}'`);
      const issued = this.world.events.emit({
        type: 'command.issued',
        payload: { command: cmd.type, seq: cmd.seq },
      });
      const result = def.apply(this.world, cmd.payload as never, issued);
      if (!result.ok)
        this.world.events.emit({
          type: 'command.rejected',
          causes: [issued],
          payload: { command: cmd.type, reason: result.reason },
        });
    }
  }

  // ---- time skip: no pacing, just more ticks. Hosts pace themselves via TimeController. ----
  advanceTicks(n: number): this {
    if (!Number.isSafeInteger(n) || n < 0)
      throw new RangeError('tick count must be a non-negative integer');
    for (let i = 0; i < n; i++) this.step();
    return this;
  }
  advanceDays(days: number): this {
    return this.advanceTicks(ticksForDays(days));
  }
  advanceYears(years: number): this {
    return this.advanceTicks(ticksForYears(years));
  }
  advanceUntil(tick: number): this {
    if (tick < this.tick)
      throw new RangeError(`cannot advance backwards (now ${this.tick}, target ${tick})`);
    return this.advanceTicks(tick - this.tick);
  }

  private bodyBytes(): Uint8Array {
    const w = new BinaryWriter(1 << 16);
    writeWorld(this.world, w);
    return w.finish();
  }

  /** 64-bit hash of exactly the bytes a snapshot restores. */
  stateHash(): string {
    return hashBytes(this.bodyBytes());
  }

  saveSnapshot(): Uint8Array {
    return encodeSnapshot({
      schemaSignature: this.world.schemaSignature,
      pipelineSignature: this.pipeline.signature,
      body: this.bodyBytes(),
    });
  }
}
