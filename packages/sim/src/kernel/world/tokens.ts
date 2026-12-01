import { COLUMN_NAME_RE } from '../store/columns';
import type { ColumnSpec } from '../store/columns';
import { isValidStreamName } from '../rng/streams';

export interface StoreToken<S extends ColumnSpec = ColumnSpec> {
  readonly kind: 'store';
  readonly name: string;
  readonly spec: S;
}
export interface ResourceToken<S extends ColumnSpec = ColumnSpec> {
  readonly kind: 'resource';
  readonly name: string;
  readonly spec: S;
}
export interface GridToken<S extends ColumnSpec = ColumnSpec> {
  readonly kind: 'grid';
  readonly name: string;
  readonly spec: S;
  readonly size: number;
}
export type AnyToken = StoreToken | ResourceToken | GridToken;

function validate(name: string, spec: ColumnSpec): void {
  if (!isValidStreamName(name))
    throw new RangeError(`invalid name '${name}' (use [a-z][a-z0-9_.]*)`);
  const cols = Object.keys(spec);
  if (cols.length === 0) throw new RangeError(`'${name}' needs at least one column`);
  for (const c of cols)
    if (!COLUMN_NAME_RE.test(c)) throw new RangeError(`invalid column name '${c}' in '${name}'`);
}

/** Declares a component store. The token is both the schema entry and the typed access handle. */
export function defineStore<S extends ColumnSpec>(name: string, spec: S): StoreToken<S> {
  validate(name, spec);
  return Object.freeze({ kind: 'store', name, spec: Object.freeze({ ...spec }) });
}

export function defineResource<S extends ColumnSpec>(name: string, spec: S): ResourceToken<S> {
  validate(name, spec);
  return Object.freeze({ kind: 'resource', name, spec: Object.freeze({ ...spec }) });
}

/** Declares a dense fixed-size grid (e.g. map tiles). `size` is part of the schema and the snapshot signature. */
export function defineGrid<S extends ColumnSpec>(
  name: string,
  spec: S,
  size: number,
): GridToken<S> {
  validate(name, spec);
  if (!Number.isInteger(size) || size < 1)
    throw new RangeError(`grid '${name}' needs a positive integer size`);
  return Object.freeze({ kind: 'grid', name, spec: Object.freeze({ ...spec }) as S, size });
}
