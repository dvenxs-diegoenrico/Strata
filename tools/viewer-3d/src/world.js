// Builds the 3D volcanic-island diorama from the 2D pipeline's own data (island_layout.json + sprites.png atlas).
// World units: 1 unit = 1 tile = 24 texels. +x east, +z south, +y up. 2D map up (north) = -z.
import * as THREE from 'three';
import {
  solidVert, solidFrag, billboardFrag, propVert, emissiveVert, emissiveFrag, decalFrag,
} from './shaders.js';

export const TILE = 24;
const CORNERS = [[0, 0], [1, 0], [1, 1], [0, 1]];           // source-tile corners TL, TR, BR, BL (u right, v down)

// ---------------------------------------------------------------- atlas helper
export class Atlas {
  constructor(manifest, sheetFile, width, height) {
    this.w = width; this.h = height; this.byId = new Map();
    for (const a of manifest.assets) if (a.sheet === sheetFile) this.byId.set(a.id, a);
  }
  has(id) { return this.byId.has(id); }
  /** [u0, v0, du, dv] for a sub-rect (px inside the 24x24 sprite) of asset `id`. */
  rect(id, sub = [0, 0, TILE, TILE]) {
    const a = this.byId.get(id);
    if (!a) throw new Error(`atlas: unknown asset ${id}`);
    return [(a.x + sub[0]) / this.w, (a.y + sub[1]) / this.h, sub[2] / this.w, sub[3] / this.h];
  }
  px(id) { const a = this.byId.get(id); return [a.x, a.y]; }
}

// ---------------------------------------------------------------- mesh accumulator
// t8 cutaway tags, per vertex: [building index or -1, part, floor height]. Parts: 0 = always shown (steps, rubble),
// 1 = hidden when cut (roofs, chimneys, finials), 2 = walls/posts clamped to a low stub when cut, 3 = interior
// (shown ONLY when cut). The vertex shader reads uCut[building] (see shaders.js CUTAWAY).
export const PART = { keep: 0, roof: 1, wall: 2, interior: 3 };
const CUT_NONE = [-1, 0, 0];
class Mesher {
  constructor() { this.pos = []; this.nor = []; this.loc = []; this.rect = []; this.anim = []; this.cut = []; this.tag = CUT_NONE; }
  /** Quad p0..p3 with per-vertex local uv (l0..l3) sampling `rect` of the atlas. `anim` = animated-tile group or -1. */
  quad(p0, p1, p2, p3, n, l0, l1, l2, l3, rect, anim = -1) {
    const P = [p0, p1, p2, p3], L = [l0, l1, l2, l3];
    for (const i of [0, 1, 2, 0, 2, 3]) {
      this.pos.push(...P[i]); this.nor.push(...n); this.loc.push(...L[i]); this.rect.push(...rect); this.anim.push(anim);
      this.cut.push(...this.tag);
    }
  }
  geometry() {
    const g = new THREE.BufferGeometry();
    g.setAttribute('position', new THREE.Float32BufferAttribute(this.pos, 3));
    g.setAttribute('normal', new THREE.Float32BufferAttribute(this.nor, 3));
    g.setAttribute('aLocal', new THREE.Float32BufferAttribute(this.loc, 2));
    g.setAttribute('aRect', new THREE.Float32BufferAttribute(this.rect, 4));
    g.setAttribute('aAnim', new THREE.Float32BufferAttribute(this.anim, 1));
    g.setAttribute('aCut', new THREE.Float32BufferAttribute(this.cut, 3));
    g.computeBoundingSphere();
    return g;
  }
}
const norm = (v) => { const l = Math.hypot(...v); return v.map((c) => c / l); };

