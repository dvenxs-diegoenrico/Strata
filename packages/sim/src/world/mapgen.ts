import { RngStreams } from '../kernel/rng/streams';
import type { WorldData } from './dataSchemas';
import { hexDistance, hexNeighbors, hexWithin } from './hex';
import { fbm, hash2 } from './noise';

export interface TownSite {
  readonly index: number;
  readonly tile: number;
  readonly col: number;
  readonly row: number;
  /** Sum of floor(fertility * grainPermille / 1000) over the town's claimed tiles. */
  readonly landPoints: number;
  readonly coastal: boolean;
}

export interface MapData {
  readonly width: number;
  readonly height: number;
  readonly seaLevel: number;
  readonly elevation: Uint8Array;
  readonly temperature: Uint8Array;
  readonly rainfall: Uint8Array;
  /** 0 = ocean, 1.. = index into terrain.biomes + 1. */
  readonly biome: Uint8Array;
  readonly fertility: Uint8Array;
  /** 0 = unclaimed, else town index + 1. */
  readonly town: Uint8Array;
  readonly towns: readonly TownSite[];
}

const clamp = (v: number, lo: number, hi: number): number => Math.min(hi, Math.max(lo, v));

/**
 * Generates the whole map as a pure function of (seed, data). Integer arithmetic only:
 * noise -> island falloff -> sea level by quantile -> temperature/rain -> biomes -> fertility -> towns.
 */
