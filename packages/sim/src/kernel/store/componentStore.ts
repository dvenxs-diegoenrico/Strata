import { idGen, idIndex, makeId } from '../entity/entityId';
import type { EntityId } from '../entity/entityId';
import type { EntityAllocator } from '../entity/allocator';
import { SnapshotError } from '../snapshot/binary';
import type { BinaryReader, BinaryWriter } from '../snapshot/binary';
import { Bitset } from './bitset';
import { checkValue, createColumn, readValue, writeValue } from './columns';
import type { ColumnSpec, ColumnValues, Columns } from './columns';

/**
 * Structure-of-arrays component store, direct-indexed by entity index.
 * - Iteration is always ascending by index (independent of add/remove history).
 * - Slots are zeroed on removal so the serialised state depends only on logical content.
 * - Per-slot generation rejects stale ids. Structural changes during iteration throw.
 * Hot paths read/write `columns.<name>[index]` directly (no per-call validation).
 */
export class ComponentStore<S extends ColumnSpec> {
  readonly columns: Columns<S>;
  private readonly names: readonly (keyof S & string)[];
  private readonly present: Bitset;
  private readonly gens: Uint32Array;
  private live = 0;
  private iterating = 0;

  constructor(
    readonly name: string,
    readonly spec: S,
    private readonly alloc: EntityAllocator,
  ) {
    this.names = Object.keys(spec);
    const cols: Record<string, unknown> = {};
    for (const n of this.names) cols[n] = createColumn(spec[n]!, alloc.capacity);
    this.columns = cols as Columns<S>;
    this.present = new Bitset(alloc.capacity);
    this.gens = new Uint32Array(alloc.capacity);
  }

  get count(): number {
    return this.live;
  }

  has(id: number): boolean {
    if (!Number.isSafeInteger(id) || id < 0) return false;
    const i = idIndex(id);
    return i < this.alloc.capacity && this.present.has(i) && this.gens[i] === idGen(id);
  }

  hasIndex(index: number): boolean {
    return this.present.has(index);
  }

  /** The id of the entity stored at a present index. */
  idAt(index: number): EntityId {
    return makeId(index, this.gens[index]!);
  }

  add(id: EntityId, init?: ColumnValues<S>): void {
    this.assertNotIterating('add');
    if (!this.alloc.isAlive(id))
      throw new RangeError(`${this.name}.add: entity ${id} is not alive`);
    const i = idIndex(id);
    if (this.present.has(i)) throw new RangeError(`${this.name}.add: entity ${id} already present`);
    this.present.set(i);
    this.gens[i] = idGen(id);
    this.live++;
    if (init !== undefined) {
      for (const n of this.names) {
        const v = init[n];
        if (v !== undefined) {
          checkValue(this.spec[n]!, v, `${this.name}.${n}`);
          (this.columns[n] as unknown as Float64Array)[i] = v;
        }
      }
    }
  }

  /** Removes the entity if present with this exact generation. Returns whether anything was removed. */
  remove(id: number): boolean {
    this.assertNotIterating('remove');
    if (!this.has(id)) return false;
    this.clearSlot(idIndex(id));
    return true;
  }

  removeIndex(index: number): boolean {
    this.assertNotIterating('removeIndex');
    if (!this.present.has(index)) return false;
    this.clearSlot(index);
    return true;
  }

  private clearSlot(i: number): void {
    this.present.clear(i);
    this.gens[i] = 0;
    this.live--;
    for (const n of this.names) (this.columns[n] as unknown as Float64Array)[i] = 0;
  }

  get<K extends keyof S & string>(id: EntityId, col: K): number {
    this.assertHas(id, 'get');
    return (this.columns[col] as unknown as Float64Array)[idIndex(id)]!;
  }

  set<K extends keyof S & string>(id: EntityId, col: K, value: number): void {
    this.assertHas(id, 'set');
    checkValue(this.spec[col]!, value, `${this.name}.${col}`);
    (this.columns[col] as unknown as Float64Array)[idIndex(id)] = value;
  }

  /** Ascending index order. Structural mutation of this store inside fn throws. */
  forEachIndex(fn: (index: number) => void): void {
    this.iterating++;
    try {
      this.present.forEachSet(fn);
    } finally {
      this.iterating--;
    }
  }

  forEach(fn: (id: EntityId, index: number) => void): void {
    this.forEachIndex((i) => fn(makeId(i, this.gens[i]!), i));
  }

  private assertHas(id: number, op: string): void {
    if (!this.has(id))
      throw new RangeError(
        `${this.name}.${op}: entity ${id} not present (dead, stale or never added)`,
      );
  }
  private assertNotIterating(op: string): void {
    if (this.iterating > 0)
      throw new RangeError(`${this.name}.${op}: structural change during iteration`);
  }

  /** Canonical serialisation: live entries only, ascending index. */
  write(w: BinaryWriter): void {
    w.str(this.name).u32(this.live);
    this.present.forEachSet((i) => {
      w.u32(i).u32(this.gens[i]!);
      for (const n of this.names)
        writeValue(w, this.spec[n]!, (this.columns[n] as unknown as Float64Array)[i]!);
    });
  }

  read(r: BinaryReader): void {
    if (this.live !== 0) throw new SnapshotError(`${this.name}.read: store must be empty`);
    const name = r.str();
    if (name !== this.name)
      throw new SnapshotError(`store name mismatch: '${name}' vs '${this.name}'`);
    const n = r.u32();
    let prev = -1;
    for (let k = 0; k < n; k++) {
      const i = r.u32();
      const g = r.u32();
      if (i <= prev || i >= this.alloc.capacity)
        throw new SnapshotError(`${this.name}: bad entry index ${i}`);
      if (!this.alloc.isIndexAlive(i) || this.alloc.generationAt(i) !== g) {
        throw new SnapshotError(`${this.name}: entry ${i} does not match a live entity`);
      }
      prev = i;
      this.present.set(i);
      this.gens[i] = g;
      this.live++;
      for (const c of this.names)
        (this.columns[c] as unknown as Float64Array)[i] = readValue(r, this.spec[c]!);
    }
  }

  /** Debug/test invariant check. */
  assertConsistent(): void {
    if (this.present.popcount() !== this.live)
      throw new Error(`${this.name}: live count != bitset popcount`);
    for (let i = 0; i < this.alloc.capacity; i++) {
      if (this.present.has(i)) {
        if (!this.alloc.isIndexAlive(i) || this.alloc.generationAt(i) !== this.gens[i]) {
          throw new Error(`${this.name}: slot ${i} holds a dead or stale entity`);
        }
      } else {
        for (const n of this.names) {
          if ((this.columns[n] as unknown as Float64Array)[i] !== 0)
            throw new Error(`${this.name}.${n}[${i}] not zeroed`);
        }
      }
    }
  }
}
