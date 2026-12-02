import type { EntityId } from '../entity/entityId';

export type EventId = number & { readonly __brand: 'EventId' };
export type PayloadValue = string | number | boolean | null;
export type Payload = Readonly<Record<string, PayloadValue>>;

export interface GameEvent {
  readonly id: EventId;
  readonly tick: number;
  readonly type: string;
  readonly actors: readonly EntityId[];
  /** Earlier events that caused this one (the "Why?" chain). */
  readonly causes: readonly EventId[];
  readonly payload: Payload;
  /** 0-255. Reserved for decade compaction (Milestone 10); not used by any logic yet. */
  readonly importance: number;
  /** Optional human-readable cause label for the chronicle. */
  readonly label: string;
}

export interface EmitSpec {
  readonly type: string;
  readonly actors?: readonly EntityId[];
  readonly causes?: readonly EventId[];
  readonly payload?: Payload;
  readonly importance?: number;
  readonly label?: string;
}