// ---------------------------------------------------------------- terrain heights (stepped blocks)
const BASE_H = { deep: 0.0, shallow: 0.5, sand: 1.1, grass: 1.5, forest: 1.9, fertile: 1.3, ash: 1.5, rock: 1.5, lava: 3.0, river: 1.1 };
// Every vertical cliff face samples the volcanic scree tile (never the top-surface texture turned sideways).
const CLIFF_TILE = 'terrain_highland_origins_scree-a_base';
const hash2 = (x, y, k) => { const v = Math.sin(x * 127.1 + y * 311.7 + k * 74.7) * 43758.5453; return v - Math.floor(v); };

export function cellHeight(layout, x, y) {
  const [W, H] = layout.size;
  if (x < 0 || y < 0 || x >= W || y >= H) return 0;
  const m = layout.materials[y][x];
  const kind = layout.cells[y * W + x][5];
  if (kind === 'bridge') return 1.5;
  let h = BASE_H[m] ?? 1.5;
  if (m === 'rock' || m === 'ash') {                         // stepped volcanic ridges, terraced in 0.5 units
    const d = Math.hypot(x - layout.volcano[0], y - layout.volcano[1]);
    h = 1.5 + Math.max(0, 9 - d) * 0.5;
    if (m === 'rock' && (x * 7 + y * 13) % 5 === 0) h += 0.5;       // the peak cells (mountain tiles)
    h = Math.round(h * 2) / 2;
  }
  return h;
}

/** `animGroups`: Map(base tile id -> uniform slot) for tiles with an animation sequence (water, river, lava). */
export function buildTerrain(layout, atlas, animGroups = new Map()) {
  const [W, H] = layout.size;
  const hs = Array.from({ length: H }, (_, y) => Array.from({ length: W }, (_, x) => cellHeight(layout, x, y)));
  const m = new Mesher();
  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) {
      const h = hs[y][x];
      const cell = layout.cells[y * W + x];
      const uvc = cell.slice(1, 5);
      const tid = layout.tiles[cell[0]];
      const top = atlas.rect(tid);
      m.quad([x, h, y], [x + 1, h, y], [x + 1, h, y + 1], [x, h, y + 1], [0, 1, 0],
        CORNERS[uvc[0]], CORNERS[uvc[1]], CORNERS[uvc[2]], CORNERS[uvc[3]], top, animGroups.get(tid) ?? -1);
      const side = atlas.rect(CLIFF_TILE);
      const nh = (xx, yy) => (xx < 0 || yy < 0 || xx >= W || yy >= H ? 0 : hs[yy][xx]);
      const faces = [
        { n: [0, 0, -1], h2: nh(x, y - 1), q: (b) => [[x, h, y], [x + 1, h, y], [x + 1, b, y], [x, b, y]] },
        { n: [0, 0, 1], h2: nh(x, y + 1), q: (b) => [[x, h, y + 1], [x + 1, h, y + 1], [x + 1, b, y + 1], [x, b, y + 1]] },
        { n: [-1, 0, 0], h2: nh(x - 1, y), q: (b) => [[x, h, y], [x, h, y + 1], [x, b, y + 1], [x, b, y]] },
        { n: [1, 0, 0], h2: nh(x + 1, y), q: (b) => [[x + 1, h, y], [x + 1, h, y + 1], [x + 1, b, y + 1], [x + 1, b, y]] },
      ];
      faces.forEach((f, fi) => {
        if (f.h2 >= h) return;                                // hidden by the neighbour: no face
        const d = h - f.h2, [p0, p1, p2, p3] = f.q(f.h2);
        const ou = hash2(x, y, fi), ov = hash2(y, x, fi + 9);  // per-face offset: rock strata never line up cell to cell
        m.quad(p0, p1, p2, p3, f.n, [ou, ov], [1 + ou, ov], [1 + ou, d + ov], [ou, d + ov], side);   // 1 tile per unit
      });
    }
  }
  return { geometry: m.geometry(), heights: hs };
}

