// Animation for the HD-2D diorama: one instanced sprite layer + the things that move on it.
// (Static scatter props — trees, shrubs, rocks — are world.js buildProps.)
//
// Everything here is driven by a single clock (seconds) that only advances while animation is playing, so a paused
// frame is fully deterministic (the smoke test steps the clock by hand).
//
//  * Walkers follow the road graph on C1-continuous curves (quadratic Beziers through cell midpoints), at constant
//    arc-length speed, with physically eased starts/stops (|accel| <= ACCEL). Their 4-frame walk cycle advances with
//    DISTANCE travelled (manifest: drive = "distance", stride_tiles), so feet never slide at any speed.
//  * Professions alternate idle/working, celebrators hop, boats ply lanes with eased turnarounds,
//    gulls circle (flap / glide), chimneys and the crater puff smoke through the 3-stage puff sequence.
import * as THREE from 'three';
import { spriteVert, spriteFrag } from './shaders.js';
import { cellHeight } from './world.js';

export const TEXEL = 1 / 24;            // one sprite texel in world units
const ACCEL = 7.0;                       // tiles / s^2: snappy but never a jump in velocity
const LANE = 0.17;                       // keep-right offset from the road centre line (tiles)
const BEND = 16;                         // arc-length samples per curve segment

// ---------------------------------------------------------------- instanced sprite layer
export class SpriteLayer {
  constructor(atlas, atlasTex, normalTex, lighting, max = 512) {
    this.atlas = atlas; this.max = max; this.n = 0; this.rects = new Map();
    const plane = new THREE.PlaneGeometry(1, 1); plane.translate(0, 0.5, 0);           // pivot at the feet
    const g = new THREE.InstancedBufferGeometry();
    g.index = plane.index;
    g.setAttribute('position', plane.attributes.position);
    g.setAttribute('uv', plane.attributes.uv);
    this.pos = new THREE.InstancedBufferAttribute(new Float32Array(max * 3), 3);
    this.rect = new THREE.InstancedBufferAttribute(new Float32Array(max * 4), 4);
    this.misc = new THREE.InstancedBufferAttribute(new Float32Array(max * 4), 4);
    for (const a of [this.pos, this.rect, this.misc]) a.setUsage(THREE.DynamicDrawUsage);
    g.setAttribute('iPos', this.pos); g.setAttribute('iRect', this.rect); g.setAttribute('iMisc', this.misc);
    g.instanceCount = 0;
    this.uniforms = {
      uAtlas: { value: atlasTex }, uNormals: { value: normalTex }, uRight: { value: new THREE.Vector3(1, 0, 0) },
      uUp: { value: new THREE.Vector3(0, 1, 0) }, uFacing: { value: new THREE.Vector3(0, 0, 1) }, uStretch: { value: 1 }, uTime: { value: 0 },
      uRes: { value: new THREE.Vector2(640, 360) }, ...lighting,
    };
    this.mesh = new THREE.Mesh(g, new THREE.ShaderMaterial({
      vertexShader: spriteVert, fragmentShader: spriteFrag, uniforms: this.uniforms, side: THREE.DoubleSide }));
    this.mesh.frustumCulled = false;
  }
  rectOf(id) {
    let r = this.rects.get(id);
    if (!r) { r = this.atlas.rect(id); this.rects.set(id, r); }
    return r;
  }
  /** Add an instance; returns its index. */
  add(id, x, y, z, { flip = 1, scale = 1, sway = 0, phase = 0 } = {}) {
    const i = this.n++;
    if (i >= this.max) throw new Error('SpriteLayer full');
    this.set(i, id, x, y, z, flip, scale, sway, phase);
    this.mesh.geometry.instanceCount = this.n;
    return i;
  }
  set(i, id, x, y, z, flip = 1, scale = 1, sway = this.misc.array[i * 4 + 2], phase = this.misc.array[i * 4 + 3]) {
    this.pos.array.set([x, y, z], i * 3);
    this.rect.array.set(this.rectOf(id), i * 4);
    this.misc.array.set([flip, scale, sway, phase], i * 4);
  }
  hide(i) { this.pos.array.set([0, -999, 0], i * 3); }
  commit() { this.pos.needsUpdate = this.rect.needsUpdate = this.misc.needsUpdate = true; }
}

