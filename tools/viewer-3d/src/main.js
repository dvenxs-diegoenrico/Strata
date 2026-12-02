// STRATA HD-2D prototype: renders the 24x24 pixel art inside a rotatable 3D volcanic-island diorama while
// keeping the Art Bible's "not a 3D game pretending to be pixel art" rules: locked low internal resolution,
// texel-density-locked zoom steps, 3-band cel shading, ink outlines and exact palette quantisation.
import * as THREE from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import * as SH from './shaders.js';
import { Atlas, TILE, buildTerrain, buildBuildings, buildLanterns, buildProps, buildVolumes, buildCrops, SEASONS, interiorStats, solidMaterial, cellHeight } from './world.js';
import { SpriteLayer, Life, terrainAnimation } from './anim.js';
import { SunShadow } from './shadows.js';
import { buildFoam, waterMask } from './water.js';
import { SimBridge, bundleAvailable } from './sim/bridge.js';
import { Demo } from './ui/demo.js';

THREE.ColorManagement.enabled = false;               // art is authored in sRGB hex; keep every colour raw end-to-end

const PACKED = '../../assets/packed/';
const PALETTE_JSON = '../../data/art/palettes/strata_core_v1.json';
const $ = (id) => document.getElementById(id);
const msg = (t) => { const m = $('msg'); m.textContent = t; m.style.display = 'block'; };
const hexVec = (h) => new THREE.Vector3(parseInt(h.slice(1, 3), 16) / 255, parseInt(h.slice(3, 5), 16) / 255, parseInt(h.slice(5, 7), 16) / 255);
const lerp = (a, b, t) => a + (b - a) * t;

// ---------------------------------------------------------------- time of day
const KEYS = [   // camera yaw is 45 deg (looks along -x,-z): the +z and +x faces are the ones that must catch light
  { t: 0.000, name: 'dawn',   az: 80, el: 14, sun: [1.00, 0.80, 0.72], amb: [0.66, 0.62, 0.72], glow: 0.35, torch: 0.45 },
  { t: 0.333, name: 'noon',   az: 45, el: 60, sun: [1.00, 0.96, 0.86], amb: [0.60, 0.64, 0.74], glow: 0.00, torch: 0.00 },
  { t: 0.667, name: 'sunset', az: 15, el: 10, sun: [1.00, 0.58, 0.30], amb: [0.58, 0.48, 0.54], glow: 0.85, torch: 0.90 },
  { t: 1.000, name: 'night',  az: 30, el: 38, sun: [0.34, 0.44, 0.80], amb: [0.26, 0.33, 0.52], glow: 1.00, torch: 1.00 },
];
function timeParams(t) {
  let i = 0;
  while (i < KEYS.length - 2 && t > KEYS[i + 1].t) i++;
  const a = KEYS[i], b = KEYS[i + 1], k = Math.min(1, Math.max(0, (t - a.t) / (b.t - a.t)));
  const mix = (x, y) => x.map((v, j) => lerp(v, y[j], k));
  const az = THREE.MathUtils.degToRad(lerp(a.az, b.az, k)), el = THREE.MathUtils.degToRad(lerp(a.el, b.el, k));
  return {
    dir: new THREE.Vector3(Math.cos(el) * Math.sin(az), Math.sin(el), Math.cos(el) * Math.cos(az)),
    sun: mix(a.sun, b.sun), amb: mix(a.amb, b.amb), glow: lerp(a.glow, b.glow, k), torch: lerp(a.torch, b.torch, k),
    state: (k < 0.5 ? a : b).name,
  };
}

// ---------------------------------------------------------------- boot
const state = { t: 0.333, palette: true, outline: true, cel: true, res: [640, 360], zoomIdx: 1, spin: false, animate: true, follow: -1, freeOrbit: false, shadows: true, season: 'summer', cutMode: 'near' };
const ZOOMS = [0.5, 1, 2];                           // texel-density lock: 12 / 24 / 48 px per tile (never fractional)
let renderer, scene, camera, controls, targets, quad, fsScene, fsCam, mats, world, W, H, lut3;
const CAM = { yaw: 45, pitch: 38 };                     // true isometric diorama angle (pitch = elevation above the ground)
const BILLBOARD_TILT = THREE.MathUtils.degToRad(20);    // sprites lean back ~20 deg to face the elevated camera