// ---------------------------------------------------------------- buildings: extruded prisms mapped with the 24x24 sprites
// Each style lists sprite sub-rects (px inside the 24x24 sprite): the wall (door + windows), a plain side-wall strip,
// and a patch of roof material. Transparent sprite texels are discarded, so scaffolds and roof holes become cut-outs.
const STYLE = {
  'house-a':    { w: 0.84, d: 0.66, wallH: 0.50, roof: 'gable', roofH: 0.42, wall: [3, 12, 18, 10], side: [3, 12, 2, 10], roofRect: [8, 7, 8, 3] },
  'house-b':    { w: 0.84, d: 0.66, wallH: 0.50, roof: 'gable', roofH: 0.40, wall: [3, 12, 18, 10], side: [3, 12, 2, 10], roofRect: [8, 8, 8, 3],
                  chimney: { dx: 0.22, dz: -0.10, w: 0.16, h: 0.38, rect: [15, 2, 3, 6] } },
  'house-c':    { w: 0.84, d: 0.66, wallH: 0.50, roof: 'gable', roofH: 0.42, wall: [3, 12, 18, 10], side: [3, 12, 2, 10], roofRect: [8, 7, 8, 3] },
  'house-d':    { w: 0.84, d: 0.66, wallH: 0.50, roof: 'gable', roofH: 0.40, wall: [3, 12, 18, 10], side: [3, 12, 2, 10], roofRect: [8, 8, 8, 3],
                  chimney: { dx: -0.30, dz: -0.10, w: 0.16, h: 0.46, rect: [3, 2, 3, 6] } },
  'market-a':   { w: 0.92, d: 0.56, wallH: 0.26, roof: 'awning', roofH: 0.46, wall: [3, 15, 18, 4], side: [3, 15, 2, 4], roofRect: [3, 5, 18, 4],
                  posts: [2, 10, 1, 6] },
  'workshop-a': { w: 0.88, d: 0.70, wallH: 0.50, roof: 'shed', roofH: 0.20, wall: [3, 12, 18, 10], side: [3, 12, 2, 10], roofRect: [2, 8, 20, 3],
                  chimney: { dx: -0.30, dz: -0.15, w: 0.16, h: 0.62, rect: [5, 2, 4, 9] } },
  'farm-a':     { w: 0.90, d: 0.76, wallH: 0.62, roof: 'gable', roofH: 0.46, wall: [3, 8, 18, 9], side: [3, 8, 2, 9], roofRect: [8, 3, 8, 4] },
  'civic-a':    { w: 0.92, d: 0.76, wallH: 0.62, roof: 'gable', roofH: 0.40, wall: [3, 11, 18, 9], side: [3, 11, 2, 9], roofRect: [8, 6, 8, 3],
                  steps: { h: 0.12, rect: [2, 20, 20, 2] }, finial: [11, 1, 2, 2] },
};

function box(m, cx, cz, y0, w, d, h, r) {
  const x0 = cx - w / 2, x1 = cx + w / 2, z0 = cz - d / 2, z1 = cz + d / 2, y1 = y0 + h;
  const L = [[0, 0], [1, 0], [1, 1], [0, 1]];
  if (r.front) m.quad([x0, y1, z1], [x1, y1, z1], [x1, y0, z1], [x0, y0, z1], [0, 0, 1], ...L, r.front);
  if (r.back) m.quad([x1, y1, z0], [x0, y1, z0], [x0, y0, z0], [x1, y0, z0], [0, 0, -1], ...L, r.back);
  if (r.left) m.quad([x0, y1, z1], [x0, y1, z0], [x0, y0, z0], [x0, y0, z1], [-1, 0, 0], ...L, r.left);
  if (r.right) m.quad([x1, y1, z0], [x1, y1, z1], [x1, y0, z1], [x1, y0, z0], [1, 0, 0], ...L, r.right);
  if (r.top) m.quad([x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1], [0, 1, 0], ...L, r.top);
}

