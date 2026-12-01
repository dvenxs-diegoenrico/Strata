import { SnapshotError } from '../snapshot/binary';
import type { BinaryReader, BinaryWriter } from '../snapshot/binary';
import { checkValue, createColumn, readValue, writeValue } from './columns';
import type { ColumnSpec, Columns } from './columns';

/** Named singleton values (world-level state), stored as length-1 typed arrays. */
export class ResourceStore<S extends ColumnSpec> {
  readonly columns: Columns<S>;
  private readonly names: readonly (keyof S & string)[];

  constructor(
    readonly name: string,
    readonly spec: S,
  ) {
    this.names = Object.keys(spec);
    const cols: Record<string, unknown> = {};
    for (const n of this.names) cols[n] = createColumn(spec[n]!, 1);
    this.columns = cols as Columns<S>;
  }

  get<K extends keyof S & string>(key: K): number {
    return (this.columns[key] as unknown as Float64Array)[0]!;
  }

  set<K extends keyof S & string>(key: K, value: number): void {
    checkValue(this.spec[key]!, value, `${this.name}.${key}`);
    (this.columns[key] as unknown as Float64Array)[0] = value;
  }

  write(w: BinaryWriter): void {
    w.str(this.name);
    for (const n of this.names)
      writeValue(w, this.spec[n]!, (this.columns[n] as unknown as Float64Array)[0]!);
  }

  read(r: BinaryReader): void {
    const name = r.str();
    if (name !== this.name)
      throw new SnapshotError(`resource name mismatch: '${name}' vs '${this.name}'`);
    for (const n of this.names)
      (this.columns[n] as unknown as Float64Array)[0] = readValue(r, this.spec[n]!);
  }
}