/** Critically-damped spring (Game Programming Gems 4, "SmoothDamp"): position AND velocity stay continuous. */
export function smoothDamp(cur, goal, vel, smoothTime, dt) {
  if (dt <= 0) return [cur, vel];
  const omega = 2 / smoothTime, x = omega * dt, e = 1 / (1 + x + 0.48 * x * x + 0.235 * x * x * x);
  const change = cur - goal, temp = (vel + omega * change) * dt;
  return [goal + (change + temp) * e, (vel - omega * temp) * e];
}

// ---------------------------------------------------------------- road graph + smooth path following
const key = (x, y) => `${x},${y}`;

class RoadGraph {
  constructor(cells) {
    this.set = new Set(cells.map(([x, y]) => key(x, y)));
  }
  has(x, y) { return this.set.has(key(x, y)); }
  neighbours([x, y]) {
    return [[x + 1, y], [x - 1, y], [x, y + 1], [x, y - 1]].filter(([a, b]) => this.has(a, b));
  }
}

/** Quadratic Bezier from the midpoint of (a,b) to the midpoint of (b,c), control = centre of b. Straight when
 *  a,b,c are collinear; a rounded corner otherwise. Consecutive segments share end tangents -> C1-smooth path. */
class Segment {
  constructor(a, b, c) {
    const C = (p) => [p[0] + 0.5, p[1] + 0.5];
    const A = C(a), B = C(b), D = C(c);
    this.p0 = [(A[0] + B[0]) / 2, (A[1] + B[1]) / 2]; this.p1 = B; this.p2 = [(B[0] + D[0]) / 2, (B[1] + D[1]) / 2];
    this.lut = [0];
    let prev = this.p0, L = 0;
    for (let i = 1; i <= BEND; i++) {
      const p = this.at(i / BEND); L += Math.hypot(p[0] - prev[0], p[1] - prev[1]); this.lut.push(L); prev = p;
    }
    this.length = L;
  }
  at(t) {
    const u = 1 - t, { p0, p1, p2 } = this;
    return [u * u * p0[0] + 2 * u * t * p1[0] + t * t * p2[0], u * u * p0[1] + 2 * u * t * p1[1] + t * t * p2[1]];
  }
  tangent(t) {
    const { p0, p1, p2 } = this;
    const d = [2 * (1 - t) * (p1[0] - p0[0]) + 2 * t * (p2[0] - p1[0]), 2 * (1 - t) * (p1[1] - p0[1]) + 2 * t * (p2[1] - p1[1])];
    const l = Math.hypot(...d) || 1; return [d[0] / l, d[1] / l];
  }
  /** parameter t at arc length s (constant-speed motion along the curve) */
  tAt(s) {
    const L = this.lut; if (s <= 0) return 0; if (s >= this.length) return 1;
    let i = 1; while (L[i] < s) i++;
    return (i - 1 + (s - L[i - 1]) / (L[i] - L[i - 1])) / BEND;
  }
}