function roofGable(m, cx, cz, yb, w, d, rh, rect) {
  const oh = 0.05, xl = cx - w / 2 - oh, xr = cx + w / 2 + oh, z0 = cz - d / 2 - oh, z1 = cz + d / 2 + oh, yr = yb + rh;
  const nl = norm([-rh, w / 2 + oh, 0]), nr = norm([rh, w / 2 + oh, 0]);
  m.quad([cx, yr, z0], [cx, yr, z1], [xl, yb, z1], [xl, yb, z0], nl, [0, 0], [1, 0], [1, 1], [0, 1], rect);
  m.quad([cx, yr, z1], [cx, yr, z0], [xr, yb, z0], [xr, yb, z1], nr, [0, 0], [1, 0], [1, 1], [0, 1], rect);
  for (const [z, nz] of [[z1, 1], [z0, -1]]) {                // gable ends
    m.quad([cx, yr, z], [cx, yr, z], [cx + w / 2, yb, z], [cx - w / 2, yb, z], [0, 0, nz], [0.5, 0], [0.5, 0], [1, 1], [0, 1], rect);
  }
}

function roofShed(m, cx, cz, yHigh, yLow, w, d, rect) {      // single slope falling toward the front (+z)
  const oh = 0.04, x0 = cx - w / 2 - oh, x1 = cx + w / 2 + oh, z0 = cz - d / 2, z1 = cz + d / 2 + oh;
  const n = norm([0, z1 - z0, yHigh - yLow]);
  m.quad([x0, yHigh, z0], [x1, yHigh, z0], [x1, yLow, z1], [x0, yLow, z1], n, [0, 0], [1, 0], [1, 1], [0, 1], rect);
}

