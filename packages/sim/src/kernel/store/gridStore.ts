import { SnapshotError } from '../snapshot/binary';
import type { BinaryReader, BinaryWriter } from '../snapshot/binary';
import { checkValue, createColumn, readValue, writeValue } from './columns';
import type { ColumnSpec, Columns } from './columns';

/**
 * Dense, fixed-size typed-array grid (map tiles). Not entity-keyed: index = y * width + x.
 * Serialised in full (all cells, column by column) so the encoding is canonical.
 */
export class GridStore<S extends ColumnSpec> {
  readonly columns: Columns<S>;
  private readonly names: readonly (keyof S & string)[];

  constructor(
    readonly name: string,
    readonly spec: S,
    readonly size: number,
  ) {
    if (!Number.isInteger(size) || size < 1)
      throw new RangeError('grid size must be a positive integer');
    this.names = Object.keys(spec);
    const cols: Record<string, unknown> = {};
    for (const n of this.names) cols[n] = createColumn(spec[n]!, size);
    this.columns = cols as Columns<S>;
  }

  private check(i: number): void {
    if (!Number.isInteger(i) || i < 0 || i >= this.size)
      throw new RangeError(`${this.name}: cell ${i} out of range`);
  }

  get<K extends keyof S & string>(i: number, col: K): number {
    this.check(i);
    return (this.columns[col] as unknown as Float64Array)[i]!;
  }

  set<K extends keyof S & string>(i: number, col: K, value: number): void {
    this.check(i);
    checkValue(this.spec[col]!, value, `${this.name}.${col}`);
    (this.columns[col] as unknown as Float64Array)[i] = value;
  }

  write(w: BinaryWriter): void {
    w.str(this.name).u32(this.size);
    for (const n of this.names) {
      const col = this.columns[n] as unknown as Float64Array;
      for (let i = 0; i < this.size; i++) writeValue(w, this.spec[n]!, col[i]!);
    }
  }

  read(r: BinaryReader): void {
    const name = r.str();
    if (name !== this.name)
      throw new SnapshotError(`grid name mismatch: '${name}' vs '${this.name}'`);
    const size = r.u32();
    if (size !== this.size)
      throw new SnapshotError(`${this.name}: grid size mismatch (${size} vs ${this.size})`);
    for (const n of this.names) {
      const col = this.columns[n] as unknown as Float64Array;
      for (let i = 0; i < size; i++) col[i] = readValue(r, this.spec[n]!);
    }
  }
}
