/** Checked column read: `noUncheckedIndexedAccess` without `!` (lifecycle code may not use non-null assertions). */
export function at(column: ArrayLike<number>, index: number): number {
  const v = column[index];
  if (v === undefined) throw new RangeError(`column index ${index} out of range`);
  return v;
}

/** A named column of a store whose spec is a dynamic record (the lineage genes), checked to exist. */
export function colOf(
  columns: Readonly<Record<string, ArrayLike<number> | undefined>>,
  name: string,
): ArrayLike<number> {
  const c = columns[name];
  if (c === undefined) throw new RangeError(`no column '${name}'`);
  return c;
}
