#!/usr/bin/env node
// Headless smoke test for the HD-2D viewer: serves the repo, loads the page in Chromium (software WebGL) and measures
// the pixels the shaders actually produce.
//
//   NODE_PATH=$(npm root -g) node tools/viewer-3d/check/smoke.cjs        # needs `playwright` (npm i -g playwright)
//
// Uses ./vendor/three if present (loaded with ?local), otherwise the CDN. Exit code 0 = all checks passed.
const http = require('http'), fs = require('fs'), path = require('path');
const { chromium } = require('playwright');

const ROOT = path.resolve(__dirname, '../../..');
const MIME = { '.html': 'text/html', '.js': 'text/javascript', '.json': 'application/json', '.png': 'image/png', '.md': 'text/plain' };
const server = http.createServer((req, res) => {
  const f = path.join(ROOT, decodeURIComponent(req.url.split('?')[0]));
  if (!f.startsWith(ROOT) || !fs.existsSync(f) || fs.statSync(f).isDirectory()) { res.writeHead(404); return res.end(); }
  res.writeHead(200, { 'content-type': MIME[path.extname(f)] || 'application/octet-stream' });
  fs.createReadStream(f).pipe(res);
});

let failed = 0;
const check = (ok, name, detail = '') => { console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? '  — ' + detail : ''}`); if (!ok) failed++; };

(async () => {
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  const port = server.address().port;
  const local = fs.existsSync(path.join(__dirname, '../vendor/three/build/three.module.js'));
  const browser = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] });
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  page.on('console', (m) => { if (m.type() === 'error' || /THREE\.WebGLProgram|shader/i.test(m.text()) && m.type() !== 'warning') errors.push(m.text()); });
  const URL_ = (q) => `http://127.0.0.1:${port}/tools/viewer-3d/index.html?${[local ? 'local' : '', q].filter(Boolean).join('&')}`;
  await page.goto(URL_('nosim'));                   // the rendering/animation checks run without the live simulation
  await page.waitForFunction(() => window.__strata && window.__strata.ready, null, { timeout: 60000 });
  await page.waitForTimeout(500);
  check(errors.length === 0, 'no page errors / shader compile errors', errors.slice(0, 2).join(' | '));

  // Everything below runs in the page: read the rendered canvas back right after a render() call.
  const report = await page.evaluate(async () => {
    const S = window.__strata, pal = S.world.palette, light = S.world.lighting;
    const hex = (r, g, b) => '#' + [r, g, b].map((v) => v.toString(16).padStart(2, '0')).join('').toUpperCase();
    const grab = () => {
      S.render();
      const c = S.renderer.domElement, o = document.createElement('canvas'); o.width = c.width; o.height = c.height;
      const x = o.getContext('2d', { willReadFrequently: true }); x.drawImage(c, 0, 0);
      return { w: c.width, h: c.height, d: x.getImageData(0, 0, c.width, c.height).data };
    };
    const allowed = (state) => new Set([...Object.values(pal), ...(light[state] ? Object.values(light[state]) : [])]);
    const warmPairs = (img) => {                 // lit window glass: PALE GOLD pixel directly above a BRASS pixel (low-res grid)
      const k = S.state.scale, pg = pal.pale_gold, br = pal.brass; let n = 0;
      const at = (x, y) => { const i = (y * k * img.w + x * k) * 4; return hex(img.d[i], img.d[i + 1], img.d[i + 2]); };
      for (let y = 0; y < img.h / k - 1; y++) for (let x = 0; x < img.w / k; x++) if (at(x, y) === pg && at(x, y + 1) === br) n++;
      return n;
    };
    const stats = (img, ok, ink) => {
      const seen = new Map(); let off = 0, inkN = 0, lum = 0, gold = 0;
      for (let i = 0; i < img.d.length; i += 4) {
        const h = hex(img.d[i], img.d[i + 1], img.d[i + 2]);
        seen.set(h, (seen.get(h) || 0) + 1);
        if (!ok.has(h)) off++;
        if (h === ink) inkN++;
        if (h === pal.pale_gold) gold++;
        lum += img.d[i] + img.d[i + 1] + img.d[i + 2];
      }
      return { unique: seen.size, off, inkN, lum: lum / (img.d.length / 4), gold, px: img.d.length / 4, warm: warmPairs(img) };
    };
    const out = {};
    for (const [name, t] of [['noon', 0.333], ['night', 1], ['sunset', 0.667], ['dawn', 0]]) {
      S.set({ palette: true, outline: true, cel: true }); S.setTime(t);
      const a = grab(); out[name + '_locked'] = stats(a, allowed(name), pal.ink);
      if (name === 'noon') {                       // integer pixel scale: every k x k block is uniform
        const k = S.state.scale; let bad = 0, n = 0;
        for (let y = 0; y < a.h; y += k * 7) for (let x = 0; x < a.w; x += k * 5) {
          const p = (y * a.w + x) * 4;
          for (let dy = 0; dy < k; dy++) for (let dx = 0; dx < k; dx++) {
            const q = ((y + dy) * a.w + x + dx) * 4;
            if (a.d[q] !== a.d[p] || a.d[q + 1] !== a.d[p + 1] || a.d[q + 2] !== a.d[p + 2]) bad++;
          }
          n++;
        }
        out.blocks = { k, bad, n, canvas: [a.w, a.h] };
      }
      S.set({ palette: false }); const r = grab(); out[name + '_raw'] = stats(r, allowed(name), pal.ink);
    }
    S.setTime(0.333); S.set({ palette: true, outline: false }); out.noon_noink = stats(grab(), allowed('noon'), pal.ink);
    S.set({ outline: true });
    const before = grab(); S.rotateBy(45); const rot = grab();
    let diff = 0; for (let i = 0; i < before.d.length; i += 4 * 17) if (before.d[i] !== rot.d[i]) diff++;
    out.rotateDiff = diff; S.rotateBy(-45);
    S.set({ cel: false, palette: false }); out.smoothUnique = stats(grab(), allowed('noon'), pal.ink).unique;
    S.set({ cel: true, palette: false }); out.celRawUnique = stats(grab(), allowed('noon'), pal.ink).unique; S.set({ palette: true });
    const sel = document.getElementById('selRes'); sel.value = '480x270'; sel.dispatchEvent(new Event('change'));
    const g2 = grab(); out.res480 = { w: g2.w, h: g2.h, scale: S.state.scale };
    sel.value = '640x360'; sel.dispatchEvent(new Event('change'));
    S.setZoom(0); const z0 = S.camera.right; S.setZoom(2); const z2 = S.camera.right; S.setZoom(1);
    out.zoom = { half: z0, double: z2 };
    out.inkHex = pal.ink; out.counts = S.world.counts;
    const C2 = () => S.world.counts;

    // ---- isometric diorama camera: 45 deg yaw / 38 deg pitch on load and on both presets
    const deg = (r) => r * 180 / Math.PI;
    const angles = () => ({ yaw: deg(S.controls.getAzimuthalAngle()), pitch: 90 - deg(S.controls.getPolarAngle()) });
    out.cam = { initial: angles() };
    S.placeCamera(20, 1.8, 6, 70, 10); document.getElementById('viewVillage').click(); out.cam.village = angles();
    S.placeCamera(20, 1.8, 6, 70, 10); document.getElementById('viewIsland').click(); out.cam.island = angles();
    document.getElementById('viewVillage').click();

    // ---- billboards (characters + props) lean back ~20 deg toward the camera
    S.render();
    const up = S.world.layer.uniforms.uUp.value;                    // moving sprites: one instanced layer, tilted basis
    const mx = new S.THREE.Matrix4(), q = new S.THREE.Quaternion(), e = new S.THREE.Euler(0, 0, 0, 'YXZ');
    S.world.props.getMatrixAt(0, mx); mx.decompose(new S.THREE.Vector3(), q, new S.THREE.Vector3()); e.setFromQuaternion(q, 'YXZ');
    out.tilt = { billboardX: -deg(Math.acos(Math.min(1, up.y))), propX: deg(e.x), want: -deg(S.BILLBOARD_TILT), propsInstanced: S.world.props.isInstancedMesh === true };

    // ---- cliff walls: every vertical face samples the scree tile
    const man = await (await fetch('../../assets/packed/manifest.json')).json();
    const sc = man.assets.find((a) => a.id === 'terrain_highland_origins_scree-a_base'), sw = man.sheets.sprites.size;
    const want = [sc.x / sw[0], sc.y / sw[1], 24 / sw[0], 24 / sw[1]];
    const g = S.world.terrain.geometry, nor = g.attributes.normal.array, rect = g.attributes.aRect.array;
    let walls = 0, wrong = 0, tops = 0;
    for (let i = 0; i < nor.length / 3; i++) {
      if (Math.abs(nor[i * 3 + 1]) < 0.1) {
        walls++;
        for (let k = 0; k < 4; k++) if (Math.abs(rect[i * 4 + k] - want[k]) > 1e-6) { wrong++; break; }
      } else tops++;
    }
    out.cliffs = { walls, wrong, tops };

    // ---- props scatter: manifest sprites, off-grid, one draw call
    const L = S.world.layout, ids = new Set(L.props.map((p) => p.sprite));
    const offGrid = L.props.filter((p) => Math.abs(p.x - Math.round(p.x)) > 0.1 && Math.abs(p.y - Math.round(p.y)) > 0.1).length;
    const cells = new Set(L.buildings.map((b) => b.x + ',' + b.y));
    out.props = { n: L.props.length, kinds: ids.size, inManifest: [...ids].every((i) => man.assets.some((a) => a.id === i)),
      offGrid, onBuilding: L.props.filter((p) => cells.has(Math.floor(p.x) + ',' + Math.floor(p.y))).length,
      instances: S.world.props.count };

    // ---- lanterns: no THREE lights, ground decals fade in at night
    let lights = 0, decals = 0; S.scene.traverse((o) => { if (o.isLight) lights++; if (o.material && o.material.blending === S.THREE.CustomBlending) decals++; });
    S.setTime(0.333); const dayA = S.world.decals.map((d) => d.mat.uniforms.uAlpha.value);
    S.setTime(1); const nightA = S.world.decals.map((d) => d.mat.uniforms.uAlpha.value);
    out.lanterns = { lights, decals, dayMax: Math.max(...dayA), nightMin: Math.min(...nightA) };

    // ---- O(1) palette lock: one 256x64 3D-LUT texture, no loop in the shader, night costs the same as noon
    const pm = S.mats.palette, tex = pm.uniforms.tLut3D.value;
    out.lut3d = { w: tex.image.width, h: tex.image.height, loops: /for\s*\(/.test(pm.fragmentShader), fetches: (pm.fragmentShader.match(/texelFetch/g) || []).length };
    const time = (t) => { S.setTime(t); const gl = S.renderer.getContext(), px = new Uint8Array(4); S.render(); gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px);
      const t0 = performance.now(); for (let i = 0; i < 8; i++) { S.render(); gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px); } return (performance.now() - t0) / 8; };
    out.ms = { noon: time(0.333), night: time(1) }; S.setTime(0.333);
    // ---- animation: pause the clock and step it by hand so every measurement is deterministic
    S.state.animate = false; document.getElementById('viewVillage').click(); S.setZoom(1); S.setTime(0.333);
    const life = S.world.life, U = S.world.tiles.uniform.uAnimXY.value;
    const f0 = grab(), xy0 = U.map((v) => v.toArray().join());
    S.step(0.5);
    const f1 = grab(), xy1 = U.map((v) => v.toArray().join());
    let moved = 0; for (let i = 0; i < f0.d.length; i += 4) if (f0.d[i] !== f1.d[i] || f0.d[i + 1] !== f1.d[i + 1]) moved++;
    out.anim = { moved, tileFramesChanged: xy0.filter((v, i) => v !== xy1[i]).length, lockedOff: stats(f1, allowed('noon'), pal.ink).off };
    // walkers: 30 s at 60 fps -> speed cap, per-frame step, acceleration, full 4-frame cycle, real distance covered
    const dt = 1 / 60, wk = [];
    for (const w of life.walkers) wk.push({ id: w.id, vmax: w.vmax, last: [w.x, w.z], v: null, maxV: 0, maxStep: 0, maxAcc: 0, dist: 0, frames: new Set() });
    for (let f = 0; f < 60 * 30; f++) {
      S.step(dt);
      life.walkers.forEach((w, i) => {
        const k = wk[i], st = Math.hypot(w.x - k.last[0], w.z - k.last[1]), v = [(w.x - k.last[0]) / dt, (w.z - k.last[1]) / dt];
        if (k.v) k.maxAcc = Math.max(k.maxAcc, Math.hypot(v[0] - k.v[0], v[1] - k.v[1]) / dt);
        k.maxStep = Math.max(k.maxStep, st); k.maxV = Math.max(k.maxV, st / dt); k.dist += st; k.v = v; k.last = [w.x, w.z];
        k.frames.add(w.frame().split('_').pop());
      });
    }
    out.walk = wk.map((k) => ({ ...k, frames: [...k.frames].sort(), last: undefined, v: undefined }));

    // ================= hd2d-viewer tasks t1-t8 =================
    {
    const village = () => { document.getElementById('viewVillage').click(); S.setZoom(1); };
    const lumOf = (d, i) => d[i] + d[i + 1] + d[i + 2];
    const pxDiff = (a, b) => { let n = 0; for (let i = 0; i < a.d.length; i += 4) if (a.d[i] !== b.d[i] || a.d[i + 1] !== b.d[i + 1] || a.d[i + 2] !== b.d[i + 2]) n++; return n; };
    const setClock = (t) => { life.clock = t; S.step(0); };
    // t1 shadows: same frame at a low sun with shadows on vs off
    village(); S.setTime(0.6); S.set({ shadows: true }); const shOn = grab();
    S.set({ shadows: false }); const shOff = grab(); S.set({ shadows: true });
    let darker = 0; for (let i = 0; i < shOn.d.length; i += 4) if (lumOf(shOn.d, i) + 30 < lumOf(shOff.d, i)) darker++;
    out.t1 = { darker, size: S.world.shadow.target.width, lockedOff: stats(shOn, allowed('sunset'), pal.ink).off,
      tagged: ['terrain', 'bMesh', 'props', 'canopy'].map((k) => (S.world[k] || {}).userData?.shadow) };
    // t2 water: two clock values inside the SAME tile-animation frame -> only swell + glints can differ on the sea
    S.placeCamera(9, 1, 26, 52, 45); S.setZoom(1); S.setTime(0.05);
    setClock(0.05); const w0 = grab(); setClock(0.30); const w1 = grab();
    out.t2 = { seaChanged: pxDiff(w0, w1), mask: S.world.light && null };
    out.t2.mask = Array.from(S.world.terrain.material.uniforms.uWaterMask.value).filter((v) => v > 0).length;
    // t3 camera: a drag that ends off-lattice settles back to 45/38; Q/E turns land on the lattice; free orbit keeps it
    village();
    S.placeCamera(20, 1.8, 21.5, 90 - 50, 63); S.settle(); for (let i = 0; i < 40; i++) S.stepTween(1 / 60);
    const settled = { yaw: deg(S.controls.getAzimuthalAngle()), pitch: 90 - deg(S.controls.getPolarAngle()) };
    S.turn(45); for (let i = 0; i < 40; i++) S.stepTween(1 / 60);
    const turned = deg(S.controls.getAzimuthalAngle());
    S.state.freeOrbit = true; S.placeCamera(20, 1.8, 21.5, 90 - 50, 63); S.settle(); for (let i = 0; i < 40; i++) S.stepTween(1 / 60);
    const free = deg(S.controls.getAzimuthalAngle()); S.state.freeOrbit = false;
    out.t3 = { settled, turned, free };
    // t4 volume
    out.t4 = { canopies: C2().canopies, ridges: C2().ridges };
    // t5 directions: placeholders now; a synthetic side/back sequence must be picked up when present
    village(); setClock(0);
    const seen = new Set(); for (let f = 0; f < 60 * 12; f++) { S.step(1 / 60); life.walkers.forEach((x) => seen.add(x.view)); }
    const w = life.walkers[0], name = w.seq.name;
    const before = { placeholder: life.viewStats.placeholder, n: life.walkers.filter((x) => x.view !== 'front').length };   // side/back with no art yet
    // a stand-in "side" cycle made only of each walker's idle frame: unmistakable while walking
    const fakes = life.walkers.map((x) => ({ ...x.seq, name: x.seq.name + '-side', frames: [x.seq.rest, x.seq.rest, x.seq.rest, x.seq.rest] }));
    life.walkers.forEach((x, i) => { x.views.side = fakes[i]; });
    S.placeCamera(20, 1.8, 21.5, 52, 0);                          // yaw 0: the main street runs screen-horizontal
    let usedFake = false;
    for (let f = 0; f < 60 * 20 && !usedFake; f++) {
      S.step(1 / 60);
      life.walkers.forEach((x, i) => { if (x.view === 'side' && x.moving && x.frame() === fakes[i].rest) usedFake = true; });
    }
    life.walkers.forEach((x) => { x.views.side = null; });
    out.t5 = { seen: [...seen].sort(), before, usedFake };
    // t6 foam: foam strips visible on the coast
    S.placeCamera(9, 1, 26, 52, 45); S.setZoom(2); S.setTime(0.333); setClock(1.0);
    const fOn = grab(); S.world.foam.visible = false; const fOff = grab(); S.world.foam.visible = true;
    out.t6 = { edges: C2().foamEdges, px: pxDiff(fOn, fOff), procedural: S.world.foam.userData.sequence === null };
    // t7 seasons: layered changes, still 100% on-palette
    village(); S.setTime(0.333); S.setSeason('summer'); const su = grab();
    S.setSeason('winter'); const wi = grab(); S.setSeason('autumn'); const au = grab(); S.setSeason('summer');
    let bone = 0; const boneHex = pal.bone; for (let i = 0; i < wi.d.length; i += 4) if (hex(wi.d[i], wi.d[i + 1], wi.d[i + 2]) === boneHex) bone++;
    out.t7 = { winterDiff: pxDiff(su, wi), autumnDiff: pxDiff(su, au), bone, offW: stats(wi, allowed('noon'), pal.ink).off,
      offA: stats(au, allowed('noon'), pal.ink).off, art: S.state.seasonArt };
    // t8 cutaway: open everything; click-pick the civic hall by projecting its centre
    village(); S.setZoom(2); S.placeCamera(20, 1.8, 21.5, 52, 45); S.state.cutMode = 'off'; S.updateCut(); const closed = grab();
    S.state.cutMode = 'all'; S.updateCut(); const open = grab(); S.state.cutMode = 'off'; S.updateCut();
    const bi = S.world.layout.buildings.findIndex((b) => b.variant === 'civic-a'), B = S.world.layout.buildings[bi];
    const v = new S.THREE.Vector3(B.x + 0.5, S.cellHeight(B.x, B.y) + 0.35, B.y + 0.5).project(S.camera);
    const picked = S.pickBuilding(v.x, v.y);
    out.t8 = { diff: pxDiff(closed, open), picked, want: bi, pieces: C2().interiorPieces, placeholders: C2().interiorPlaceholders,
      offOpen: stats(open, allowed('noon'), pal.ink).off };
    village(); S.state.cutMode = 'near';
    }
    return out;
  });

  const L = (k) => report[k];
  for (const s of ['noon', 'night', 'sunset', 'dawn']) {
    check(L(s + '_locked').off === 0, `palette-lock @ ${s}: 0 off-palette pixels`, `${L(s + '_locked').unique} unique colours of ${L(s + '_locked').px}`);
    check(L(s + '_raw').off > 2000, `palette-lock OFF @ ${s}: shader visibly does the work`, `${L(s + '_raw').off} off-palette pixels, ${L(s + '_raw').unique} unique`);
    check(L(s + '_locked').unique < L(s + '_raw').unique, `palette-lock reduces colour count @ ${s}`);
  }
  check(report.blocks.bad === 0, `pixel-locked: every ${report.blocks.k}x${report.blocks.k} block uniform (integer nearest upscale)`, `canvas ${report.blocks.canvas.join('x')}`);
  check(L('noon_locked').inkN > 1.3 * L('noon_noink').inkN && L('noon_locked').inkN > 300, 'ink outline adds #171916 pixels', `${L('noon_noink').inkN} -> ${L('noon_locked').inkN}`);
  check(L('night_locked').lum < 0.7 * L('noon_locked').lum, 'night is darker than noon', `${L('night_locked').lum.toFixed(0)} < ${L('noon_locked').lum.toFixed(0)}`);
  check(L('night_locked').warm >= 20 && L('night_locked').warm > 3 * Math.max(1, L('noon_locked').warm), 'warm #E4C98D-over-#D0AE71 window glow appears at night', `${L('noon_locked').warm} -> ${L('night_locked').warm} glass pairs`);
  check(report.rotateDiff > 200, 'orbit rotation changes the image');
  check(report.celRawUnique < report.smoothUnique, 'cel bands use fewer shades than smooth Lambert', `${report.celRawUnique} < ${report.smoothUnique}`);
  check(report.res480.w === 480 * report.res480.scale && report.res480.h === 270 * report.res480.scale, 'internal 480x270 render target', `canvas ${report.res480.w}x${report.res480.h}`);
  check(Math.abs(report.zoom.half / report.zoom.double - 4) < 1e-6, 'zoom is locked to 0.5x/1x/2x steps (24px texel density)');
  check(report.counts.buildings === 19 && report.counts.billboards === 18, '19 buildings + 18 billboards (12 villagers + 6 professions)');
  const near = (a, b2, t = 0.01) => Math.abs(a - b2) < t;
  const c = report.cam;
  check([c.initial, c.village, c.island].every((a) => near(a.yaw, 45) && near(a.pitch, 38)), 'isometric camera: 45° yaw / 38° pitch on load + Village + Island presets',
    `${c.initial.yaw.toFixed(1)}°/${c.initial.pitch.toFixed(1)}°`);
  check(near(report.tilt.billboardX, report.tilt.want, 0.01) && near(report.tilt.propX, report.tilt.want, 0.01) && report.tilt.propsInstanced,
    'billboards + props lean back 20° toward the camera', `characters ${report.tilt.billboardX.toFixed(1)}°, props ${report.tilt.propX.toFixed(1)}°`);
  check(report.cliffs.walls > 1000 && report.cliffs.wrong === 0, 'every cliff side wall samples the scree tile', `${report.cliffs.walls} wall verts, ${report.cliffs.wrong} wrong`);
  check(report.props.n >= 150 && report.props.kinds >= 9 && report.props.inManifest && report.props.instances === report.props.n && report.props.onBuilding === 0,
    'prop scatter from manifest sprites, one instanced draw call, none on buildings', `${report.props.n} props, ${report.props.kinds} sprite kinds`);
  check(report.props.offGrid / report.props.n > 0.85, 'props sit off the tile grid (sub-tile offsets)', `${report.props.offGrid}/${report.props.n}`);
  check(report.lanterns.lights === 0 && report.lanterns.decals === 12 && report.lanterns.dayMax === 0 && report.lanterns.nightMin > 0.1,
    'lanterns are emissive ground decals (0 lights), pools fade in at night', `${report.lanterns.decals} decals`);
  check(report.lut3d.w === 256 && report.lut3d.h === 64 && !report.lut3d.loops && report.lut3d.fetches === 1, 'palette lock = ONE texelFetch into the 256x64 3D LUT, no shader loop');
  check(report.ms.night < 1.5 * report.ms.noon, 'night frame cost ~ noon frame cost (no per-lantern / per-palette loops)', `${report.ms.noon.toFixed(1)} ms noon, ${report.ms.night.toFixed(1)} ms night (software GL)`);
  const C = report.counts;
  check(C.walkers >= 4 && C.boats === 4 && C.gulls === 3 && C.puffs >= 20 && C.animatedTiles >= 5,
    'moving elements: walkers, boats, gulls, smoke, animated tiles', JSON.stringify({ w: C.walkers, b: C.boats, g: C.gulls, p: C.puffs, a: C.animatedTiles, sprites: C.sprites }));
  check(report.anim.moved > 500, 'stepping the clock animates the scene', `${report.anim.moved} px changed in 0.5 s`);
  check(report.anim.tileFramesChanged >= 3, 'water / river / lava tiles flip frames', `${report.anim.tileFramesChanged} groups changed`);
  check(report.anim.lockedOff === 0, 'animated frame is still 100% on-palette');
  for (const w of report.walk) {
    check(w.frames.join() === 'idle,walking-a,walking-b,walking-c,walking-d', `walker ${w.id}: full 4-frame walk cycle + idle`, w.frames.join(' '));
    check(w.dist > 30, `walker ${w.id}: swift (covers > 30 tiles in 30 s)`, `${w.dist.toFixed(1)} tiles, peak ${w.maxV.toFixed(2)} t/s`);
    check(w.maxStep < 0.06 && w.maxV < w.vmax * 1.3, `walker ${w.id}: smooth (no teleport, speed capped)`, `max step ${w.maxStep.toFixed(3)} tiles/frame, vmax ${w.vmax.toFixed(2)}`);
    check(w.maxAcc < 45, `walker ${w.id}: no velocity jumps (eased starts/stops, rounded corners)`, `peak accel ${w.maxAcc.toFixed(1)} tiles/s^2`);
  }

  // ---- playable demo: the real simulation (only when the sim bundle has been built: node tools/viewer-3d/build-sim.mjs)
  const bundle = path.join(__dirname, '../vendor/strata-sim.js');
  if (fs.existsSync(bundle)) {
    // reference: the same bundle in Node, 1 year of seed 42 (the CLI gives the same hash: `pnpm sim --seed 42 --years 1 --world life`)
    const SB = await import(bundle);
    const d = SB.SIM_DATA;
    let nodeHash, mode;
    if (SB.Game) {                                   // sim line with its own player game (M5+): the viewer plays that
      const g = new SB.Game(42, 'gentle'); g.advance(24 * 336, 1e12, () => 0);
      nodeHash = g.sim.stateHash(); mode = 'game';
    } else {
      const ref = SB.Simulation.create(SB.createLifeDefinition(SB.parseWorldData(d.world.goods, d.world.terrain, d.world.world, d.world.names),
        SB.parseMindData(d.people.mind, d.people.verbs, d.people.quirks)), { seed: 42, maxEntities: 4096, keepEventLog: false });
      ref.advanceTicks(24 * 336);
      nodeHash = ref.stateHash(); mode = 'life';
    }
    const dp = await browser.newPage({ viewport: { width: 1280, height: 720 } });
    dp.on('pageerror', (e) => errors.push(e.message));
    await dp.goto(URL_('nointro'));
    await dp.waitForFunction(() => window.__strata && window.__strata.world.demoReady === true, null, { timeout: 60000 });
    const D = await dp.evaluate(async () => {
      const S = window.__strata, B = S.bridge, demo = S.demo, out = {};
      B.setSpeed('paused');
      const fresh = new B.constructor();                      // an independent worker: same seed, same year
      await fresh.start(42); await fresh.advance(24 * 336);
      out.hash = (await fresh.hash()).hash; fresh.worker.terminate();
      out.commands = B.meta.commands; out.towns = B.meta.names.length; out.mode = B.meta.mode;
      for (let i = 0; i < 14; i++) await B.advance(24);
      const v = B.view, L = S.world.life, byId = new Map(v.people.map((p) => [p.id, p]));
      out.people = v.people.length;
      out.season = S.state.season === ['spring', 'summer', 'autumn', 'winter'][v.cal.season];
      // walkers stand still exactly when their person's week keeps them home (or hungry)
      const OUT = new Set(['work', 'spend', 'socialize', 'help', 'quarrel']);
      out.holdOk = L.walkers.every((w, k) => { const p = byId.get(demo.slots[k]); return w.hold === (!p || !OUT.has(p.verb) || p.hunger >= 50); });
      out.focusOnScreen = demo.slots.includes(demo.focusId);
      out.posed = L.people.filter((p) => p.override).length;
      await demo.refreshFocus(true);
      out.ledger = document.getElementById('demoLifeBody').innerText.includes(demo.lastPerson?.name ?? `Villager #${demo.focusId}`);
      out.town = document.getElementById('demoTownBody').innerText.includes(v.towns[v.focus].name);
      out.chron = document.querySelectorAll('#demoChronBody .ev').length;
      // a year turns -> the omen card pauses time; a blight is a real command that the next view reflects
      for (let d = 0; d < 336 && !demo.card; d++) await B.advance(24);
      out.card = !!demo.card && B.speed === 'paused';
      [...document.querySelectorAll('#demoCardOptions button')].find((b) => /blight|withhold/i.test(b.textContent)).click();
      await new Promise((r) => setTimeout(r, 100)); B.setSpeed('paused');
      await B.advance(2);
      out.lever = B.view.towns[B.view.focus].lever;
      out.ordered = B.view.feed.some((e) => e.type === 'command.issued');
      if (B.meta.mode === 'game') {                 // M5: names, ages and kin reach the ledger; goals and providence the HUD
        await demo.refreshFocus(true);
        out.named = !!demo.lastPerson.name && typeof demo.lastPerson.age === 'number' && document.getElementById('demoLifeBody').innerText.includes(demo.lastPerson.name);
        out.goals = document.getElementById('demoTownBody').innerText.includes('providence');
      }
      const withCause = B.view.feed.find((e) => e.causes.length);
      out.why = withCause ? (await B.why(withCause.id)).length : 0;
      // Life mode (M7, when the sim has life.choose): the day before the followed person's decision day, their week is yours
      if (B.has('life.choose')) {
        if (demo.card) document.querySelectorAll('#demoCardOptions button')[1]?.click();   // close any open year card
        await new Promise((r) => setTimeout(r, 50)); B.setSpeed('paused');
        await demo.refreshFocus(true);
        const p = demo.lastPerson;
        for (let d = 0; d < 8 && (B.view.cal.dayIndex + 1) % 7 !== p.dayOffset; d++) await B.advance(24);
        B.setSpeed('normal'); demo.lastLifeWeek = null;
        await demo.maybeLifeCard(p);
        out.lifeCard = !!demo.card && B.speed === 'paused';
        const pick = [...document.querySelectorAll('#demoCardOptions button')].find((b) => !/let them decide/i.test(b.textContent));
        out.picked = pick?.textContent;
        pick?.click();
        await new Promise((r) => setTimeout(r, 100)); B.setSpeed('paused');
        await B.advance(24 * 2);
        out.chosen = B.view.feed.some((e) => e.type === 'mind.chosen' && e.actors[0] === p.id);
        out.lifeTail = [p.id, p.dayOffset, B.view.cal.dayIndex, ...B.view.feed.slice(-6).map((e) => e.type + '@' + e.tick + ' ' + e.actors.join('/'))];
      }
      // onboarding card + the end of a followed life (obituary -> continue as heir)
      demo.welcome(); out.welcome = !!demo.card && /Strata/.test(demo.card.title);
      document.querySelector('#demoCardOptions button').click(); await new Promise((r) => setTimeout(r, 50)); B.setSpeed('paused');
      if (B.meta.mode === 'game') {
        await demo.refreshFocus(true);
        const real = demo.lastPerson;                    // a real lineage record (with children) attached to a gone id
        demo.focusId = 99999999; demo.lastPerson = { ...real, id: 99999999, alive: true };
        demo.assignSlots(B.view);
        for (let k = 0; k < 40 && !demo.card; k++) await new Promise((r) => setTimeout(r, 25));
        out.obit = demo.card?.title ?? null;
        out.obitOptions = [...document.querySelectorAll('#demoCardOptions button')].map((b) => b.textContent);
        out.hadKids = (real.children?.length ?? 0) > 0;
        const heirBtn = [...document.querySelectorAll('#demoCardOptions button')].find((b) => /heir/i.test(b.textContent));
        heirBtn?.click(); await new Promise((r) => setTimeout(r, 100)); B.setSpeed('paused');
        out.followsHeir = !!heirBtn && demo.focusId !== 99999999 && (real.children ?? []).some((c) => c.id === demo.focusId);
      }
      return out;
    });
    check(D.welcome, 'demo: onboarding card explains the goal and controls');
    if (D.obit !== undefined) check(!!D.obit && D.obitOptions.length >= 2 && (!D.hadKids || D.followsHeir),
      'demo (M7): a followed life ends -> obituary card -> continue as the heir', `${D.obit} · ${D.obitOptions.join(' | ')}`);
    if (D.lifeCard !== undefined) check(D.lifeCard && D.chosen, 'demo (M7): Life mode card chooses the followed person\'s week (life.choose -> mind.chosen)', `picked "${D.picked}"${D.chosen ? '' : ' ' + JSON.stringify(D.lifeTail)}`);
    check(D.hash === nodeHash && D.mode === mode, `demo: browser worker == Node run of the sim (${mode} mode, same seed, 1 year)`, `${D.hash}`);
    check(D.commands.includes('world.setHarvest') && D.towns >= 3 && D.people > 100, 'demo: the live `life` world runs in a worker', `${D.towns} towns, ${D.people} villagers in the focus town`);
    check(D.season && D.holdOk && D.focusOnScreen && D.posed > 0, 'demo: sim state drives the island (season, who walks, poses, followed life on screen)',
      `season ${D.season}, walkers ${D.holdOk}, followed ${D.focusOnScreen}, ${D.posed} villagers posed`);
    check(errors.length === 0, 'demo: no page errors with the live simulation', errors.slice(0, 2).join(' | '));
    check(D.ledger && D.town && D.chron > 0, 'demo: town intelligence, life ledger and chronicle show sim state', `${D.chron} chronicle lines`);
    const wantLever = D.mode === 'game' ? 500 : 400;   // game: the sim line's decree (rains withheld = 50%); life: blight 40%
    check(D.card && D.lever === wantLever && D.ordered && D.why >= 1, 'demo: the new-year card pauses time and issues a real command', `lever ${D.lever}, Why? chain ${D.why}`);
    if (D.mode === 'game') check(D.named && D.goals, 'demo (M5): real names, ages and kin in the ledger; goals + providence in the HUD');
  } else console.log('SKIP  demo checks (no vendor/strata-sim.js; build it with tools/viewer-3d/build-sim.mjs)');

  // ---- hd2d-viewer t1-t8
  const T = report;
  check(T.t1.darker > 3000 && T.t1.size === 2048 && T.t1.lockedOff === 0 && T.t1.tagged.every((x) => x === 'solid' || x === 'prop'),
    't1 cast shadows: low sun darkens the ground behind casters, palette-locked', `${T.t1.darker} px darker, map ${T.t1.size}²`);
  check(T.t2.seaChanged > 40 && T.t2.mask >= 1, 't2 living water: swell + glints move within one tile frame', `${T.t2.seaChanged} px, ${T.t2.mask} sea groups`);
  check(Math.abs(T.t3.settled.yaw - 45) < 0.05 && Math.abs(T.t3.settled.pitch - 38) < 0.05 && Math.abs(T.t3.turned - 90) < 0.05 && Math.abs(T.t3.free - 63) < 0.05,
    't3 rotation settles on the 45°/38° lattice (free orbit opts out)', `settled ${T.t3.settled.yaw.toFixed(2)}°/${T.t3.settled.pitch.toFixed(2)}°, Q/E ${T.t3.turned.toFixed(2)}°, free ${T.t3.free.toFixed(1)}°`);
  check(T.t4.canopies > 30 && T.t4.ridges === 96, 't4 forest canopy masses + field furrow ridges', `${T.t4.canopies} canopies, ${T.t4.ridges} ridges`);
  check(T.t5.seen.length >= 2 && T.t5.before.placeholder === T.t5.before.n && T.t5.usedFake,
    't5 walkers choose front/side/back by view (placeholders until art; real sequences picked up)', `views ${T.t5.seen.join(',')} ${JSON.stringify(T.t5.before)} fake=${T.t5.usedFake}`);
  check(T.t6.edges > 50 && T.t6.px > 150 && T.t6.procedural, 't6 shoreline foam strips (procedural placeholder)', `${T.t6.edges} edges, ${T.t6.px} px`);
  check(T.t7.winterDiff > 50000 && T.t7.autumnDiff > 2000 && T.t7.bone > 20000 && T.t7.offW === 0 && T.t7.offA === 0,
    't7 seasons: layered snow drifts + autumn foliage, 0 off-palette', `winter ${T.t7.winterDiff} px (${T.t7.bone} snow), autumn ${T.t7.autumnDiff} px, ${T.t7.art}`);
  check(T.t8.diff > 2000 && T.t8.picked === T.t8.want && T.t8.pieces > 40 && T.t8.offOpen === 0,
    't8 cutaway: roofs lift, interiors show, click-pick works', `${T.t8.diff} px, picked #${T.t8.picked}, ${T.t8.pieces} pieces (${T.t8.placeholders} placeholder)`);

  await browser.close(); server.close();
  console.log(failed ? `\n${failed} check(s) FAILED` : '\nall viewer checks passed');
  process.exit(failed ? 1 : 0);
})().catch((e) => { console.error(e); process.exit(2); });