async function boot() {
  const canvas = document.createElement('canvas');
  // preserveDrawingBuffer: DOM panels over the canvas (the playable demo) make the compositor re-read it between frames
  const gl = canvas.getContext('webgl2', { antialias: false, alpha: false, powerPreference: 'high-performance', preserveDrawingBuffer: true });
  if (!gl) throw new Error('WebGL2 is required.');
  renderer = new THREE.WebGLRenderer({ canvas, context: gl, antialias: false });
  renderer.setPixelRatio(1);
  $('stage').appendChild(canvas);

  const [manifest, layout, palette] = await Promise.all([
    fetch(PACKED + 'manifest.json').then((r) => r.json()),
    fetch(PACKED + 'island_layout.json').then((r) => r.json()),
    fetch(PALETTE_JSON).then((r) => r.json()),
  ]);
  [W, H] = layout.size;
  const loader = new THREE.TextureLoader();
  const load = async (file) => {
    const t = await loader.loadAsync(PACKED + file);
    t.colorSpace = THREE.NoColorSpace; t.flipY = false; t.generateMipmaps = false; t.premultiplyAlpha = false;
    t.minFilter = t.magFilter = THREE.NearestFilter; t.wrapS = t.wrapT = THREE.ClampToEdgeWrapping;
    return t;
  };
  const [atlasTex, normalTex, lutTex] = await Promise.all([
    load(manifest.sheets.sprites.file), load(manifest.data_maps.sprites_normal.file), load(manifest.palette_lut_3d.file)]);
  const [sw, sh] = manifest.sheets.sprites.size;
  const atlas = new Atlas(manifest, manifest.sheets.sprites.file, sw, sh);
  lut3 = manifest.palette_lut_3d;

  // ---- shared uniforms
  const pc = palette.colors;
  const light = {
    uSunDir: { value: new THREE.Vector3(0, 1, 0) }, uSunColor: { value: new THREE.Vector3() }, uAmbient: { value: new THREE.Vector3() },
    uCel: { value: 1 },
    // t1 shadow receivers: declared here so every material that spreads `light` shares them; SunShadow fills them
    uShadowMap: { value: null }, uSunVP: { value: new THREE.Matrix4() }, uShadowOn: { value: 0 }, uShadowBias: { value: 0.0006 },
    // t7 seasonal layers (shaders.js SEASON): palette entries only, set by applySeason()
    uSeason: { value: 1 }, uSeasonFx: { value: 1 }, uSnow: { value: 0 },
    uLeaf: { value: ['leaf_dark', 'leaf_mid', 'leaf_light'].map((k) => hexVec(pc[k])) },
    uAutumnA: { value: ['cloth_madder_dark', 'cloth_madder', 'cloth_ochre'].map((k) => hexVec(pc[k])) },
    uAutumnB: { value: ['wood_mid', 'cloth_ochre_dark', 'cloth_ochre_light'].map((k) => hexVec(pc[k])) },
    uSnowHi: { value: hexVec(pc.bone) }, uSnowLo: { value: hexVec(pc.parchment) },
    uAtlasPx: { value: new THREE.Vector2(sw, sh) },
  };
  const glow = {
    uGlow: { value: 0 }, uGlass: { value: hexVec(pc.window_glass) }, uGlassLo: { value: hexVec(pc.window_glass_lo) },
    uGlowHi: { value: hexVec(pc.pale_gold) }, uGlowLo: { value: hexVec(pc.brass) },
  };
  const lampColor = { uColor: { value: new THREE.Color() } };

  // ---- scene
  scene = new THREE.Scene();
  const tiles = terrainAnimation(manifest, atlas, layout.tiles, SH.NANIM);    // water / river / lava frame flips
  const terrain = buildTerrain(layout, atlas, tiles.groups);
  const clockU = { value: 0 }, viewDir = { value: new THREE.Vector3(0, 1, 0) };   // shared animation clock + view vector
  const waterU = { uWaterMask: { value: waterMask(tiles.groups, SH.NANIM) }, uTime: clockU,
    uCut: { value: new Array(SH.NBLD).fill(0) } };                                // t8 cutaway flags, one per building
  const solid = solidMaterial(atlasTex, light, glow, { ...tiles.uniform, ...waterU, uLavaHot: { value: hexVec(pc.lava_hot) },
    uFoam: { value: hexVec(pc.water_foam) }, uViewDir: viewDir, uNoInk: { value: 0 } });
  const relief = solid.clone(); relief.uniforms = { ...solid.uniforms, uNoInk: { value: 1 } };   // shared uniforms, no ink
  const tMesh = new THREE.Mesh(terrain.geometry, solid); tMesh.frustumCulled = false;
  const blds = buildBuildings(layout, atlas);
  const bMesh = new THREE.Mesh(blds.geometry, solid); bMesh.frustumCulled = false;
  const vol = buildVolumes(layout, atlas);                                       // t4: canopy masses
  const cropBuild = buildCrops(layout, atlas, state.season);                     // t4/t7: furrow ridges, per season
  const canopy = new THREE.Mesh(vol.canopy, solid), crops = new THREE.Mesh(cropBuild.geometry, relief);
  const interior = new THREE.Mesh(blds.interior, solid);                         // t8: shown only when a building is cut
  for (const v of [canopy, crops, interior]) { v.frustumCulled = false; v.userData.shadow = 'solid'; }
  scene.add(tMesh, bMesh, canopy, crops, interior);
  const decals = buildLanterns(layout, scene, lampColor, hexVec(pc.brass));     // emissive ground pools, no lights
  const props = buildProps(layout, atlas, atlasTex, normalTex, light);          // trees, shrubs, rocks, reeds, crates...
  const layer = new SpriteLayer(atlas, atlasTex, normalTex, light);             // everything that moves: one instanced draw
  scene.add(props, layer.mesh);
  const life = new Life({ layout, manifest, layer, emitters: blds.emitters });
  const shadow = new SunShadow({ layout, atlasTex, animUniform: { ...tiles.uniform, ...waterU }, layer, lighting: light });   // t1
  const foam = buildFoam(layout, { lighting: light, palette: pc, atlasTex, manifest, atlas, time: clockU });   // t6
  if (foam) scene.add(foam);
  tMesh.userData.shadow = 'solid'; bMesh.userData.shadow = 'solid'; props.userData.shadow = 'prop'; layer.mesh.userData.shadow = 'sprite';
  world = { layout, light, glow, lampColor, decals, props, layer, life, tiles, shadow, foam, clockU, viewDir, canopy, crops,
    interior, bMesh, cutU: waterU.uCut, atlas, manifest, cutManual: new Set(), terrain: tMesh, palette: pc, lighting: palette.lighting, counts: {
    buildings: layout.buildings.length, billboards: layout.villagers.length + layout.professions.length, props: layout.props.length,
    lanterns: layout.lanterns.length, animatedTiles: tiles.count, foamEdges: foam ? foam.userData.edges : 0, canopies: vol.canopies, ridges: cropBuild.ridges,
    interiorPieces: interiorStats.pieces, interiorPlaceholders: interiorStats.placeholders, ...life.counts, terrainTris: terrain.geometry.attributes.position.count / 3 } };

  // ---- camera: orthographic, orbit locked to a pleasant elevation band
  camera = new THREE.OrthographicCamera(-10, 10, 10, -10, 0.1, 300);
  controls = new OrbitControls(camera, canvas);
  Object.assign(controls, { enableZoom: false, enableDamping: false, screenSpacePanning: false, rotateSpeed: 0.7, panSpeed: 0.8,
    minPolarAngle: THREE.MathUtils.degToRad(28), maxPolarAngle: THREE.MathUtils.degToRad(62) });
  controls.addEventListener('start', () => { tween = null; });
  let down = null;                                                                // t8: click a building to cut it open
  canvas.addEventListener('pointerdown', (e) => { if (e.button === 0) down = [e.clientX, e.clientY]; });
  canvas.addEventListener('pointerup', (e) => {
    if (!down || Math.hypot(e.clientX - down[0], e.clientY - down[1]) > 4) { down = null; return; }
    down = null;
    const r = canvas.getBoundingClientRect();
    const slot = pickSlot((e.clientX - r.left) / r.width * 2 - 1, -((e.clientY - r.top) / r.height) * 2 + 1);
    if (slot >= 0 && demo.slots[slot] != null) { demo.follow(demo.slots[slot]); return; }   // a person beats a building
    const b = pickBuilding((e.clientX - r.left) / r.width * 2 - 1, -((e.clientY - r.top) / r.height) * 2 + 1);
    if (b >= 0) toggleCut(b);
  });
  controls.addEventListener('end', () => settle());
  canvas.addEventListener('pointerdown', (e) => { if (e.button === 2 && state.follow >= 0) setFollow(-1); });
  canvas.addEventListener('wheel', (e) => { e.preventDefault(); setZoom(state.zoomIdx + (e.deltaY < 0 ? 1 : -1)); }, { passive: false });
  placeCamera(20, 1.8, 21.5, 90 - CAM.pitch, CAM.yaw);

  // ---- post passes
  fsScene = new THREE.Scene();
  fsCam = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1);
  quad = new THREE.Mesh(new THREE.PlaneGeometry(2, 2));
  fsScene.add(quad);
  const fs = (frag, uniforms) => new THREE.ShaderMaterial({ vertexShader: SH.fsVert, fragmentShader: frag, uniforms, depthTest: false, depthWrite: false });
  mats = {
    outline: fs(SH.outlineFrag, { tColor: { value: null }, tDepth: { value: null }, uTexel: { value: new THREE.Vector2() }, uEnable: { value: 1 },
      uNear: { value: camera.near }, uFar: { value: camera.far }, uJump: { value: 0.28 }, uCrease: { value: 0.045 }, uInk: { value: hexVec(pc.ink) } }),
    palette: fs(SH.paletteFrag, { tColor: { value: null }, tLut3D: { value: lutTex }, uEnable: { value: 1 }, uRow: { value: 0 } }),
    blit: fs(SH.blitFrag, { tColor: { value: null } }),
  };
  makeTargets(...state.res);
  bindHud();
  applySeason();
  applyTime();
  window.addEventListener('resize', layoutCanvas);
  window.addEventListener('keydown', onKey);
  requestAnimationFrame(loop);
  $('status').textContent = 'ready';
  window.__strata = api();
  startDemo();                                   // playable demo: the real simulation drives the island (docs/VIEW_BRIDGE.md)
}

