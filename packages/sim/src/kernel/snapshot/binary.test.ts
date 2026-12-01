import { describe, expect, it } from 'vitest';
import { BinaryReader, BinaryWriter, SnapshotError } from './binary';

describe('Binary codec', () => {
  it('round-trips all primitive types little-endian', () => {
    const w = new BinaryWriter(4);
    w.u8(255)
      .u16(65535)
      .u32(4294967295)
      .i32(-5)
      .f32(1.5)
      .f64(-0.25)
      .f64(2 ** 52 + 1)
      .str('héllo')
      .bytes(new Uint8Array([9, 8]));
    const bytes = w.finish();
    expect(Array.from(bytes.subarray(1, 3))).toEqual([0xff, 0xff]);
    const r = new BinaryReader(bytes);
    expect([r.u8(), r.u16(), r.u32(), r.i32(), r.f32(), r.f64(), r.f64(), r.str()]).toEqual([
      255,
      65535,
      4294967295,
      -5,
      1.5,
      -0.25,
      2 ** 52 + 1,
      'héllo',
    ]);
    expect(Array.from(r.bytes(2))).toEqual([9, 8]);
    r.expectEnd();
  });
  it('is little-endian regardless of host', () => {
    expect(Array.from(new BinaryWriter().u32(0x01020304).finish())).toEqual([4, 3, 2, 1]);
  });
  it('rejects non-finite floats on write', () => {
    expect(() => new BinaryWriter().f64(NaN)).toThrow();
    expect(() => new BinaryWriter().f32(Infinity)).toThrow();
  });
  it('detects truncation and trailing bytes', () => {
    const bytes = new BinaryWriter().u32(1).finish();
    expect(() => new BinaryReader(bytes.subarray(0, 3)).u32()).toThrow(SnapshotError);
    const r = new BinaryReader(bytes);
    expect(() => r.expectEnd()).toThrow(SnapshotError);
  });
});