export class Walker {
  constructor(graph, start, seq, rng, layout) {
    this.g = graph; this.seq = seq; this.rng = rng; this.layout = layout;
    this.vmax = seq.speed_tiles * (0.92 + rng() * 0.2);        // swift stroll, slightly different per person
    this.stride = seq.stride_tiles;
    const nb = graph.neighbours(start);
    this.prev = [start[0] * 2 - nb[0][0], start[1] * 2 - nb[0][1]];   // virtual cell behind us -> first segment is straight
    this.cur = start; this.next = nb[0];
    this.seg = new Segment(this.prev, this.cur, this.next);
    this.s = this.seg.length * 0.5; this.v = 0; this.dist = rng() * this.stride; this.pause = 0.25 + rng() * 0.5;
    this.stopAtEnd = false; this.facing = 1;
    this.lat = null; this.h = null;
    this.update(0);
  }
  choose(opts) {
    // prefer going straight, so walkers stroll the street rather than dither at every crossing
    const dx = this.cur[0] - this.prev[0], dy = this.cur[1] - this.prev[1];
    const straight = opts.find(([x, y]) => x - this.cur[0] === dx && y - this.cur[1] === dy);
    if (straight && this.rng() < 0.7) return straight;
    return opts[Math.floor(this.rng() * opts.length)];
  }
  onward(cell, from) { return this.g.neighbours(cell).filter(([x, y]) => x !== from[0] || y !== from[1]); }
  /** current segment finished: step one cell along the road (turning about in place at a dead end) */
  advance() {
    this.prev = this.cur; this.cur = this.next;
    let opts = this.onward(this.cur, this.prev);
    if (!opts.length) {                                   // dead end ahead: we are standing (paused) at its edge
      [this.prev, this.cur] = [this.cur, this.prev];      // so reverse here: no instantaneous velocity flip
      opts = this.onward(this.cur, this.prev);
      if (!opts.length) opts = [this.prev];
    }
    this.next = this.choose(opts);
    this.seg = new Segment(this.prev, this.cur, this.next); this.s = 0;
    if (this.stopAtEnd) { this.pause = 0.6 + this.rng() * 1.4; this.v = 0; }
    // brake to a stop at the end of this segment if a dead end follows, or now and then to look around
    this.stopAtEnd = !this.onward(this.next, this.cur).length || this.rng() < 0.12;
  }
  update(dt) {
    // speed eases toward vmax with |a| <= ACCEL, and brakes (v^2 = 2 a d) to stop exactly at a planned stop
    let step = 0;
    if (this.pause > 0) {
      this.pause -= dt; this.v = 0;
    } else {
      const remain = this.stopAtEnd ? this.seg.length - this.s : Infinity;
      // `hold` (set from sim state: this person is not out and about this week) eases them to a standstill
      const target = this.hold ? 0 : Math.min(this.vmax, Math.sqrt(2 * ACCEL * Math.max(remain, 0)));
      const dv = target - this.v;
      this.v += Math.sign(dv) * Math.min(Math.abs(dv), ACCEL * dt);
      step = this.v * dt;
      // arrive: once the stop point is within this frame's travel, land on it exactly (v^2 = 2ad braking makes the
      // last steps shrink geometrically, so this triggers within a few frames and never lurches)
      if (this.stopAtEnd && remain <= Math.max(step, 1e-4)) { step = remain + 1e-6; this.v = 0; }
    }
    const latSpeed = this.latV ? Math.hypot(this.latV[0], this.latV[1]) : 0;
    this.dist += step + latSpeed * dt;                 // a side-step (lane change at a dead end) also walks
    this.moving = this.v > 0.12 || latSpeed > 0.12;
    while (step > 0) {
      const left = this.seg.length - this.s;
      if (step < left) { this.s += step; break; }
      step -= left;
      this.advance();
      if (this.pause > 0) break;
    }
    const t = this.seg.tAt(this.s), [px, pz] = this.seg.at(t), [tx, tz] = this.seg.tangent(t);
    // keep right; the lateral offset is low-pass filtered so the U-turn at a dead end is a quick side-step, not a pop
    const want = [-tz * LANE, tx * LANE];
    if (!this.lat) { this.lat = want; this.latV = [0, 0]; }
    for (const c of [0, 1]) [this.lat[c], this.latV[c]] = smoothDamp(this.lat[c], want[c], this.latV[c], 0.22, dt);
    this.x = px + this.lat[0]; this.z = pz + this.lat[1];
    const hy = cellHeight(this.layout, Math.floor(this.x), Math.floor(this.z));
    this.h = this.h == null ? hy : this.h + (hy - this.h) * (1 - Math.exp(-dt * 10));
    this.dir = [tx, tz];
  }
  /** sprite id for the current walk phase (idle when standing), in the current view direction (t5) */
  frame() {
    const seq = (this.views && this.views[this.view]) || this.seq;
    if (!this.moving) return seq.rest || this.seq.rest;
    const f = Math.floor((this.dist / this.stride) * 4) % seq.frames.length;
    return seq.frames[f];
  }
}