export function generateMap(seed: number, data: WorldData): MapData {
  const m = data.world.map;
  const { width: W, height: H } = m;
  const N = W * H;
  const lo = seed % 4294967296;
  const hi = Math.floor(seed / 4294967296);
  const sub = (salt: number): number => hash2(lo, hi, salt, 0x6d617021);
  const [sElev, sTemp, sRain, sFert] = [sub(1), sub(2), sub(3), sub(4)] as const;

  // 1. elevation with an island falloff
  const raw = new Uint8Array(N);
  for (let i = 0; i < N; i++) {
    const col = i % W;
    const row = Math.floor(i / W);
    const dx = Math.floor((Math.abs(2 * col - (W - 1)) * 1000) / (W - 1));
    const dy = Math.floor((Math.abs(2 * row - (H - 1)) * 1000) / (H - 1));
    const d2 = Math.floor((dx * dx + dy * dy) / 1000); // 0..2000
    raw[i] = clamp(
      fbm(sElev, col, row, m.noiseCell, m.octaves) - Math.floor((d2 * m.islandFalloff) / 2000),
      0,
      255,
    );
  }

  // 2. sea level by quantile (histogram), so the land fraction is controlled
  const hist = new Uint32Array(256);
  for (let i = 0; i < N; i++) hist[raw[i]!]!++;
  const target = Math.floor((N * m.seaPercent) / 100);
  let seaLevel = 0;
  for (let acc = 0, v = 0; v < 256; v++) {
    acc += hist[v]!;
    seaLevel = v;
    if (acc >= target) break;
  }

  // 3-5. climate, biome, fertility
  const temperature = new Uint8Array(N);
  const rainfall = new Uint8Array(N);
  const biome = new Uint8Array(N);
  const fertility = new Uint8Array(N);
  const span = Math.max(1, 255 - seaLevel);
  const t = m.temperature;
  for (let i = 0; i < N; i++) {
    const col = i % W;
    const row = Math.floor(i / W);
    const land = raw[i]! > seaLevel;
    const h = land ? clamp(Math.floor(((raw[i]! - seaLevel) * 255) / span), 0, 255) : 0;
    const lat = Math.floor((Math.abs(2 * row - (H - 1)) * 1000) / (H - 1)); // 0 equator .. 1000 pole
    const base = t.equator - Math.floor(((t.equator - t.pole) * lat) / 1000);
    const wobble = Math.floor((fbm(sTemp, col, row, m.noiseCell * 2, 2) - 128) / 4);
    temperature[i] = clamp(base + wobble - Math.floor((t.lapse * h) / 255), 0, 255);
    rainfall[i] = fbm(sRain, col, row, m.noiseCell, m.octaves);
    if (!land) continue; // biome 0 = ocean, fertility 0
    const tt = temperature[i]!;
    const rr = rainfall[i]!;
    let idx = data.terrain.biomes.length - 1;
    for (let b = 0; b < data.terrain.biomes.length; b++) {
      const r = data.terrain.biomes[b]!;
      if (
        h >= r.height[0] &&
        h <= r.height[1] &&
        tt >= r.temperature[0] &&
        tt <= r.temperature[1] &&
        rr >= r.rainfall[0] &&
        rr <= r.rainfall[1]
      ) {
        idx = b;
        break;
      }
    }
    biome[i] = idx + 1;
    const jitter = Math.floor(
      ((fbm(sFert, col, row, Math.max(2, m.noiseCell >> 1), 2) - 128) * m.fertilityJitter) / 128,
    );
    fertility[i] = clamp(data.terrain.biomes[idx]!.fertility + jitter, 0, 100);
  }

  // 6. towns: greedy best-site selection by claimable land points, with minimum spacing
  const pts = new Uint16Array(N);
  for (let i = 0; i < N; i++) {
    if (biome[i]! > 0)
      pts[i] = Math.floor(
        (fertility[i]! * data.terrain.biomes[biome[i]! - 1]!.grainPermille) / 1000,
      );
  }
  const tc = m.towns;
  const score = new Uint32Array(N);
  for (let i = 0; i < N; i++) {
    if (biome[i]! === 0) continue;
    let s = 0;
    for (const j of hexWithin(i, tc.radius, W, H)) s += pts[j]!;
    score[i] = s;
  }
  const chosen: number[] = [];
  while (chosen.length < tc.count) {
    let best = -1;
    for (let i = 0; i < N; i++) {
      if (biome[i]! === 0 || score[i]! < tc.minLandPoints) continue;
      if (best >= 0 && score[i]! <= score[best]!) continue;
      if (chosen.some((c) => hexDistance(c, i, W) < tc.minSpacing)) continue;
      best = i;
    }
    if (best < 0) break;
    chosen.push(best);
  }

  // 7. claim tiles: each land tile within the radius belongs to its nearest town
  const town = new Uint8Array(N);
  const dist = new Uint8Array(N).fill(255);
  chosen.forEach((tile, k) => {
    for (const j of hexWithin(tile, tc.radius, W, H)) {
      if (biome[j]! === 0) continue;
      const d = hexDistance(tile, j, W);
      if (d < dist[j]!) {
        dist[j] = d;
        town[j] = k + 1;
      }
    }
  });
  const towns: TownSite[] = chosen.map((tile, k) => {
    let landPoints = 0;
    for (let j = 0; j < N; j++) if (town[j] === k + 1) landPoints += pts[j]!;
    const coastal = hexNeighbors(tile, W, H).some((n) => biome[n]! === 0);
    return { index: k, tile, col: tile % W, row: Math.floor(tile / W), landPoints, coastal };
  });

  return {
    width: W,
    height: H,
    seaLevel,
    elevation: raw,
    temperature,
    rainfall,
    biome,
    fertility,
    town,
    towns,
  };
}

/** Distinct town names: a seeded shuffle of all prefix+suffix combinations (pure function of the seed). */
export function townName(
  seed: number,
  index: number,
  names: { prefixes: readonly string[]; suffixes: readonly string[] },
): string {
  const all: string[] = [];
  for (const p of names.prefixes) for (const s of names.suffixes) all.push(p + s);
  const rng = new RngStreams(seed).stream('world.names');
  for (let i = all.length - 1; i > 0; i--) {
    const j = rng.nextInt(i + 1);
    const tmp = all[i]!;
    all[i] = all[j]!;
    all[j] = tmp;
  }
  const name = all[index];
  if (name === undefined) throw new RangeError(`no name for town ${index}`);
  return name;
}
