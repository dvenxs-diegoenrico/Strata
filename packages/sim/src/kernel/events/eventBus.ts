import { Hasher } from '../hash';
import type { HasherState } from '../hash';
import { SnapshotError } from '../snapshot/binary';
import type { BinaryReader, BinaryWriter } from '../snapshot/binary';
import type { EmitSpec, EventId, GameEvent, Payload, PayloadValue } from './event';

const cmp = (a: string, b: string): number => (a < b ? -1 : a > b ? 1 : 0);

/**
 * Append-only event log with monotonic ids (starting at 1) and a running chain hash.
 * No re-entrant subscribers: consumers read with a cursor (`since(pos)`), which keeps
 * dispatch order trivially deterministic. The snapshot stores only the id counter and the
 * chain hash; the log itself is derived data and is not needed to restore state, so causes
 * are validated as "an earlier id", not "an id still in the log" (compaction may drop it).
 */
export class EventBus {
  private readonly typeIds = new Map<string, number>();
  private log: GameEvent[] = [];
  private next = 1;
  private tick = 0;
  private readonly chainHasher = new Hasher();
  private readonly keepLog: boolean;

  constructor(
    readonly types: readonly string[],
    opts: { keepLog?: boolean } = {},
  ) {
    this.keepLog = opts.keepLog ?? true;
    types.forEach((t, i) => {
      if (this.typeIds.has(t)) throw new RangeError(`duplicate event type '${t}'`);
      this.typeIds.set(t, i);
    });
  }

  get nextId(): number {
    return this.next;
  }
  get length(): number {
    return this.log.length;
  }
  get chain(): HasherState {
    return this.chainHasher.getState();
  }

  beginTick(tick: number): void {
    this.tick = tick;
  }

  emit(spec: EmitSpec): EventId {
    const typeId = this.typeIds.get(spec.type);
    if (typeId === undefined) throw new RangeError(`unknown event type '${spec.type}'`);
    const importance = spec.importance ?? 0;
    if (!Number.isInteger(importance) || importance < 0 || importance > 255)
      throw new RangeError('importance must be an integer 0..255');
    const actors = spec.actors ?? [];
    for (const a of actors)
      if (!Number.isSafeInteger(a) || a < 0) throw new RangeError('bad actor id');
    const causes = spec.causes ?? [];
    for (const c of causes) {
      if (!Number.isInteger(c) || c < 1 || c >= this.next)
        throw new RangeError(`cause ${c} is not an earlier event id`);
    }
    const payload = normalisePayload(spec.payload);
    const label = spec.label ?? '';
    const id = this.next as EventId;
    this.next++;

    const h = this.chainHasher;
    h.f64(id).f64(this.tick).u32(typeId).u32(importance).u32(actors.length);
    for (const a of actors) h.f64(a);
    h.u32(causes.length);
    for (const c of causes) h.f64(c);
    const keys = Object.keys(payload).sort(cmp);
    h.u32(keys.length);
    for (const k of keys) {
      h.str(k);
      const v = payload[k] as PayloadValue;
      if (typeof v === 'number') h.u32(1).f64(v);
      else if (typeof v === 'string') h.u32(2).str(v);
      else if (typeof v === 'boolean') h.u32(v ? 3 : 4);
      else h.u32(5);
    }
    h.str(label);

    if (this.keepLog) {
      this.log.push({
        id,
        tick: this.tick,
        type: spec.type,
        actors: [...actors],
        causes: [...causes],
        payload,
        importance,
        label,
      });
    }
    return id;
  }

  get(id: number): GameEvent | undefined {
    const first = this.log[0];
    if (first === undefined) return undefined;
    return this.log[id - first.id];
  }

  /** Events at log positions >= pos. Consumers keep `pos = bus.length` between reads. */
  since(pos: number): readonly GameEvent[] {
    return pos === 0 ? this.log : this.log.slice(pos);
  }

  /** Events with id >= `id`, in order (ids are contiguous, so this is a cheap slice even after `trimBefore`). */
  sinceId(id: number): readonly GameEvent[] {
    const first = this.log[0];
    if (first === undefined) return [];
    return this.log.slice(Math.max(0, id - first.id));
  }

  /**
   * Drops logged events with id < `id` (long-running hosts such as the browser demo keep a window, not the whole
   * history). The log is derived data: state, the chain hash and `get` for retained ids are unaffected, but log
   * positions shift, so cursor consumers must read with `sinceId` after trimming.
   */
  trimBefore(id: number): void {
    const first = this.log[0];
    if (first === undefined || id <= first.id) return;
    this.log = this.log.slice(id - first.id);
  }

  write(w: BinaryWriter): void {
    w.f64(this.next);
    const s = this.chainHasher.getState();
    w.u32(s[0]).u32(s[1]).u32(s[2]);
  }

  read(r: BinaryReader): void {
    const next = r.f64();
    if (!Number.isSafeInteger(next) || next < 1) throw new SnapshotError('corrupt event counter');
    this.next = next;
    this.chainHasher.setState([r.u32(), r.u32(), r.u32()]);
    this.log = [];
  }
}

function normalisePayload(p: Payload | undefined): Payload {
  if (p === undefined) return Object.freeze({});
  const out: Record<string, PayloadValue> = {};
  for (const k of Object.keys(p)) {
    const v = p[k] as unknown;
    if (typeof v === 'number') {
      if (!Number.isFinite(v)) throw new RangeError(`payload.${k}: non-finite number`);
      out[k] = v === 0 ? 0 : v;
    } else if (typeof v === 'string' || typeof v === 'boolean' || v === null) {
      out[k] = v;
    } else {
      throw new RangeError(`payload.${k}: only flat string/number/boolean/null values are allowed`);
    }
  }
  return Object.freeze(out);
}
