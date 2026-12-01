// STRATA HD-2D prototype: renders the 24x24 pixel art inside a rotatable 3D volcanic-island diorama while
// keeping the Art Bible's "not a 3D game pretending to be pixel art" rules: locked low internal resolution,
// texel-density-locked zoom steps, 3-band cel shading, ink outlines and exact palette quantisation.
import * as THREE from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import * as SH from './shaders.js';
import { Atlas, TILE, buildTerrain, buildBuildings, buildLanterns, buildBillboards, buildProps, solidMaterial, cellHeight } from './world.js';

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
const state = { t: 0.333, palette: true, outline: true, cel: true, res: [640, 360], zoomIdx: 1, spin: false };
const ZOOMS = [0.5, 1, 2];                           // texel-density lock: 12 / 24 / 48 px per tile (never fractional)
let renderer, scene, camera, controls, targets, quad, fsScene, fsCam, mats, world, W, H, lut3;
const CAM = { yaw: 45, pitch: 38 };                     // true isometric diorama angle (pitch = elevation above the ground)
const BILLBOARD_TILT = THREE.MathUtils.degToRad(20);    // sprites lean back ~20 deg to face the elevated camera

async function boot() {
  const canvas = document.createElement('canvas');
  const gl = canvas.getContext('webgl2', { antialias: false, alpha: false, powerPreference: 'high-performance' });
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
  };
  const glow = {
    uGlow: { value: 0 }, uGlass: { value: hexVec(pc.window_glass) }, uGlassLo: { value: hexVec(pc.window_glass_lo) },
    uGlowHi: { value: hexVec(pc.pale_gold) }, uGlowLo: { value: hexVec(pc.brass) },
  };
  const lampColor = { uColor: { value: new THREE.Color() } };

  // ---- scene
  scene = new THREE.Scene();
  const terrain = buildTerrain(layout, atlas);
  const solid = solidMaterial(atlasTex, light, glow);
  const tMesh = new THREE.Mesh(terrain.geometry, solid); tMesh.frustumCulled = false;
  const bMesh = new THREE.Mesh(buildBuildings(layout, atlas), solid); bMesh.frustumCulled = false;
  scene.add(tMesh, bMesh);
  const decals = buildLanterns(layout, scene, lampColor, hexVec(pc.brass));     // emissive ground pools, no lights
  const billboards = buildBillboards(layout, atlas, atlasTex, normalTex, light);
  const props = buildProps(layout, atlas, atlasTex, normalTex, light);          // trees, shrubs, rocks, reeds, crates...
  scene.add(billboards, props);
  world = { layout, light, glow, lampColor, decals, billboards, props, terrain: tMesh, palette: pc, lighting: palette.lighting, counts: {
    buildings: layout.buildings.length, billboards: billboards.children.length, props: layout.props.length,
    lanterns: layout.lanterns.length, terrainTris: terrain.geometry.attributes.position.count / 3 } };

  // ---- camera: orthographic, orbit locked to a pleasant elevation band
  camera = new THREE.OrthographicCamera(-10, 10, 10, -10, 0.1, 300);
  controls = new OrbitControls(camera, canvas);
  Object.assign(controls, { enableZoom: false, enableDamping: false, screenSpacePanning: false, rotateSpeed: 0.7, panSpeed: 0.8,
    minPolarAngle: THREE.MathUtils.degToRad(28), maxPolarAngle: THREE.MathUtils.degToRad(62) });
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
  applyTime();
  window.addEventListener('resize', layoutCanvas);
  window.addEventListener('keydown', onKey);
  requestAnimationFrame(loop);
  $('status').textContent = 'ready';
  window.__strata = api();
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
  const dt = (now - last) / 1000; last = now;
  fpsAcc += dt; fpsN++; if (fpsAcc > 0.5) { fps = fpsN / fpsAcc; fpsAcc = 0; fpsN = 0; refreshHud(); }
  if (state.spin) rotateBy(dt * 12);
  controls.update();
  const t = controls.target; t.x = Math.min(Math.max(t.x, 2), W - 2); t.z = Math.min(Math.max(t.z, 2), H - 2);
  render();
  requestAnimationFrame(loop);
}
function render() {
  // upright billboards keep 24 texels per unit horizontally and are stretched 1/cos(elevation) to undo foreshortening
  // upright sprites face the camera (yaw), lean back BILLBOARD_TILT toward the elevated camera, and are stretched on the
  // vertical axis by 1/cos(elevation - tilt) so one sprite texel stays one screen pixel tall
  const elev = Math.PI / 2 - controls.getPolarAngle(), az = controls.getAzimuthalAngle();
  const sy = 1 / Math.max(0.35, Math.cos(elev - BILLBOARD_TILT));
  for (const b of world.billboards.children) { b.rotation.set(-BILLBOARD_TILT, az, 0, 'YXZ'); b.scale.set(1, sy, 1); }
  world.props.userData.update(az, elev, BILLBOARD_TILT);
  const u = mats;
  renderer.setRenderTarget(targets.scene);
  renderer.setClearColor(clearColor, 1); renderer.clear();
  renderer.render(scene, camera);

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
    `${world?.counts.buildings ?? 0} buildings · ${world?.counts.billboards ?? 0} billboards · ${world?.counts.props ?? 0} props`;
  document.querySelectorAll('#tod button').forEach((b) => b.classList.toggle('on', Math.abs(parseFloat(b.dataset.t) - state.t) < 0.02));
  $('spin').classList.toggle('on', state.spin);
}
function setTime(t) { state.t = Math.min(1, Math.max(0, t)); $('tslider').value = Math.round(state.t * 1000); applyTime(); }
function bindHud() {
  document.querySelectorAll('#tod button').forEach((b) => b.addEventListener('click', () => setTime(parseFloat(b.dataset.t))));
  $('tslider').addEventListener('input', (e) => setTime(e.target.value / 1000));
  $('rotL').onclick = () => rotateBy(-45); $('rotR').onclick = () => rotateBy(45);
  $('zoomIn').onclick = () => setZoom(state.zoomIdx + 1); $('zoomOut').onclick = () => setZoom(state.zoomIdx - 1);
  $('viewVillage').onclick = () => { placeCamera(20, 1.8, 21.5, 90 - CAM.pitch, CAM.yaw); setZoom(1); };
  $('viewIsland').onclick = () => { placeCamera(20, 1.8, 15, 90 - CAM.pitch, CAM.yaw); setZoom(0); };
  $('spin').onclick = () => { state.spin = !state.spin; refreshHud(); };
  $('chkPalette').onchange = (e) => { state.palette = e.target.checked; refreshHud(); };
  $('chkOutline').onchange = (e) => { state.outline = e.target.checked; refreshHud(); };
  $('chkCel').onchange = (e) => { state.cel = e.target.checked; applyTime(); };
  $('selRes').onchange = (e) => { state.res = e.target.value.split('x').map(Number); makeTargets(...state.res); refreshHud(); };
}
function onKey(e) {
  const k = e.key.toLowerCase();
  if (k === 'q') rotateBy(-45); else if (k === 'e') rotateBy(45);
  else if (k === '+' || k === '=') setZoom(state.zoomIdx + 1); else if (k === '-') setZoom(state.zoomIdx - 1);
  else if ('1234'.includes(k) && k) setTime(KEYS[+k - 1].t);
  else if (k === 'p') { state.palette = !state.palette; $('chkPalette').checked = state.palette; refreshHud(); }
  else if (k === 'o') { state.outline = !state.outline; $('chkOutline').checked = state.outline; refreshHud(); }
}

// test / debug hook
function api() {
  return {
    ready: true, state, THREE, renderer, camera, controls, setTime, setZoom, rotateBy, placeCamera, render,
    set(opts) { Object.assign(state, opts); $('chkPalette').checked = state.palette; $('chkOutline').checked = state.outline; $('chkCel').checked = state.cel; applyTime(); },
    cellHeight: (x, y) => cellHeight(world.layout, x, y), world, scene, BILLBOARD_TILT, CAM, mats,
  };
}

boot().catch((e) => { console.error(e); msg(`${e.message}\nServe the repo root over HTTP (python3 -m http.server) and open /tools/viewer-3d/ — file:// will not work.`); $('status').textContent = 'error'; });