/** Returns { geometry, emitters }: emitters are chimney tops (and smouldering ruins) for the smoke particles. */
export function buildBuildings(layout, atlas) {
  const m = new Mesher();
  const emitters = [];
  const R = (id, sub) => atlas.rect(id, sub);
  const inner = new Mesher();                                   // t8 interiors (placeholders until interior art exists)
  layout.buildings.forEach((b, bi) => {
    const st = STYLE[b.variant];
    const id = b.sprites[b.state];
    const cx = b.x + 0.5, cz = b.y + 0.5, g = cellHeight(layout, b.x, b.y);
    const tag = (part, base = g) => { m.tag = [bi, part, base]; };
    tag(PART.keep);
    if (st.steps && b.state !== 'construction') {
      const sr = R(b.sprites.intact, st.steps.rect);
      box(m, cx, cz, g, 1.0, 0.92, st.steps.h, { front: sr, back: sr, left: sr, right: sr, top: sr });
    }
    const y0 = g + (st.steps && b.state !== 'construction' ? st.steps.h : 0);
    if (b.state === 'construction') {                           // open timber frame on a stone footing
      const foot = R(id, [2, 20, 20, 2]);
      box(m, cx, cz, g, st.w + 0.08, st.d + 0.08, 0.14, { front: foot, back: foot, left: foot, right: foot, top: foot });
      const frame = R(id, [3, 8, 18, 12]), fside = R(id, [3, 8, 2, 12]);
      tag(PART.wall, g + 0.14);
      box(m, cx, cz, g + 0.14, st.w, st.d, 0.62, { front: frame, back: frame, left: fside, right: fside });
      return;
    }
    const wall = R(id, st.wall), side = R(id, st.side), roof = R(id, st.roofRect);
    tag(PART.wall, y0);
    box(m, cx, cz, y0, st.w, st.d, st.wallH, { front: wall, back: wall, left: side, right: side });
    const yb = y0 + st.wallH;
    buildInterior(inner, atlas, bi, b, st, cx, cz, y0);
    tag(PART.roof, y0);
    if (st.roof === 'gable') roofGable(m, cx, cz, yb, st.w, st.d, st.roofH, roof);
    else if (st.roof === 'shed') roofShed(m, cx, cz, yb + st.roofH, yb, st.w, st.d, roof);
    else if (st.roof === 'awning') {
      roofShed(m, cx, cz, yb + st.roofH, yb + st.roofH * 0.55, st.w, st.d + 0.1, roof);
      const post = R(id, st.posts);
      tag(PART.wall, y0);
      for (const sx of [-1, 1]) for (const sz of [-1, 1]) {
        box(m, cx + sx * (st.w / 2 - 0.02), cz + sz * (st.d / 2 + 0.03), y0, 0.05, 0.05, st.roofH + st.wallH * 0.9,
          { front: post, back: post, left: post, right: post });
      }
    }
    tag(PART.roof, y0);
    if (st.chimney) {
      const c = st.chimney, cr = R(id, c.rect);
      box(m, cx + c.dx, cz + c.dz, yb, c.w, c.w, c.h + st.roofH * 0.7, { front: cr, back: cr, left: cr, right: cr, top: cr });
      if (b.state === 'intact') emitters.push({ x: cx + c.dx, y: yb + c.h + st.roofH * 0.7, z: cz + c.dz, kind: 'chimney' });
    }
    if (st.finial) {
      const fr = R(id, st.finial);
      box(m, cx, cz, yb + st.roofH, 0.08, 0.08, 0.18, { front: fr, back: fr, left: fr, right: fr, top: fr });
    }
    tag(PART.keep);
    if (b.state === 'damaged') {                                // rubble: scree blocks + a fallen beam
      const rub = R('terrain_highland_origins_scree-a_base', [4, 4, 8, 8]);
      const beam = R(id, [16, 18, 4, 1]);
      box(m, cx + 0.42, cz + 0.30, g, 0.20, 0.16, 0.12, { front: rub, back: rub, left: rub, right: rub, top: rub });
      box(m, cx - 0.40, cz + 0.36, g, 0.14, 0.12, 0.08, { front: rub, back: rub, left: rub, right: rub, top: rub });
      box(m, cx + 0.12, cz + 0.42, g, 0.34, 0.05, 0.05, { front: beam, back: beam, left: beam, right: beam, top: beam });
      emitters.push({ x: cx - 0.05, y: y0 + st.wallH * 0.8, z: cz, kind: 'ruin' });      // the ruin still smoulders
    }
  });
  return { geometry: m.geometry(), interior: inner.geometry(), emitters };
}

// ---------------------------------------------------------------- t4: forest canopy + field furrows (volume)
// Forest cells were flat leafy blocks; fields were flat soil. Both now carry stepped geometry built from their OWN tile
// textures (no new art): forest cells grow 1-3 canopy masses in 1/8-unit height steps (lit tops, shaded sides, ink
// silhouettes from the outline pass, real cast shadows), kept clear of the scatter props' feet; fertile cells get
// 2-texel furrow ridges on the 4px row rhythm of the fertile tile. `seasonRect` lets t7 swap the furrow tops.
const FOREST_TOP = 'vegetation_woodland_origins_forest-a_base', FOREST_SIDE = 'vegetation_woodland_origins_forest-b_base';
const FIELD = 'terrain_farmland_village_fertile-a_base';
export function buildVolumes(layout, atlas) {
  const [W, H] = layout.size, mat = layout.materials, m = new Mesher();
  const feet = (layout.props || []).map((p) => [p.x, p.y]);
  let canopies = 0;
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    if (mat[y][x] !== 'forest') continue;
    const g = cellHeight(layout, x, y), n = 1 + Math.floor(hash2(x, y, 1) * 3);
    for (let k = 0; k < n; k++) {
      const w = 0.42 + hash2(x, y, 10 + k) * 0.34, d = 0.42 + hash2(y, x, 20 + k) * 0.34;
      const cx = x + 0.5 + (hash2(x, y, 30 + k) - 0.5) * (1 - w) * 0.9, cz = y + 0.5 + (hash2(y, x, 40 + k) - 0.5) * (1 - d) * 0.9;
      if (feet.some(([fx, fz]) => Math.abs(fx - cx) < w / 2 + 0.12 && Math.abs(fz - cz) < d / 2 + 0.12)) continue;
      const h = (2 + Math.floor(hash2(x, y, 50 + k) * 3)) / 8;                      // 0.25 / 0.375 / 0.5
      const ox = Math.floor(hash2(x, y, 60 + k) * 12), oy = Math.floor(hash2(y, x, 70 + k) * 12);
      const top = atlas.rect(FOREST_TOP, [ox, oy, 12, 12]), side = atlas.rect(FOREST_SIDE, [ox, 12, 12, 8]);
      box(m, cx, cz, g, w, d, h, { front: side, back: side, left: side, right: side, top });
      canopies++;
    }
  }
  return { canopy: m.geometry(), canopies };
}

