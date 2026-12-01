import type { BinaryReader, BinaryWriter } from '../snapshot/binary';
import { SnapshotError } from '../snapshot/binary';
import { MAX_ENTITIES, MAX_GENERATION, idGen, idIndex, makeId } from './entityId';
import type { EntityId } from './entityId';

/**
 * Hands out generation-counted ids. Freed indices are reused FIFO with generation + 1, so a
 * stale id never resolves to a newer occupant of the same slot. Capacity is fixed.
 */
export class EntityAllocator {
  private readonly gens: Uint32Array;
  private readonly alive: Uint8Array;
  private readonly queue: Uint32Array; // ring buffer of freed indices
  private head = 0;
  private freeCount = 0;
  private nextFresh = 0;
  private live = 0;

  constructor(readonly capacity: number) {
    if (!Number.isInteger(capacity) || capacity < 1 || capacity > MAX_ENTITIES)
      throw new RangeError('bad capacity');
    this.gens = new Uint32Array(capacity);
    this.alive = new Uint8Array(capacity);
    this.queue = new Uint32Array(capacity);
  }

  get aliveCount(): number {
    return this.live;
  }

  allocate(): EntityId {
    let index: number;
    if (this.freeCount > 0) {
      index = this.queue[this.head]!;
      this.head = (this.head + 1) % this.capacity;
      this.freeCount--;
    } else if (this.nextFresh < this.capacity) {
      index = this.nextFresh++;
    } else {
      throw new RangeError(`entity capacity (${this.capacity}) exhausted`);
    }
    this.alive[index] = 1;
    this.live++;
    return makeId(index, this.gens[index]!);
  }

  free(id: EntityId): void {
    if (!this.isAlive(id)) throw new RangeError(`free of dead or stale entity ${id}`);
    const index = idIndex(id);
    if (this.gens[index]! >= MAX_GENERATION)
      throw new RangeError(`generation exhausted at index ${index}`);
    this.alive[index] = 0;
    this.gens[index]!++;
    this.live--;
    this.queue[(this.head + this.freeCount) % this.capacity] = index;
    this.freeCount++;
  }

  isAlive(id: number): boolean {
    if (!Number.isSafeInteger(id) || id < 0) return false;
    const index = idIndex(id);
    return index < this.capacity && this.alive[index] === 1 && this.gens[index] === idGen(id);
  }

  isIndexAlive(index: number): boolean {
    return index >= 0 && index < this.capacity && this.alive[index] === 1;
  }

  /** The id currently associated with a slot (current generation). */
  idAt(index: number): EntityId {
    return makeId(index, this.gens[index]!);
  }

  generationAt(index: number): number {
    return this.gens[index]!;
  }

  /** Ascending index order. */
  forEachAlive(fn: (id: EntityId) => void): void {
    for (let i = 0; i < this.nextFresh; i++) if (this.alive[i] === 1) fn(makeId(i, this.gens[i]!));
  }

  write(w: BinaryWriter): void {
    w.u32(this.capacity).u32(this.nextFresh).u32(this.live).u32(this.freeCount);
    for (let k = 0; k < this.freeCount; k++) w.u32(this.queue[(this.head + k) % this.capacity]!);
    for (let i = 0; i < this.nextFresh; i++) w.u32(this.gens[i]!).u8(this.alive[i]!);
  }

  read(r: BinaryReader): void {
    const cap = r.u32();
    if (cap !== this.capacity)
      throw new SnapshotError(`entity capacity mismatch (${cap} vs ${this.capacity})`);
    const fresh = r.u32();
    const live = r.u32();
    const freeCount = r.u32();
    if (fresh > cap || freeCount > cap || live + freeCount !== fresh)
      throw new SnapshotError('corrupt allocator counts');
    this.gens.fill(0);
    this.alive.fill(0);
    this.queue.fill(0);
    this.head = 0;
    for (let k = 0; k < freeCount; k++) this.queue[k] = r.u32();
    let counted = 0;
    for (let i = 0; i < fresh; i++) {
      this.gens[i] = r.u32();
      const a = r.u8();
      if (a > 1) throw new SnapshotError('corrupt alive flag');
      this.alive[i] = a;
      counted += a;
    }
    if (counted !== live) throw new SnapshotError('allocator live count mismatch');
    this.nextFresh = fresh;
    this.freeCount = freeCount;
    this.live = live;
  }
}