// ---------------------------------------------------------------- playable demo (real simulation in a worker)
let bridge = null, demo = null;
async function startDemo() {
  const q = new URLSearchParams(location.search);
  if (q.has('nosim')) return;
  if (!(await bundleAvailable())) { $('demoNote').style.display = 'block'; return; }
  try {
    bridge = new SimBridge();
    await bridge.start(Number(q.get('seed') ?? 42));
    demo = new Demo({ bridge, world, manifest: world.manifest, packed: PACKED, setSeason, setTime,
      onSelect: (slot) => { if (slot >= 0 && slot < world.life.walkers.length) setFollow(slot); } });
    await demo.init();
    $('help').style.display = 'none';
    setFollow(0);                                                 // slot 0 is the life you follow
    world.demoReady = true;
  } catch (e) {
    console.error(e); msg(`live simulation failed to start: ${e.message}`);
  }
}
/** nearest on-screen villager slot to a click (NDC), within ~14 screen px of their body; -1 if none */
function pickSlot(nx, ny) {
  if (!demo) return -1;
  const L = world.life, P = world.layer.pos.array, [w, h] = state.res;
  let best = -1, bd = 14 / Math.min(w, h) * 2;
  demo.slots.forEach((id, k) => {
    if (id == null) return;
    const i = k < L.walkers.length ? L.walkers[k].i : L.people[k - L.walkers.length]?.i;
    if (i == null) return;
    const v = new THREE.Vector3(P[i * 3], P[i * 3 + 1] + 0.5, P[i * 3 + 2]).project(camera);
    const d = Math.hypot(v.x - nx, (v.y - ny) * (h / w));
    if (d < bd) { bd = d; best = k; }
  });
  return best;
}