// t7: what the furrow ridges carry each season (texture patch, ridge height in texels). Placeholders built from
// existing tiles until the pipeline ships seasonal crop art (contract in docs/ART_BIBLE.md).
export const SEASONS = ['spring', 'summer', 'autumn', 'winter'];
const CROP = {
  spring: ['terrain_farmland_village_fertile-b_base', (r) => [0, r * 4, 24, 2], 2],      // sprouts
  summer: ['terrain_woodland_origins_meadow-a_base', (r) => [0, r * 4, 24, 3], 3],       // standing green crop
  autumn: ['prop_terraced_village_haystack-a_intact', () => [5, 15, 12, 2], 3],          // ripe straw
  winter: [FIELD, (r) => [0, r * 4, 24, 2], 1],                                          // bare soil (snow on top)
};
export function buildCrops(layout, atlas, season = 'summer') {
  const [W, H] = layout.size, mat = layout.materials, m = new Mesher();
  const real = (r) => `terrain_farmland_village_fertile-a_${season}`;                  // pipeline seasonal tile, if any
  const [id, sub, ht] = atlas.has(real()) ? [real(), (r) => [0, r * 4, 24, 2], CROP[season][2]] : CROP[season];
  let ridges = 0;
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    if (mat[y][x] !== 'fertile') continue;
    const g = cellHeight(layout, x, y);
    for (let r = 0; r < 6; r++) {                              // one ridge per 4-px soil row of the fertile tile
      const rr = atlas.rect(id, sub(r));
      box(m, x + 0.5, y + (r * 4 + 2) / 24, g, 0.94, 2 / 24, ht / 24, { front: rr, back: rr, left: rr, right: rr, top: rr });
      ridges++;
    }
  }
  return { geometry: m.geometry(), ridges, placeholder: id !== real() };
}

