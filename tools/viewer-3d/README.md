# STRATA HD-2D shader prototype

A zero-build Three.js viewer that renders the pipeline's 24×24 pixel art inside a rotatable 3D volcanic-island
diorama — without turning into "a 3D game pretending to be pixel art" (Art Bible §02/§05).

## Run it

```bash
python3 tools/art-pipeline/pipeline.py build --root .      # (re)generate the packed data the viewer reads
python3 -m http.server 8000                                # from the REPO ROOT
# open  http://localhost:8000/tools/viewer-3d/
```

* Needs a WebGL2 browser. `file://` will not work (the page `fetch`es the packed files) — serve over HTTP.
* Three.js `0.160.0` is loaded from jsDelivr. **Offline?** copy it once and add `?local`:
  `npm pack three@0.160.0 && tar xzf three-0.160.0.tgz && mkdir -p tools/viewer-3d/vendor && mv package tools/viewer-3d/vendor/three`
  → open `http://localhost:8000/tools/viewer-3d/?local` (`vendor/` is git-ignored).

## Play the demo (the real simulation)
The viewer can run the actual `@strata/sim` world (5 towns, ~1,100 people with minds, markets and harvests) in a Web Worker,
and drive the island, a town panel, a life ledger, a causal chronicle with *Why?*, and decision cards from it:
```bash
node tools/viewer-3d/build-sim.mjs <checkout of the sim line, pnpm-installed>   # -> vendor/strata-sim.js (git-ignored)
```
Then serve and open the viewer as above. `?seed=N` picks another world; `?nosim` shows the art-only viewer. The protocol,
the state → picture mapping and the requests to the sim line are in **`docs/VIEW_BRIDGE.md`**. Code: `build-sim.mjs`,
`src/sim/worker.js` (owns the Simulation), `src/sim/bridge.js` (pacing, RPC), `src/ui/demo.js` (panels, cards).

## Controls
| | |
|---|---|
| **Time of day** | Dawn / Noon / Sunset / Night buttons, or scrub the slider (`1`–`4`). Rotates the sun/moon, tints light, brings up lantern torchlight and warm `#D0AE71`/`#E4C98D` window glow, and switches the palette-lock ramp. |
| **Camera** | opens at the isometric diorama angle **45° yaw / 38° pitch** (also the *Village* and *Island* presets); drag = orbit (elevation limited to 28–62° polar), right-drag = pan, wheel / `+` `−` = zoom in locked steps **0.5× · 1× · 2×** (12 / 24 / 48 px per tile), `Q` `E` or the ⟲ ⟳ buttons = 45° turns, *Village* / *Island* presets, *Spin*. |
| **Animation** | *Pause/Play* (`Space`), *Follow walker* (`F` cycles through the walkers; right-drag to stop following). |
| **Rotation** | `Q` `E` / ⟲ ⟳ are eased 45° turns; a drag that ends off-angle eases back to 45° yaw / 38° pitch. *Free orbit* turns snapping off. |
| **Season** | Spring / Summer / Autumn / Winter buttons, or `Y` to cycle. |
| **Interiors** | *Closed* / *Near (2×)* (buildings near the view centre open at 2× zoom) / *All* (`X`); click a building to open or close it. |
| **Shadows** | *Cast shadows* checkbox or `H`. |
| **Shaders** | *Palette-lock* (`P`), *Ink outline* (`O`), *Cel bands* — switch them off to compare raw vs. 8-bit-shaded output. Internal resolution: 480×270 or 640×360. |

## What it loads
`assets/packed/manifest.json` → `sprites.png` (the texture atlas), `sprites_normal.png` (billboard normal map, same UV
layout), `palette_lut_3d.png` (256×64: four 16³ RGB→palette cubes, one per time of day), `island_layout.json` (per-cell
tile + UV rotation, materials, roads, river, 19 buildings, 12 villagers, 6 professions, 6 lanterns, **172 scatter props**) and
`data/art/palettes/strata_core_v1.json` (lighting ramps, window-glass colours).