// ---------------------------------------------------------------- targets / canvas
function makeTargets(w, h) {
  if (targets) Object.values(targets).forEach((t) => t.dispose());
  const base = { minFilter: THREE.NearestFilter, magFilter: THREE.NearestFilter, format: THREE.RGBAFormat, type: THREE.UnsignedByteType,
    generateMipmaps: false, stencilBuffer: false };
  const scene_ = new THREE.WebGLRenderTarget(w, h, { ...base, depthBuffer: true });
  scene_.depthTexture = new THREE.DepthTexture(w, h);
  scene_.depthTexture.minFilter = scene_.depthTexture.magFilter = THREE.NearestFilter;
  targets = { scene: scene_, a: new THREE.WebGLRenderTarget(w, h, { ...base, depthBuffer: false }),
    b: new THREE.WebGLRenderTarget(w, h, { ...base, depthBuffer: false }) };
  mats.outline.uniforms.uTexel.value.set(1 / w, 1 / h);
  layoutCanvas();
  updateFrustum();
}
function layoutCanvas() {
  const [w, h] = state.res;
  const k = Math.max(1, Math.floor(Math.min(window.innerWidth / w, window.innerHeight / h)));   // integer upscale only
  renderer.setSize(w * k, h * k, false);
  renderer.domElement.style.width = `${w * k}px`; renderer.domElement.style.height = `${h * k}px`;
  state.scale = k;
}
function updateFrustum() {
  const [w, h] = state.res, z = ZOOMS[state.zoomIdx];
  const vh = (h / 2) / (TILE * z), vw = vh * (w / h);                // exactly 24*zoom texels per world unit
  Object.assign(camera, { left: -vw, right: vw, top: vh, bottom: -vh });
  camera.updateProjectionMatrix();
}
function setZoom(i) { state.zoomIdx = Math.max(0, Math.min(ZOOMS.length - 1, i)); updateFrustum(); refreshHud(); }