// ---------------------------------------------------------------- t8: interiors (viewer side)
// Furniture per building type, as small boxes. Each piece uses the pipeline's interior sprite when it exists
// (contract: prop_<culture>_<era>_<piece>-a_intact, see docs/ART_BIBLE.md) and otherwise a PLACEHOLDER patch of art
// that already exists: packed-earth floor (road), crate planks (table, shelves, counter), haystack straw (bed) and lava
// embers for the hearth (lava_hot is self-lit, so hearths glow at night through the cut walls).
const INTERIOR = {
  house: [['bed', -0.20, -0.12, 0.30, 0.20, 0.08], ['table', 0.16, 0.06, 0.20, 0.16, 0.12], ['hearth', -0.24, 0.16, 0.14, 0.12, 0.10]],
  market: [['counter', 0, 0.06, 0.60, 0.12, 0.12], ['crate', -0.30, -0.12, 0.14, 0.14, 0.14], ['crate', 0.30, -0.12, 0.14, 0.14, 0.10]],
  workshop: [['bench', 0.10, -0.12, 0.40, 0.14, 0.12], ['hearth', -0.26, 0.10, 0.18, 0.18, 0.14], ['crate', 0.30, 0.16, 0.14, 0.14, 0.12]],
  farm: [['bed', -0.22, -0.18, 0.34, 0.24, 0.10], ['crate', 0.24, 0.10, 0.18, 0.18, 0.16], ['crate', 0.26, -0.18, 0.14, 0.14, 0.10]],
  civic: [['table', 0, -0.10, 0.44, 0.18, 0.12], ['bench', 0, 0.16, 0.50, 0.08, 0.08], ['hearth', -0.32, -0.20, 0.12, 0.12, 0.10]],
};
const PLACEHOLDER = {
  floor: ['terrain_riverine_village_road-ns_intact', [2, 2, 20, 20]],
  table: ['prop_harbor_town_crate-a_intact', [6, 12, 10, 8]], bench: ['prop_harbor_town_crate-a_intact', [6, 12, 10, 4]],
  counter: ['prop_harbor_town_crate-a_intact', [6, 12, 10, 8]], crate: ['prop_harbor_town_crate-a_intact', [6, 12, 10, 8]],
  bed: ['prop_terraced_village_haystack-a_intact', [5, 15, 12, 4]], hearth: ['terrain_volcanic_origins_lava-a_base', [0, 0, 12, 12]],
};
export const interiorStats = { pieces: 0, placeholders: 0, real: 0 };
function interiorRect(atlas, piece, culture, era) {
  const real = `prop_${culture}_${era}_${piece}-a_intact`;
  interiorStats.pieces++;
  if (atlas.has(real)) { interiorStats.real++; return atlas.rect(real); }
  interiorStats.placeholders++;
  const [pid, sub] = PLACEHOLDER[piece];
  return atlas.rect(pid, sub);
}
function buildInterior(m, atlas, bi, b, st, cx, cz, y0) {
  const kind = b.variant.split('-')[0];
  const [, culture, era] = b.sprites.intact.split('_');
  m.tag = [bi, PART.interior, y0];
  const fl = interiorRect(atlas, 'floor', culture, era), hw = st.w / 2 - 0.02, hd = st.d / 2 - 0.02;
  m.quad([cx - hw, y0 + 0.01, cz - hd], [cx + hw, y0 + 0.01, cz - hd], [cx + hw, y0 + 0.01, cz + hd], [cx - hw, y0 + 0.01, cz + hd],
    [0, 1, 0], [0, 0], [1, 0], [1, 1], [0, 1], fl);
  for (const [piece, dx, dz, w, d, h] of INTERIOR[kind] || INTERIOR.house) {
    const r = interiorRect(atlas, piece, culture, era);
    box(m, cx + dx * st.w, cz + dz * st.d, y0 + 0.01, w * st.w, d * st.d, h, { front: r, back: r, left: r, right: r, top: r });
  }
}

