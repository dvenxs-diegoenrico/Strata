import type { BinaryReader, BinaryWriter } from '../snapshot/binary';

export type Dtype = 'u8' | 'i8' | 'u16' | 'i16' | 'u32' | 'i32' | 'f32' | 'f64';
export type ColumnSpec = Readonly<Record<string, Dtype>>;

interface TypedArrays {
  u8: Uint8Array;
  i8: Int8Array;
  u16: Uint16Array;
  i16: Int16Array;
  u32: Uint32Array;
  i32: Int32Array;
  f32: Float32Array;
  f64: Float64Array;
}
export type Column<D extends Dtype> = TypedArrays[D];
export type Columns<S extends ColumnSpec> = { readonly [K in keyof S]: Column<S[K]> };
export type ColumnValues<S extends ColumnSpec> = { readonly [K in keyof S]?: number };

const INT_RANGE: Record<string, readonly [number, number]> = {
  u8: [0, 255],
  i8: [-128, 127],
  u16: [0, 65535],
  i16: [-32768, 32767],
  u32: [0, 4294967295],
  i32: [-2147483648, 2147483647],
};

export const COLUMN_NAME_RE = /^[A-Za-z_][A-Za-z0-9_]*$/;

export function createColumn(dtype: Dtype, length: number): Column<Dtype> {
  switch (dtype) {
    case 'u8':
      return new Uint8Array(length);
    case 'i8':
      return new Int8Array(length);
    case 'u16':
      return new Uint16Array(length);
    case 'i16':
      return new Int16Array(length);
    case 'u32':
      return new Uint32Array(length);
    case 'i32':
      return new Int32Array(length);
    case 'f32':
      return new Float32Array(length);
    case 'f64':
      return new Float64Array(length);
  }
}

/** Throws unless v is representable in dtype (integers in range, floats finite). */
export function checkValue(dtype: Dtype, v: number, what: string): void {
  const range = INT_RANGE[dtype];
  if (range !== undefined) {
    if (!Number.isInteger(v) || v < range[0] || v > range[1]) {
      throw new RangeError(`${what}: ${String(v)} is not a valid ${dtype}`);
    }
  } else if (!Number.isFinite(v)) {
    throw new RangeError(`${what}: ${String(v)} is not finite`);
  }
}

export function writeValue(w: BinaryWriter, dtype: Dtype, v: number): void {
  switch (dtype) {
    case 'u8':
      w.u8(v);
      return;
    case 'i8':
      w.i8(v);
      return;
    case 'u16':
      w.u16(v);
      return;
    case 'i16':
      w.i16(v);
      return;
    case 'u32':
      w.u32(v);
      return;
    case 'i32':
      w.i32(v);
      return;
    case 'f32':
      w.f32(v);
      return;
    case 'f64':
      w.f64(v);
      return;
  }
}

export function readValue(r: BinaryReader, dtype: Dtype): number {
  switch (dtype) {
    case 'u8':
      return r.u8();
    case 'i8':
      return r.i8();
    case 'u16':
      return r.u16();
    case 'i16':
      return r.i16();
    case 'u32':
      return r.u32();
    case 'i32':
      return r.i32();
    case 'f32':
      return r.f32();
    case 'f64':
      return r.f64();
  }
}
