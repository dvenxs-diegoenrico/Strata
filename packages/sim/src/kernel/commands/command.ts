import type { z } from 'zod';
import type { EventId } from '../events/event';
import type { World } from '../world/world';

export type JsonValue = string | number | boolean | null | JsonValue[] | { [k: string]: JsonValue };

export interface Command {
  /** Tick on which the command takes effect (applied before systems run on that tick). */
  readonly tick: number;
  /** Position in the log; ties on `tick` are applied in `seq` order. */
  readonly seq: number;
  readonly type: string;
  readonly payload: JsonValue;
}

export type CommandResult = { readonly ok: true } | { readonly ok: false; readonly reason: string };

export interface CommandDef {
  readonly type: string;
  readonly schema: z.ZodType;
  /** `cause` is the 'command.issued' event; emit resulting events with it as a cause. */
  readonly apply: (world: World, payload: never, cause: EventId) => CommandResult;
}

/** Typed helper: payload type is inferred from the Zod schema. */
export function defineCommand<S extends z.ZodType>(def: {
  type: string;
  schema: S;
  apply: (world: World, payload: z.output<S>, cause: EventId) => CommandResult;
}): CommandDef {
  return def;
}
