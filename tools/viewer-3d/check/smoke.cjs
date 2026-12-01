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
  await page.goto(`http://127.0.0.1:${port}/tools/viewer-3d/index.html${local ? '?local' : ''}`);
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
      return { unique: seen.size, off, inkN, lum: lum / (img.d.length / 4), gold, px: img.d.length / 4 };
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

    // ---- animation: pause the clock and step it by hand so every measurement is deterministic
    S.state.animate = false; S.placeCamera(20, 1.8, 21.5, 52, 0); S.setZoom(1); S.setTime(0.333);
    const L = S.world.life, U = S.world.tiles.uniform.uAnimXY.value;
    const f0 = grab(), xy0 = U.map((v) => v.toArray().join());
    S.step(0.5);
    const f1 = grab(), xy1 = U.map((v) => v.toArray().join());
    let moved = 0; for (let i = 0; i < f0.d.length; i += 4) if (f0.d[i] !== f1.d[i] || f0.d[i + 1] !== f1.d[i + 1]) moved++;
    out.anim = { moved, tileFramesChanged: xy0.filter((v, i) => v !== xy1[i]).length, lockedOff: stats(f1, allowed('noon'), pal.ink).off };
    // walkers: 30 s at 60 fps -> speed cap, per-frame step, acceleration, full 4-frame cycle, real distance covered
    const dt = 1 / 60, wk = [];
    for (const w of L.walkers) wk.push({ id: w.id, vmax: w.vmax, last: [w.x, w.z], v: null, maxV: 0, maxStep: 0, maxAcc: 0, dist: 0, frames: new Set() });
    for (let f = 0; f < 60 * 30; f++) {
      S.step(dt);
      L.walkers.forEach((w, i) => {
        const k = wk[i], st = Math.hypot(w.x - k.last[0], w.z - k.last[1]), v = [(w.x - k.last[0]) / dt, (w.z - k.last[1]) / dt];
        if (k.v) k.maxAcc = Math.max(k.maxAcc, Math.hypot(v[0] - k.v[0], v[1] - k.v[1]) / dt);
        k.maxStep = Math.max(k.maxStep, st); k.maxV = Math.max(k.maxV, st / dt); k.dist += st; k.v = v; k.last = [w.x, w.z];
        k.frames.add(w.frame().split('_').pop());
      });
    }
    out.walk = wk.map((k) => ({ ...k, frames: [...k.frames].sort(), last: undefined, v: undefined }));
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
  check(L('night_locked').gold > 3 * Math.max(1, L('noon_locked').gold), 'warm #E4C98D window/lantern glow appears at night', `${L('noon_locked').gold} -> ${L('night_locked').gold} px`);
  check(report.rotateDiff > 200, 'orbit rotation changes the image');
  check(report.celRawUnique < report.smoothUnique, 'cel bands use fewer shades than smooth Lambert', `${report.celRawUnique} < ${report.smoothUnique}`);
  check(report.res480.w === 480 * report.res480.scale && report.res480.h === 270 * report.res480.scale, 'internal 480x270 render target', `canvas ${report.res480.w}x${report.res480.h}`);
  check(Math.abs(report.zoom.half / report.zoom.double - 4) < 1e-6, 'zoom is locked to 0.5x/1x/2x steps (24px texel density)');
  check(report.counts.buildings === 19 && report.counts.billboards === 18, '19 buildings + 18 billboards (12 villagers + 6 professions)');
  const C = report.counts;
  check(C.walkers >= 4 && C.trees >= 40 && C.boats === 4 && C.gulls === 3 && C.puffs >= 20 && C.animatedTiles >= 5,
    'new elements: walkers, trees, boats, gulls, smoke, animated tiles', JSON.stringify({ w: C.walkers, t: C.trees, b: C.boats, g: C.gulls, p: C.puffs, a: C.animatedTiles, sprites: C.sprites }));
  check(report.anim.moved > 500, 'stepping the clock animates the scene', `${report.anim.moved} px changed in 0.5 s`);
  check(report.anim.tileFramesChanged >= 3, 'water / river / lava tiles flip frames', `${report.anim.tileFramesChanged} groups changed`);
  check(report.anim.lockedOff === 0, 'animated frame is still 100% on-palette');
  for (const w of report.walk) {
    check(w.frames.join() === 'idle,walking-a,walking-b,walking-c,walking-d', `walker ${w.id}: full 4-frame walk cycle + idle`, w.frames.join(' '));
    check(w.dist > 30, `walker ${w.id}: swift (covers > 30 tiles in 30 s)`, `${w.dist.toFixed(1)} tiles, peak ${w.maxV.toFixed(2)} t/s`);
    check(w.maxStep < 0.06 && w.maxV < w.vmax * 1.3, `walker ${w.id}: smooth (no teleport, speed capped)`, `max step ${w.maxStep.toFixed(3)} tiles/frame, vmax ${w.vmax.toFixed(2)}`);
    check(w.maxAcc < 45, `walker ${w.id}: no velocity jumps (eased starts/stops, rounded corners)`, `peak accel ${w.maxAcc.toFixed(1)} tiles/s^2`);
  }

  await browser.close(); server.close();
  console.log(failed ? `\n${failed} check(s) FAILED` : '\nall viewer checks passed');
  process.exit(failed ? 1 : 0);
})().catch((e) => { console.error(e); process.exit(2); });