function placeCamera(tx, ty, tz, polarDeg, azDeg) {
  const p = THREE.MathUtils.degToRad(polarDeg), a = THREE.MathUtils.degToRad(azDeg), d = 90;
  controls.target.set(tx, ty, tz);
  camera.position.set(tx + d * Math.sin(p) * Math.sin(a), ty + d * Math.cos(p), tz + d * Math.sin(p) * Math.cos(a));
  camera.lookAt(controls.target);
  controls.update();
}
// ---------------------------------------------------------------- t3: shimmer-free rotation
// Terrain texels only map 1:1 onto screen pixels at the fixed diorama angles. Any other yaw/pitch resamples the tile
// textures and they shimmer, so: Q/E turns are short eased tweens, and when a drag ends the camera eases back onto
// the nearest 45° yaw at the 38° diorama pitch (unless *Free orbit* is on). Rotation only ever passes through
// resampled angles for ~0.35 s.
const TURN_S = 0.35;
let tween = null;
const ease = (k) => k * k * (3 - 2 * k);                // smoothstep: zero velocity at both ends
const wrapPi = (a) => Math.atan2(Math.sin(a), Math.cos(a));
function orbitTo(polar, az, dur = TURN_S) {
  const p0 = controls.getPolarAngle(), a0 = controls.getAzimuthalAngle();
  tween = { p0, a0, dp: polar - p0, da: wrapPi(az - a0), t: 0, dur: Math.max(1e-3, dur) };
}
function setOrbit(polar, az) {
  const o = camera.position.clone().sub(controls.target), d = o.length();
  camera.position.set(controls.target.x + d * Math.sin(polar) * Math.sin(az), controls.target.y + d * Math.cos(polar),
    controls.target.z + d * Math.sin(polar) * Math.cos(az));
  camera.lookAt(controls.target);
  controls.update();
}
function stepTween(dt) {
  if (!tween) return;
  tween.t = Math.min(1, tween.t + dt / tween.dur);
  const k = ease(tween.t);
  setOrbit(tween.p0 + tween.dp * k, tween.a0 + tween.da * k);
  if (tween.t >= 1) tween = null;
}
/** nearest canonical diorama angle: yaw on the 45° lattice through CAM.yaw, pitch = CAM.pitch */
function snapTarget() {
  const step = Math.PI / 4, off = THREE.MathUtils.degToRad(CAM.yaw) % step;
  const az = Math.round((controls.getAzimuthalAngle() - off) / step) * step + off;
  return { polar: THREE.MathUtils.degToRad(90 - CAM.pitch), az };
}
function settle(dur = TURN_S) {
  if (state.freeOrbit || state.spin) return;
  const s_ = snapTarget();
  orbitTo(s_.polar, s_.az, dur);
}
/** eased 45° turn (Q/E and the ⟲ ⟳ buttons) that always lands on the lattice */
function turn(deg) {
  const base = tween ? tween.a0 + tween.da : controls.getAzimuthalAngle();
  const s_ = snapTarget();
  const want = base + THREE.MathUtils.degToRad(deg);       // same sense as rotateBy(+deg)
  const az = state.freeOrbit ? want : Math.round((want - s_.az) / (Math.PI / 4)) * (Math.PI / 4) + s_.az;
  orbitTo(state.freeOrbit ? controls.getPolarAngle() : s_.polar, az);
}

function rotateBy(deg) {
  const o = camera.position.clone().sub(controls.target);
  o.applyAxisAngle(new THREE.Vector3(0, 1, 0), THREE.MathUtils.degToRad(deg));
  camera.position.copy(controls.target).add(o);
  controls.update();
}

// ---------------------------------------------------------------- time of day -> uniforms
let clearColor = new THREE.Color();
function applyTime() {
  const p = timeParams(state.t), L = world.light;
  L.uSunDir.value.copy(p.dir);
  L.uSunColor.value.set(...p.sun); L.uAmbient.value.set(...p.amb); L.uCel.value = state.cel ? 1 : 0;
  world.shadow.aim(p.dir);
  state.torch = p.torch;
  world.decals.forEach((d) => { d.mat.uniforms.uAlpha.value = d.base * p.torch; });   // lantern pools fade in at dusk
  world.glow.uGlow.value = p.glow;
  // lantern lamps: dim brass by day, warm PALE GOLD when lit
  const dim = hexVec(world.palette.thatch_dark), hot = hexVec(world.palette.pale_gold);
  world.lampColor.uColor.value.setRGB(...dim.lerp(hot, Math.min(1, p.glow * 1.1)).toArray());
  // clear colour = deep water of the active ramp (the island sits in an endless sea)
  const ramp = p.state === 'noon' ? world.palette : world.lighting[p.state];
  const wd = hexVec(ramp.water_deep); clearColor.setRGB(wd.x, wd.y, wd.z);
  // row of the 3D palette LUT for this time of day (noon = base palette only): O(1) lookup, no palette loop
  mats.palette.uniforms.uRow.value = lut3.rows[p.state] ?? 0;
  state.tod = p.state;
  refreshHud();
}