## The four shaders (`src/shaders.js`)
1. **Pixel-locked low-res target** — the whole scene renders into an offscreen `WebGLRenderTarget`
   (480×270 / 640×360, `NearestFilter`, no MSAA, no mipmaps), then blits to the canvas at an *integer* scale only.
   Zoom is limited to 0.5/1/2×, so one world unit is always 12/24/48 whole texels.
2. **Stepped cel shading + diorama geometry** (`src/world.js`) — stepped terrain blocks (deep/shallow water, beach,
   fertile terraces, forest masses, ash/scree/peak ridges in 0.5-unit steps, lava crater) and extruded prism buildings
   (pitched gable roofs for the 4 houses, awning market, shed-roof workshop with chimney, barn, colonnaded civic hall,
   scaffold frame for *construction*, roof-hole + rubble for *damaged*), all textured from the 24×24 sprites with
   `NearestFilter`. A 3-band (shadow / midtone / highlight) toon response lights everything, plus stepped lantern
   point-lights. Citizens and professions are upright billboards; their lighting uses `sprites_normal.png`.
3. **Depth ink outline** — a 3×3 depth kernel (slope-compensated second differences, so tilted ground doesn't
   outline) draws crisp 1-px `#171916` lines on building silhouettes, roof ridges and cliff edges. Billboards are
   skipped (their sprites already carry selective outlines).
4. **Palette quantisation, O(1)** — `palette_lut_3d.png` bakes "nearest official hex" for a 16×16×16 RGB grid
   (`texel(x = r + 16·b, y = row·16 + g)`), one cube per time of day (row 0 = the 256×16 base-palette cube; dawn / sunset /
   night rows add that lighting ramp). Snapping a pixel is **one `texelFetch`** — no loop over the palette. A palette colour
   owns the cell it falls in, so exact palette colours (INK above all) snap to themselves (83 of 99 base colours
   round-trip exactly; the rest are near-duplicate pairs a 16-level cube cannot separate).

**Lanterns** are plain geometry: a post, an emissive lamp and two stepped, alpha-blended **ground decals** whose strength
fades in at dusk. There are no `PointLight`s and no per-fragment lantern loop.

**Cliffs and props.** Every vertical cliff face samples the volcanic **scree** tile (with a per-face UV offset so the strata
never line up), never the top texture turned sideways. 172 trees, palms, shrubs, reeds, boulders, crates, barrels and
haystacks from `manifest.json` are scattered (deterministically, off the tile grid) around the village ring, the forest,
shoreline and volcano as **one instanced mesh**; characters and props lean back 20° toward the camera and are stretched
1/cos(elevation − 20°) vertically so a sprite texel stays one screen pixel.

## Performance
Frame cost measured in the same software-GL environment, old viewer (per-pixel palette loop + per-fragment lantern loop)
vs this one: **66 → 20 ms at noon, 113 → 19 ms at night**, and night now costs the same as day. That is a CPU rasteriser,
not a GPU: it shows the shader work removed, not an absolute frame rate. On a real GPU the per-pixel work is one texture
fetch plus the cel shade.

Colours are raw sRGB end to end (`ColorManagement` off, no tone mapping).

## Verify (optional)
```bash
npm i -g playwright && npx playwright install chromium     # once
NODE_PATH=$(npm root -g) node tools/viewer-3d/check/smoke.cjs
```
Loads the page in headless Chromium (software WebGL) and measures the rendered pixels: palette-lock leaves **0**
off-palette pixels at all four times of day, the 2× upscale is block-uniform, the outline adds `#171916` pixels,
night is darker with window glow, cel bands cut the shade count, rotate/zoom/resolution work — plus the isometric
45°/38° presets, the 20° billboard tilt, scree on every cliff wall, the prop scatter, 0 lights / 12 lantern decals,
the single 3D-LUT fetch, and night frame cost ≈ noon.
It then steps the animation clock: tiles flip frames, the frame stays on-palette, and each walker is simulated for
30 s at 60 fps to check the full walk cycle, distance covered (swift), max per-frame step / speed cap (smooth) and peak
acceleration (no velocity jumps). The CDN may be blocked in sandboxes: vendor three.js as described above and the smoke
test uses `?local` automatically.