// ---------------------------------------------------------------- lanterns: posts, lamps and emissive ground decals
// No THREE.PointLight and no per-fragment lantern loop: each lantern's glow is two flat blended discs on the ground.
export function buildLanterns(layout, scene, lampUniforms, brass) {
  const post = new THREE.ShaderMaterial({ vertexShader: emissiveVert, fragmentShader: emissiveFrag, uniforms: { uColor: { value: new THREE.Color(0x4b3626) } } });
  const lamp = new THREE.ShaderMaterial({ vertexShader: emissiveVert, fragmentShader: emissiveFrag, uniforms: lampUniforms });
  const decal = (radius, base) => {
    const mat = new THREE.ShaderMaterial({
      vertexShader: emissiveVert, fragmentShader: decalFrag, transparent: true, depthWrite: false,
      polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2,
      blending: THREE.CustomBlending, blendEquation: THREE.AddEquation,
      blendSrc: THREE.SrcAlphaFactor, blendDst: THREE.OneMinusSrcAlphaFactor,
      blendSrcAlpha: THREE.ZeroFactor, blendDstAlpha: THREE.OneFactor,      // keep the target's alpha (solid-geometry flag)
      uniforms: { uColor: { value: brass }, uAlpha: { value: 0 } },
    });
    return { mat, base, radius };
  };
  const rings = [decal(1.45, 0.16), decal(0.85, 0.20)];
  const geos = rings.map((r) => new THREE.CircleGeometry(r.radius, 20).rotateX(-Math.PI / 2));
  for (const [x, y] of layout.lanterns) {
    const g = cellHeight(layout, x, y), px = x + 0.18, pz = y + 0.18;
    const p = new THREE.Mesh(new THREE.BoxGeometry(0.06, 0.56, 0.06), post);
    p.position.set(px, g + 0.28, pz);
    const l = new THREE.Mesh(new THREE.BoxGeometry(0.15, 0.17, 0.15), lamp);
    l.position.set(px, g + 0.64, pz);
    scene.add(p, l);
    rings.forEach((r, i) => {
      const d = new THREE.Mesh(geos[i], r.mat);
      d.position.set(px, g + 0.02 + i * 0.004, pz);
      d.renderOrder = 2 + i; d.frustumCulled = false;
      scene.add(d);
    });
  }
  return rings;
}

// ---------------------------------------------------------------- scatter props: trees, shrubs, rocks, reeds, crates...
// Sprites come straight from manifest.json (ids listed in island_layout.json "props"), drawn as ONE instanced mesh.
export function buildProps(layout, atlas, atlasTex, normalTex, lighting) {
  const items = layout.props, n = items.length;
  const geo = new THREE.PlaneGeometry(1, 1);
  geo.translate(0, 0.5, 0);                                     // pivot at the feet
  const rects = new Float32Array(n * 4);
  items.forEach((p, i) => rects.set(atlas.rect(p.sprite), i * 4));
  geo.setAttribute('aRect', new THREE.InstancedBufferAttribute(rects, 4));
  const mat = new THREE.ShaderMaterial({
    vertexShader: propVert, fragmentShader: billboardFrag, side: THREE.DoubleSide,
    uniforms: { uAtlas: { value: atlasTex }, uNormals: { value: normalTex }, ...lighting },
  });
  const mesh = new THREE.InstancedMesh(geo, mat, n);
  mesh.frustumCulled = false;
  const ground = items.map((p) => cellHeight(layout, Math.floor(p.x), Math.floor(p.y)));
  const m4 = new THREE.Matrix4(), q = new THREE.Quaternion(), e = new THREE.Euler(0, 0, 0, 'YXZ');
  const pos = new THREE.Vector3(), sc = new THREE.Vector3();
  let key = '';
  /** Face the camera (yaw), lean back `tilt` toward the elevated camera, and undo foreshortening on the vertical axis. */
  mesh.userData.update = (az, elev, tilt) => {
    const k = `${az.toFixed(4)}|${elev.toFixed(4)}|${tilt}`;
    if (k === key) return;
    key = k;
    e.set(-tilt, az, 0, 'YXZ'); q.setFromEuler(e);
    const sy = 1 / Math.max(0.35, Math.cos(elev - tilt));
    items.forEach((p, i) => {
      pos.set(p.x, ground[i] + 0.01, p.y); sc.set(p.s, p.s * sy, p.s);
      mesh.setMatrixAt(i, m4.compose(pos, q, sc));
    });
    mesh.instanceMatrix.needsUpdate = true;
  };
  return mesh;
}

// ---------------------------------------------------------------- shared solid material
export function solidMaterial(atlasTex, lighting, glow, extra = {}) {
  return new THREE.ShaderMaterial({
    vertexShader: solidVert, fragmentShader: solidFrag, side: THREE.DoubleSide,
    uniforms: { uAtlas: { value: atlasTex }, ...lighting, ...glow, ...extra },
  });
}