// ---------------------------------------------------------------- frame
let last = performance.now(), fpsAcc = 0, fpsN = 0, fps = 0;
function loop(now) {
  const dt = Math.min(0.1, (now - last) / 1000); last = now;     // clamp: a background tab never teleports walkers
  fpsAcc += dt; fpsN++; if (fpsAcc > 0.5) { fps = fpsN / fpsAcc; fpsAcc = 0; fpsN = 0; refreshHud(); }
  if (state.spin) rotateBy(dt * 12);
  step(state.animate ? dt : 0);
  if (bridge) bridge.frame((now - (loop.prev ?? now)) / 1000);   // real elapsed time paces the simulation
  loop.prev = now;
  stepTween(dt);
  followCamera(dt);
  controls.update();
  const t = controls.target; t.x = Math.min(Math.max(t.x, 2), W - 2); t.z = Math.min(Math.max(t.z, 2), H - 2);
  render();
  requestAnimationFrame(loop);
}
// ---------------------------------------------------------------- t8: cutaway
// "Close zoom reveals interiors" (Art Bible §05): in *near* mode, buildings within CUT_RADIUS of the view centre open
// up at 2x zoom; clicking a building toggles it by hand in any mode; *all* opens every building.
const CUT_RADIUS = 2.6;
const raycaster = new THREE.Raycaster();
function pickBuilding(nx, ny) {
  raycaster.setFromCamera(new THREE.Vector2(nx, ny), camera);
  const hit = raycaster.intersectObject(world.bMesh, false)[0];
  return hit ? Math.round(world.bMesh.geometry.attributes.aCut.getX(hit.face.a)) : -1;
}
function toggleCut(b) {
  if (world.cutManual.has(b)) world.cutManual.delete(b); else world.cutManual.add(b);
  updateCut(); refreshHud();
}
function updateCut() {
  const t = controls.target, near = state.cutMode === 'near' && ZOOMS[state.zoomIdx] >= 2;
  world.layout.buildings.forEach((b, i) => {
    const close = near && Math.hypot(b.x + 0.5 - t.x, b.y + 0.5 - t.z) < CUT_RADIUS;
    world.cutU.value[i] = state.cutMode === 'all' || close || world.cutManual.has(i) ? 1 : 0;
  });
}

// ---------------------------------------------------------------- t7: seasons
const SEASON_SNOW = { spring: 0, summer: 0, autumn: 0, winter: 0.86 };
function applySeason() {
  const L = world.light, si = SEASONS.indexOf(state.season);
  // pipeline seasonal art wins: any manifest asset whose state is a season switches the procedural layers off
  const real = world.manifest.assets.some((a) => SEASONS.includes(a.state));
  L.uSeason.value = si; L.uSeasonFx.value = real ? 0 : 1; L.uSnow.value = SEASON_SNOW[state.season];
  const c = buildCrops(world.layout, world.atlas, state.season);
  world.crops.geometry.dispose(); world.crops.geometry = c.geometry;
  if (real) {                                                     // swap props to their seasonal sprites where they exist
    const a = world.props.geometry.attributes.aRect;
    world.layout.props.forEach((p, i) => {
      const sid = p.sprite.replace(/_[a-z0-9-]+$/, `_${state.season}`);
      a.array.set(world.atlas.rect(world.atlas.has(sid) ? sid : p.sprite), i * 4);
    });
    a.needsUpdate = true;
  }
  state.seasonArt = real ? 'pipeline' : 'placeholder';
  refreshHud();
}
function setSeason(name) { state.season = name; applySeason(); }

// ---------------------------------------------------------------- animation
const camRight = new THREE.Vector3(), camUp = new THREE.Vector3(), camFwd = new THREE.Vector3();
function step(dt) {
  camRight.set(1, 0, 0).applyQuaternion(camera.quaternion); camRight.y = 0; camRight.normalize();
  camera.getWorldDirection(camFwd); camFwd.y = 0; camFwd.normalize();             // into the scene (t5 "away")
  world.life.update(dt, camRight, camFwd);
  world.tiles.apply(world.life.clock);
  world.clockU.value = world.life.clock;
  updateCut();
  if (world.foam) world.foam.userData.tick(world.life.clock);
  // lantern pools flicker in stepped beats (never a smooth fade: after the palette snap it reads as torch-light)
  const k = Math.floor(world.life.clock * 7), n = Math.sin(k * 12.9898) * 43758.5453;
  const f = 0.8 + 0.2 * (n - Math.floor(n));
  world.decals.forEach((d) => { d.mat.uniforms.uAlpha.value = d.base * (state.torch ?? 0) * f; });
}
/** Follow cam: the target chases the walker with a critically-damped spring (SmoothDamp): no overshoot, no jerk
 *  when the walker starts, stops or turns. The camera keeps its orbit offset; render() then pixel-locks it. */
