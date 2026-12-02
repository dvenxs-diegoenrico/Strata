// t2 / t6: water helpers. The open-sea swell and glints live in the solid shader (shaders.js SWELL / solidFrag);
// this module builds the shoreline foam strips (t6) and decides which animated tile groups are open sea.
import * as THREE from 'three';
import { foamVert, foamFrag } from './shaders.js';
import { cellHeight } from './world.js';

export const FOAM_WIDTH = 0.45;                 // how far the surf reaches out from the shore (tiles)
const SEA = new Set(['deep', 'shallow']);
const WET = new Set(['deep', 'shallow', 'river']);

/** groups (slot -> 1/0) whose tiles are open sea and may swell: coastal water only, never rivers or lava */
export function waterMask(groups, NANIM) {
  const m = new Array(NANIM).fill(0);
  for (const [id, slot] of groups) if (/^water_coastal_/.test(id)) m[slot] = 1;
  return m;
}

/** Foam strips along every sea cell edge that touches land. Returns a Mesh (or null if the island has no coast). */
export function buildFoam(layout, { lighting, palette, atlasTex, manifest, atlas, time }) {
  const [W, H] = layout.size, mat = layout.materials;
  const pos = [], shore = [];
  const quad = (P, S) => { for (const i of [0, 1, 2, 0, 2, 3]) { pos.push(...P[i]); shore.push(...S[i]); } };
  const land = (x, y) => x >= 0 && y >= 0 && x < W && y < H && !WET.has(mat[y][x]);
  let edges = 0;
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    if (!SEA.has(mat[y][x])) continue;
    const h = cellHeight(layout, x, y) + 0.06, w = FOAM_WIDTH;
    // [neighbour dx, dy] -> strip corners (along the shared edge, then out to sea); aShore = (along, out)
    if (land(x, y - 1)) { quad([[x, h, y], [x + 1, h, y], [x + 1, h, y + w], [x, h, y + w]], [[x, 0], [x + 1, 0], [x + 1, 1], [x, 1]]); edges++; }
    if (land(x, y + 1)) { quad([[x, h, y + 1], [x + 1, h, y + 1], [x + 1, h, y + 1 - w], [x, h, y + 1 - w]], [[x, 0], [x + 1, 0], [x + 1, 1], [x, 1]]); edges++; }
    if (land(x - 1, y)) { quad([[x, h, y], [x, h, y + 1], [x + w, h, y + 1], [x + w, h, y]], [[y, 0], [y + 1, 0], [y + 1, 1], [y, 1]]); edges++; }
    if (land(x + 1, y)) { quad([[x + 1, h, y], [x + 1, h, y + 1], [x + 1 - w, h, y + 1], [x + 1 - w, h, y]], [[y, 0], [y + 1, 0], [y + 1, 1], [y, 1]]); edges++; }
  }
  if (!edges) return null;
  const g = new THREE.BufferGeometry();
  g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3));
  g.setAttribute('aShore', new THREE.Float32BufferAttribute(shore, 2));
  // pipeline foam art, when it exists (contract in docs/ART_BIBLE.md): any time-driven sequence named *_foam-*
  const seq = (manifest.animations || []).find((s_) => /^effect_[a-z0-9-]+_[a-z0-9-]+_foam-[a-z0-9-]+$/.test(s_.name));
  const hex = (h) => new THREE.Vector3(parseInt(h.slice(1, 3), 16) / 255, parseInt(h.slice(3, 5), 16) / 255, parseInt(h.slice(5, 7), 16) / 255);
  const uniforms = {
    ...lighting, uTime: time, uWidth: { value: FOAM_WIDTH }, uFoam: { value: hex(palette.water_foam) }, uFoamLo: { value: hex(palette.water_shallow) },
    uAtlas: { value: atlasTex }, uUseAtlas: { value: seq ? 1 : 0 }, uFoamRect: { value: new THREE.Vector4(...(seq ? atlas.rect(seq.frames[0]) : [0, 0, 0, 0])) },
  };
  const m = new THREE.Mesh(g, new THREE.ShaderMaterial({ vertexShader: foamVert, fragmentShader: foamFrag, uniforms, side: THREE.DoubleSide,
    polygonOffset: true, polygonOffsetFactor: -1, polygonOffsetUnits: -1 }));
  m.frustumCulled = false;
  m.userData = { shadow: 'none', edges, sequence: seq ? seq.name : null,
    /** advance the pipeline foam sequence (no-op for the procedural placeholder) */
    tick(clock) { if (seq) uniforms.uFoamRect.value.set(...atlas.rect(seq.frames[Math.floor(clock * seq.fps) % seq.frames.length])); } };
  return m;
}