// ---------------------------------------------------------------- everything that moves
function mulberry(seed) {
  let a = seed >>> 0;
  return () => { a = (a + 0x6D2B79F5) >>> 0; let t = a; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
}

// ---------------------------------------------------------------- t5: view-relative walking direction
// Art Bible §07 asks for walking in 4-8 directions. Directions are relative to the CAMERA: moving toward the viewer
// shows the front cycle, away shows the back, across shows the side (authored facing screen-right; mirrored for left).
// Sequence names the viewer looks up in manifest.animations (contract in docs/ART_BIBLE.md):
//   <char>_walk  (front, exists)   <char>_walk-side   <char>_walk-back
// A missing view falls back to the front cycle (mirrored by screen direction): that is the PLACEHOLDER until the
// pipeline draws side/back frames. The choice has hysteresis so a diagonal walker does not flicker between views.
export const VIEWS = ['front', 'side', 'back'];
export function viewSequences(seqs, frontName) {
  const front = seqs.get(frontName);
  const out = { front };
  for (const v of ['side', 'back']) {
    const s_ = seqs.get(`${frontName}-${v}`);
    out[v] = s_ || null;
  }
  return out;
}
/** pick the view for heading (hx, hz) given the camera's horizontal right/forward vectors; `prev` adds hysteresis.
 *  Isometric convention: at the 45° diorama yaw every road runs diagonally on screen, so diagonal motion uses the
 *  front (toward the viewer) or back (away) cycle, mirrored for screen-left; the side cycle is for motion that is
 *  nearly screen-horizontal (camera turned onto a 0°/90° lattice angle). Hysteresis avoids flicker at the boundary. */
export function pickView(hx, hz, right, fwd, prev) {
  const side = hx * right.x + hz * right.z, away = hx * fwd.x + hz * fwd.z;
  const len = Math.hypot(side, away) || 1, a = Math.abs(away) / len;
  const sideLimit = prev === 'side' ? 0.45 : 0.30;             // |away| share under which motion counts as sideways
  const mirror = Math.abs(side) / len > 0.2 ? Math.sign(side) : 0;   // 0 = keep the current mirror (no jitter flips)
  if (a < sideLimit) return { view: 'side', mirror };
  if (Math.abs(away) / len < 0.12 && prev !== 'side') return { view: prev, mirror };
  return { view: away > 0 ? 'back' : 'front', mirror };
}

export class Life {
  constructor({ layout, manifest, layer, emitters }) {
    this.layout = layout; this.layer = layer; this.clock = 0;
    this.seqs = new Map((manifest.animations || []).map((s) => [s.name, s]));
    const graph = new RoadGraph(layout.road);
    const rng = mulberry(20261201);
    const els = layout.element_sprites;

    // villagers: walkers move along the road; everyone else animates in place
    this.walkers = []; this.people = [];
    for (const v of layout.villagers) {
      const walkSeq = this.seqs.get(v.sprite.replace(/_[a-z-]+$/, '_walk'));
      const y = cellHeight(layout, v.x, v.y) + 0.01;
      if (v.action.startsWith('walking') && walkSeq && graph.has(v.x, v.y)) {
        const w = new Walker(graph, [v.x, v.y], walkSeq, mulberry(v.x * 131 + v.y * 7 + 1), layout);
        w.views = viewSequences(this.seqs, walkSeq.name); w.view = 'front';
        w.i = layer.add(w.frame(), w.x, w.h + 0.01, w.z); w.id = v.id;
        this.walkers.push(w);
      } else {
        const i = layer.add(v.sprite, v.x + 0.5, y, v.y + 0.5);
        this.people.push({ i, v, y, phase: rng() * 6.28 });
      }
    }
    for (const p of layout.professions) {
      const seq = this.seqs.get(p.sprite.replace(/_idle$/, '_work'));
      const y = cellHeight(layout, p.x, p.y) + 0.01;
      const i = layer.add(p.sprite, p.x + 0.5, y, p.y + 0.5);
      this.people.push({ i, v: { ...p, action: 'working' }, y, seq, phase: rng() * 3 });
    }

    // boats + gulls
    this.boats = (layout.boats || []).map((b) => ({ ...b, i: layer.add(els.boat, b.a[0], 0, b.a[1]), facing: 1 }));
    const gullSeq = this.seqs.get(els.gull);
    this.gulls = (layout.gulls || []).map((g, k) => ({ ...g, seq: gullSeq, i: layer.add(gullSeq.frames[0], g.cx, g.alt, g.cy), phase: k * 2.1 }));

    // smoke: chimneys + smouldering ruins + the crater plume (scale 2 = still whole texels)
    this.smokeSeq = this.seqs.get(els.smoke);
    const [vx, vz] = layout.volcano;
    const sources = [...emitters, { x: vx + 0.5, y: cellHeight(layout, vx, vz) + 0.1, z: vz + 0.5, kind: 'crater' }];
    this.puffs = [];
    for (const [k, e] of sources.entries()) {
      const n = e.kind === 'crater' ? 6 : 3, life = e.kind === 'crater' ? 5.5 : 2.8;
      for (let j = 0; j < n; j++) {
        this.puffs.push({ e, life, off: j / n + k * 0.137, scale: e.kind === 'crater' ? 2 : 1,
          rise: e.kind === 'crater' ? 3.2 : 1.1, i: layer.add(this.smokeSeq.frames[0], e.x, e.y, e.z) });
      }
    }
    this.counts = { walkers: this.walkers.length, people: this.people.length + this.walkers.length,
      boats: this.boats.length, gulls: this.gulls.length, puffs: this.puffs.length, sprites: layer.n };
    this.update(0, new THREE.Vector3(1, 0, 0));
  }

  /** Sim bridge (docs/VIEW_BRIDGE.md): pose villager slot k (layout.villagers order) with one of its character's
   *  action sprites, e.g. 'eating'; null restores the layout pose. Unknown sprites fall back to the layout pose. */
  setVillagerAction(k, action) {
    const p = this.people[k];
    if (!p) return false;
    if (!action) { p.override = p.overrideAction = null; return true; }
    const id = p.v.sprite.replace(/_[a-z0-9-]+$/, `_${action}`);
    if (!this.layer.atlas.has(id)) { p.override = p.overrideAction = null; return false; }
    p.override = id; p.overrideAction = action;
    return true;
  }
  /** Advance the clock by dt (0 = just re-pose) and write every instance. `right`/`fwd` = camera axes (horizontal). */
  update(dt, right, fwd = new THREE.Vector3(0, 0, -1)) {
    this.clock += dt;
    const t = this.clock, L = this.layer;
    const face = (dx, dz, prev) => {                         // mirror by on-screen direction, with hysteresis (boats, gulls)
      const sx = dx * right.x + dz * right.z;
      return Math.abs(sx) > 0.25 ? Math.sign(sx) : prev;
    };
    const stats = { front: 0, side: 0, back: 0, placeholder: 0 };
    for (const w of this.walkers) {
      w.update(dt);
      if (w.v > 0.05) {
        const pv = pickView(w.dir[0], w.dir[1], right, fwd, w.view);
        w.view = pv.view;
        // real side art faces screen-right, so it mirrors for leftward motion; front/back placeholders mirror too
        if (pv.mirror) w.facing = pv.mirror;
      }
      stats[w.view]++;
      if (!w.views[w.view]) stats.placeholder++;
      L.set(w.i, w.frame(), w.x, w.h + 0.01, w.z, w.facing);
    }
    this.viewStats = stats;
    for (const p of this.people) {
      const { v } = p;
      let id = p.override ?? v.sprite, y = p.y;
      const action = p.overrideAction ?? v.action;
      if (p.seq && !p.override) {                             // professions: idle <-> working beat
        const f = Math.floor(t * p.seq.fps + p.phase) % p.seq.frames.length;
        id = p.seq.frames[f];
      } else if (action === 'celebrating') {                  // hop: 0 / 1 / 2 / 1 texels
        y += [0, 1, 2, 1, 0, 0][Math.floor(t * 9 + p.phase) % 6] * TEXEL;
      } else if (action === 'arguing' || action === 'socializing') {
        y += (Math.floor(t * 2.5 + p.phase) % 4 === 0 ? 1 : 0) * TEXEL;   // gesturing bob on the beat
      }
      L.set(p.i, id, v.x + 0.5, y, v.y + 0.5, 1);
    }
    for (const b of this.boats) {
      const len = Math.hypot(b.b[0] - b.a[0], b.b[1] - b.a[1]);
      const ph = (t * b.speed / len + b.phase) % 2, tri = ph < 1 ? ph : 2 - ph;
      const u = 0.5 - 0.5 * Math.cos(Math.PI * tri);         // eased: the boat slows to turn about at each end
      const x = b.a[0] + (b.b[0] - b.a[0]) * u, z = b.a[1] + (b.b[1] - b.a[1]) * u;
      const dir = ph < 1 ? 1 : -1;
      b.facing = face((b.b[0] - b.a[0]) * dir, (b.b[1] - b.a[1]) * dir, b.facing);
      const bob = (Math.floor(t * 1.6 + b.phase * 7) % 2) * TEXEL;
      L.set(b.i, 'prop_coastal_village_boat-a_base', x, -0.12 + bob, z, b.facing);
    }
    for (const g of this.gulls) {
      const a = t * g.speed / g.r * g.dir + g.phase;
      const x = g.cx + Math.cos(a) * g.r, z = g.cy + Math.sin(a) * g.r;
      const dx = -Math.sin(a) * g.dir, dz = Math.cos(a) * g.dir;
      const climbing = Math.sin(a * 2 + g.phase) > -0.2;       // flap while climbing, glide (wings down) otherwise
      const id = climbing ? g.seq.frames[Math.floor(t * g.seq.fps + g.phase) % 2] : g.seq.frames[1];
      const y = g.alt + Math.round(Math.sin(a * 2 + g.phase) * 6) * TEXEL;
      L.set(g.i, id, x, y, z, face(dx, dz, 1));
    }
    const fr = this.smokeSeq.frames;
    for (const p of this.puffs) {
      const age = ((t / p.life) + p.off) % 1;                 // 0..1 over the puff's life
      const e = p.e;
      const x = e.x + age * age * 0.9 * p.scale * 0.5, z = e.z - age * 0.25;   // drifts down-wind (east) as it rises
      const y = e.y + age * p.rise;
      L.set(p.i, fr[Math.min(fr.length - 1, Math.floor(age * fr.length))], x, y - 0.25 * p.scale, z, 1, p.scale);
    }
    L.uniforms.uTime.value = t;
    L.commit();
  }
}

// ---------------------------------------------------------------- animated terrain tiles (water / river / lava)
/** Map(base tile id -> slot) + a function that points every slot at its current frame. */
export function terrainAnimation(manifest, atlas, layoutTiles, NANIM) {
  const groups = new Map(), seqs = [];
  const want = new Set([...layoutTiles, 'water_coastal_origins_deep-a_base']);
  for (const s of manifest.animations || []) {
    if (s.drive !== 'time' || !want.has(s.frames[0]) || !s.frames[0].match(/^(water|terrain)_/)) continue;
    if (groups.size >= NANIM) break;
    groups.set(s.frames[0], groups.size);
    seqs.push(s);
  }
  const xy = Array.from({ length: NANIM }, () => new THREE.Vector2());
  const apply = (clock) => {
    seqs.forEach((s, g) => {
      const id = s.frames[Math.floor(clock * s.fps) % s.frames.length];
      const r = atlas.rect(id); xy[g].set(r[0], r[1]);
    });
  };
  apply(0);
  return { groups, uniform: { uAnimXY: { value: xy } }, apply, count: seqs.length };
}
