import { z } from 'zod';
import type { Command, CommandDef, JsonValue } from './command';

const cmp = (a: string, b: string): number => (a < b ? -1 : a > b ? 1 : 0);

export function canonicalJson(v: unknown): string {
  if (v === null || typeof v !== 'object') return JSON.stringify(v);
  if (Array.isArray(v)) return `[${v.map(canonicalJson).join(',')}]`;
  const o = v as Record<string, unknown>;
  return `{${Object.keys(o)
    .sort(cmp)
    .map((k) => `${JSON.stringify(k)}:${canonicalJson(o[k])}`)
    .join(',')}}`;
}

/** Append-only, tick-ordered log of inputs. seed + this log = full replay. */
export class CommandLog {
  private readonly cmds: Command[] = [];

  get length(): number {
    return this.cmds.length;
  }

  append(tick: number, type: string, payload: unknown): Command {
    if (!Number.isInteger(tick) || tick < 0)
      throw new RangeError('command tick must be an integer >= 0');
    const last = this.cmds[this.cmds.length - 1];
    if (last !== undefined && tick < last.tick)
      throw new RangeError(`command tick ${tick} precedes last logged tick ${last.tick}`);
    const cmd: Command = { tick, seq: this.cmds.length, type, payload: payload as JsonValue };
    this.cmds.push(cmd);
    return cmd;
  }

  all(): readonly Command[] {
    return this.cmds;
  }

  at(index: number): Command | undefined {
    return this.cmds[index];
  }

  forTick(tick: number): readonly Command[] {
    return this.cmds.filter((c) => c.tick === tick);
  }

  /** Index of the first command with tick >= the given tick (log length if none). */
  indexAtOrAfter(tick: number): number {
    let i = 0;
    while (i < this.cmds.length && this.cmds[i]!.tick < tick) i++;
    return i;
  }

  toJSON(): string {
    return canonicalJson({ version: 1, commands: this.cmds });
  }
}

const FileSchema = z.object({
  version: z.literal(1),
  commands: z.array(
    z.object({
      tick: z.number().int().nonnegative(),
      seq: z.number().int().nonnegative(),
      type: z.string(),
      payload: z.unknown(),
    }),
  ),
});

/** Parses and validates a serialised log against the known command definitions. */
export function parseCommandLog(text: string, defs: readonly CommandDef[]): CommandLog {
  let raw: unknown;
  try {
    raw = JSON.parse(text);
  } catch {
    throw new RangeError('command log is not valid JSON');
  }
  const file = FileSchema.parse(raw);
  const byType = new Map(defs.map((d) => [d.type, d] as const));
  const log = new CommandLog();
  file.commands.forEach((c, i) => {
    if (c.seq !== i) throw new RangeError(`command log seq mismatch at index ${i}`);
    const def = byType.get(c.type);
    if (def === undefined) throw new RangeError(`command log has unknown command type '${c.type}'`);
    log.append(c.tick, c.type, def.schema.parse(c.payload));
  });
  return log;
}