const camVel = new THREE.Vector3();
const FOLLOW_SMOOTH = 0.28;                 // seconds to (mostly) catch up
function followCamera(dt) {
  const w = world.life.walkers[state.follow];
  if (!w || dt <= 0) return;
  const tgt = controls.target, goal = new THREE.Vector3(w.x, w.h + 0.5, w.z);
  const omega = 2 / FOLLOW_SMOOTH, x = omega * dt, e = 1 / (1 + x + 0.48 * x * x + 0.235 * x * x * x);
  const change = tgt.clone().sub(goal);
  const temp = camVel.clone().addScaledVector(change, omega).multiplyScalar(dt);
  camVel.addScaledVector(temp, -omega).multiplyScalar(e);
  const next = goal.add(change.add(temp).multiplyScalar(e));
  const d = next.sub(tgt);
  tgt.add(d); camera.position.add(d);
}
function setFollow(i) {
  const n = world.life.walkers.length;
  state.follow = i >= n ? -1 : i;
  camVel.set(0, 0, 0);
  if (state.follow >= 0 && state.zoomIdx < 1) setZoom(1);
  refreshHud();
}

function render() {
  // upright sprites face the camera (yaw), lean back BILLBOARD_TILT toward the elevated camera, and are stretched on the
  // vertical axis by 1/cos(elevation - tilt) so one sprite texel stays one screen pixel tall
  const elev = Math.PI / 2 - controls.getPolarAngle(), az = controls.getAzimuthalAngle();
  const sy = 1 / Math.max(0.35, Math.cos(elev - BILLBOARD_TILT));
  world.props.userData.update(az, elev, BILLBOARD_TILT);
  const U = world.layer.uniforms, q = new THREE.Quaternion().setFromEuler(new THREE.Euler(-BILLBOARD_TILT, az, 0, 'YXZ'));
  U.uRight.value.set(1, 0, 0).applyQuaternion(q); U.uUp.value.set(0, 1, 0).applyQuaternion(q);
  U.uFacing.value.set(0, 0, 1).applyQuaternion(q); U.uStretch.value = sy; U.uRes.value.set(...state.res);
  camera.getWorldDirection(world.viewDir.value).negate();          // toward the camera (water glints, t2)
  // pixel-lock the CAMERA too: move it by whole render texels only, so the world never swims while it pans/follows
  camera.updateMatrixWorld();
  const tex = 1 / (TILE * ZOOMS[state.zoomIdx]);
  const r3 = new THREE.Vector3(1, 0, 0).applyQuaternion(camera.quaternion);
  camUp.set(0, 1, 0).applyQuaternion(camera.quaternion);
  const saved = camera.position.clone(), a = saved.dot(r3), b = saved.dot(camUp);
  camera.position.addScaledVector(r3, Math.round(a / tex) * tex - a).addScaledVector(camUp, Math.round(b / tex) * tex - b);
  camera.updateMatrixWorld();
  const u = mats;
  world.shadow.enabled = state.shadows;
  world.shadow.render(renderer, scene);                            // pass 0: sun depth map (t1)
  renderer.setRenderTarget(targets.scene);
  renderer.setClearColor(clearColor, 1); renderer.clear();
  renderer.render(scene, camera);
  camera.position.copy(saved); camera.updateMatrixWorld();

  quad.material = mats.outline;                                    // pass 2: depth ink outline
  u.outline.uniforms.tColor.value = targets.scene.texture; u.outline.uniforms.tDepth.value = targets.scene.depthTexture;
  u.outline.uniforms.uEnable.value = state.outline ? 1 : 0;
  renderer.setRenderTarget(targets.a); renderer.render(fsScene, fsCam);

  quad.material = mats.palette;                                    // pass 3: palette lock
  u.palette.uniforms.tColor.value = targets.a.texture; u.palette.uniforms.uEnable.value = state.palette ? 1 : 0;
  renderer.setRenderTarget(targets.b); renderer.render(fsScene, fsCam);

  quad.material = mats.blit;                                       // pass 4: integer nearest upscale
  u.blit.uniforms.tColor.value = targets.b.texture;
  renderer.setRenderTarget(null); renderer.render(fsScene, fsCam);
}