## Animation & new elements (`src/anim.js`)
One clock drives everything (it only advances while playing, so a paused frame is deterministic; `__strata.step(dt)`).
* **Walkers** (villagers whose action is `walking-*`) stroll the road graph from `island_layout.json`. The path is a chain
  of quadratic Béziers through cell midpoints (straight on straights, rounded at corners, C1-continuous), followed at
  constant arc length. Speed eases in and out with |a| ≤ 7 tiles/s² and brakes on `v² = 2ad`, so walkers stop exactly
  at a stop and never lurch. They keep right, side-step on a critically-damped spring at dead ends, and mirror by
  on-screen direction. The **4-frame walk cycle** (`walking-a → c → b → d`: contact, passing, contact, passing) comes
  from `manifest.animations` with `drive: "distance"`: one cycle per `stride_tiles` (0.6) travelled, so the feet never slide;
  at the nominal 1.9 tiles/s that is ~12.7 frames/s.
* **Pixel-locked motion:** sprite feet are snapped to the render target's pixel grid in the vertex shader, and the camera is
  moved by whole texels only (also while following), so movement is one clean texel step at a time with no shimmer.
* **Follow cam:** critically-damped (SmoothDamp) chase of the selected walker: no overshoot, no jerk on start/stop.
* **Everything else:** professions alternate idle/working, celebrators hop, arguers/talkers gesture on a beat, 4 boats ply deep-water lanes with eased turnarounds and a 1-texel bob, 3 gulls circle
  (flap while climbing, glide down), chimneys, the ruin and the crater puff smoke through the 3-stage puff sequence,
  lantern ground pools flicker in stepped beats, and molten lava texels stay lit at night.
* **Animated textures:** water, shallows, the three river shapes and lava flip frames (`uAnimXY` per animated tile group;
  frame cells come from `manifest.animations`).
* Every moving sprite (≈50) is one `InstancedBufferGeometry` draw with the same 20° lean-back and 1/cos(elev−tilt)
  stretch as the scatter props (an up-vector basis in `spriteVert` instead of per-mesh rotations).

## hd2d-viewer tasks t1–t8
Task map, asset contracts and placeholders: **`docs/ART_BIBLE.md` §21**. Code:
* **t1 shadows** `src/shadows.js`: a 2048² sun/moon depth map with a depth variant of every material. Receivers fall into the cel
  SHADOW band (`shaders.js` `sunVis` / `shadeCard`). Cards turn to the sun to cast, and are shadowed as a whole by the ground at their feet.
* **t2 water** `shaders.js` `SWELL` + `solidFrag` glints: whole-texel swell on open-sea tiles, reflection-weighted glint clusters.
* **t3 rotation** `main.js` `turn` / `settle` / `stepTween`: eased turns that settle onto the 45°/38° lattice.
* **t4 volume** `world.js` `buildVolumes` (canopy masses) and `buildCrops` (furrow ridges, never inked, `uNoInk`).
* **t5 directions** `anim.js` `pickView` / `viewSequences`: front/back on diagonals, side when screen-horizontal; placeholder = front cycle.
* **t6 foam** `src/water.js` `buildFoam` + `shaders.js` `foamFrag`: procedural surf on every sea/land edge, or a pipeline foam sequence.
* **t7 seasons** `shaders.js` `SEASON` + `main.js` `applySeason`: snow drifts, snow caps, autumn foliage swaps, seasonal crops.
* **t8 cutaway** `world.js` `PART` / `buildInterior` + `shaders.js` cut logic in `solidVert` (`uCut`), `main.js` `updateCut` / `pickBuilding`.

## Limits (prototype)
Walk side/back views, seasonal art and interior art are placeholders until the pipeline ships them (contracts in
`docs/ART_BIBLE.md` §21). Water moves only in whole-texel swells (no refraction or depth fade). Shadows are a single map with
no cascades (about 37 shadow texels per tile); trees and rocks are 2D billboards (not 3D meshes), forest/field tiles are
textured blocks, and orbiting resamples the terrain tile textures (nearest-sampled, then
palette-locked, so it stays crisp but terrain texels can shimmer while rotating).
