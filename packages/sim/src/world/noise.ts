/**
 * Integer-only value noise (no Math.sin/exp): identical on every JS engine.
 * Lattice values come from an integer hash; interpolation uses fixed-point smoothstep.
 */
export function hash2(seed: number, x: number, y: number, salt: number): number {
  let h =
    Math.imul(seed | 0, 0x9e3779b1) ^
    Math.imul(x | 0, 0x85ebca6b) ^
    Math.imul(y | 0, 0xc2b2ae35) ^
    Math.imul((salt | 0) + 1, 0x27d4eb2f);
  h ^= h >>> 15;
  h = Math.imul(h, 0x2c1b3c6d);
  h ^= h >>> 12;
  h = Math.imul(h, 0x297a2d39);
  h ^= h >>> 15;
  return h >>> 0;
}

const lattice = (seed: number, ix: number, iy: number, octave: number): number =>
  hash2(seed, ix, iy, octave) >>> 22; // 0..1023

/** Fixed-point smoothstep: t in 0..1023 -> 0..1024. */
const smooth = (t: number): number => Math.floor((t * t * (3072 - 2 * t)) / 1048576);
const lerp = (a: number, b: number, s: number): number => a + Math.floor(((b - a) * s) / 1024);

/** Single-octave value noise, 0..1023, for non-negative coordinates and cell size >= 1. */
export function valueNoise(
  seed: number,
  x: number,
  y: number,
  cell: number,
  octave: number,
): number {
  const ix = Math.floor(x / cell);
  const iy = Math.floor(y / cell);
  const sx = smooth(Math.floor(((x % cell) * 1024) / cell));
  const sy = smooth(Math.floor(((y % cell) * 1024) / cell));
  const top = lerp(lattice(seed, ix, iy, octave), lattice(seed, ix + 1, iy, octave), sx);
  const bottom = lerp(lattice(seed, ix, iy + 1, octave), lattice(seed, ix + 1, iy + 1, octave), sx);
  return lerp(top, bottom, sy);
}

/** Fractal noise: octaves halve the cell size and the weight. Result 0..255. */
export function fbm(seed: number, x: number, y: number, baseCell: number, octaves: number): number {
  let sum = 0;
  let weights = 0;
  for (let o = 0; o < octaves; o++) {
    const w = 1 << (octaves - 1 - o);
    sum += valueNoise(seed, x, y, Math.max(1, baseCell >> o), o) * w;
    weights += w;
  }
  return Math.min(255, Math.floor(sum / weights / 4));
}