// ---------------------------------------------------------------- HUD
function refreshHud() {
  const [w, h] = state.res;
  $('status').textContent = `${w}×${h} ×${state.scale ?? 1} · ${ZOOMS[state.zoomIdx]}× (${TILE * ZOOMS[state.zoomIdx]}px/tile)\n` +
    `${state.tod ?? ''} · ${fps.toFixed(0)} fps\n` +
    `palette ${state.palette ? 'LOCKED' : 'off'} · outline ${state.outline ? 'on' : 'off'} · cel ${state.cel ? 'on' : 'off'}\n` +
    `${world?.counts.buildings ?? 0} buildings · ${world?.counts.props ?? 0} props · ${world?.counts.sprites ?? 0} sprites\n` +
    `${world?.counts.walkers ?? 0} walkers · anim ${state.animate ? 'playing' : 'paused'}${state.follow >= 0 ? ` · following ${world.life.walkers[state.follow].id}` : ''}`;
  document.querySelectorAll('#tod button').forEach((b) => b.classList.toggle('on', Math.abs(parseFloat(b.dataset.t) - state.t) < 0.02));
  $('spin').classList.toggle('on', state.spin);
  $('play').classList.toggle('on', state.animate); $('play').textContent = state.animate ? '❚❚ Pause' : '▶ Play';
  $('follow').classList.toggle('on', state.follow >= 0);
  document.querySelectorAll('#season button').forEach((b) => b.classList.toggle('on', b.dataset.s === state.season));
  document.querySelectorAll('#cut button').forEach((b) => b.classList.toggle('on', b.dataset.c === state.cutMode));
}
function setTime(t) { state.t = Math.min(1, Math.max(0, t)); $('tslider').value = Math.round(state.t * 1000); applyTime(); }
function bindHud() {
  document.querySelectorAll('#tod button').forEach((b) => b.addEventListener('click', () => setTime(parseFloat(b.dataset.t))));
  $('tslider').addEventListener('input', (e) => setTime(e.target.value / 1000));
  $('rotL').onclick = () => turn(-45); $('rotR').onclick = () => turn(45);
  $('zoomIn').onclick = () => setZoom(state.zoomIdx + 1); $('zoomOut').onclick = () => setZoom(state.zoomIdx - 1);
  $('viewVillage').onclick = () => { placeCamera(20, 1.8, 21.5, 90 - CAM.pitch, CAM.yaw); setZoom(1); };
  $('viewIsland').onclick = () => { placeCamera(20, 1.8, 15, 90 - CAM.pitch, CAM.yaw); setZoom(0); };
  $('spin').onclick = () => { state.spin = !state.spin; if (!state.spin) settle(); refreshHud(); };
  document.querySelectorAll('#season button').forEach((b) => b.addEventListener('click', () => setSeason(b.dataset.s)));
  document.querySelectorAll('#cut button').forEach((b) => b.addEventListener('click', () => { state.cutMode = b.dataset.c; updateCut(); refreshHud(); }));
  $('chkShadow').onchange = (e) => { state.shadows = e.target.checked; refreshHud(); };
  $('chkFree').onchange = (e) => { state.freeOrbit = e.target.checked; if (!state.freeOrbit) settle(); refreshHud(); };
  $('play').onclick = () => { state.animate = !state.animate; refreshHud(); };
  $('follow').onclick = () => setFollow(state.follow + 1);
  $('chkPalette').onchange = (e) => { state.palette = e.target.checked; refreshHud(); };
  $('chkOutline').onchange = (e) => { state.outline = e.target.checked; refreshHud(); };
  $('chkCel').onchange = (e) => { state.cel = e.target.checked; applyTime(); };
  $('selRes').onchange = (e) => { state.res = e.target.value.split('x').map(Number); makeTargets(...state.res); refreshHud(); };
}
function onKey(e) {
  const k = e.key.toLowerCase();
  if (k === 'q') turn(-45); else if (k === 'e') turn(45);
  else if (k === '+' || k === '=') setZoom(state.zoomIdx + 1); else if (k === '-') setZoom(state.zoomIdx - 1);
  else if ('1234'.includes(k) && k) setTime(KEYS[+k - 1].t);
  else if (k === 'p') { state.palette = !state.palette; $('chkPalette').checked = state.palette; refreshHud(); }
  else if (k === 'o') { state.outline = !state.outline; $('chkOutline').checked = state.outline; refreshHud(); }
  else if (k === ' ') { e.preventDefault(); state.animate = !state.animate; refreshHud(); }
  else if (k === 'f') setFollow(state.follow + 1);
  else if (k === 'y') setSeason(SEASONS[(SEASONS.indexOf(state.season) + 1) % 4]);
  else if (k === 'x') { state.cutMode = state.cutMode === 'all' ? 'near' : 'all'; updateCut(); refreshHud(); }
  else if (k === 'h') { state.shadows = !state.shadows; $('chkShadow').checked = state.shadows; refreshHud(); }
}

// test / debug hook
function api() {
  return {
    ready: true, state, THREE, renderer, camera, controls, setTime, setZoom, rotateBy, placeCamera, render, step, setFollow, followCamera, setSeason, pickSlot, get bridge() { return bridge; }, get demo() { return demo; }, toggleCut, updateCut, pickBuilding, turn, settle, stepTween, snapTarget, get tween() { return tween; },
    set(opts) { Object.assign(state, opts); $('chkShadow').checked = state.shadows; $('chkPalette').checked = state.palette; $('chkOutline').checked = state.outline; $('chkCel').checked = state.cel; applyTime(); },
    cellHeight: (x, y) => cellHeight(world.layout, x, y), world, scene, BILLBOARD_TILT, CAM, mats,
  };
}

boot().catch((e) => { console.error(e); msg(`${e.message}\nServe the repo root over HTTP (python3 -m http.server) and open /tools/viewer-3d/ — file:// will not work.`); $('status').textContent = 'error'; });
