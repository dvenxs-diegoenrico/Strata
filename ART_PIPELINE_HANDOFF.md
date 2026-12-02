# STRATA Art Pipeline — Handoff Brief (for Gemini)

**Repo:** `dvenxs-diegoenrico/strata` · **Branch:** consolidated with the simulation line on `claude/amazing-gates-wh8qjj` (2026-12-02); originally `claude/practical-lovelace-hmpmwu` → `hd2d-viewer`
**Status:** Sprint 3 + HD-2D pass 2 done (animated textures, 4-frame walk cycle, boats/gulls/smoke, animated viewer; O(1) palette LUT, isometric camera, scatter props). 420 packed assets + 8 scenes + shader data (palette LUTs, normal sheet, island layout). 107 tests pass. A Three.js viewer lives in `tools/viewer-3d/`.

## 1. Context

- STRATA = world & life simulator. Art direction: _pixel-art structure × anime/cartoon characters × editorial UI_ (Art Bible v1.0).
- The pipeline described in the original README did **not exist** in the repo, so it was built from scratch following that README's layout and the Art Bible. Palette, layer set and recipes are our own v1 (UI hex tokens are exact from Art Bible §04).

## 2. Commands

```bash
python3 tools/art-pipeline/pipeline.py build    --root .   # generate + validate + pack + print table
python3 tools/art-pipeline/pipeline.py validate --root .
python3 tests/art/test_pipeline.py
python3 tools/art-pipeline/make_palette.py   # regenerates the palette incl. lighting ramps
```

Requires Python 3 + Pillow only.

## 3. Layout

| Path                                    | Role                                                                                                                                                                   |
| --------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `data/art/palettes/strata_core_v1.json` | Palette: UI tokens, world/skin/hair/cloth ramps, plus `lighting` ramps (dawn/sunset/night)                                                                             |
| `data/art/layers/character_layers.json` | The 12 §06 character-assembly layers + legal options                                                                                                                   |
| `data/art/recipes/starter_cast.json`    | 12 characters, 4 age stages, 8 expressions, 4 action states                                                                                                            |
| `data/art/recipes/professions.json`     | 6 professions (headwear, tool, apron)                                                                                                                                  |
| `data/art/recipes/starter_tiles.json`   | Terrain, 8 transitions, roads, bridge, 8 buildings × 3 states, weather overlays                                                                                        |
| `assets/raw_generated/`                 | Per-asset PNGs (regenerated; stale ones removed)                                                                                                                       |
| `assets/hand_refined/`                  | **Never written by the pipeline.** `<asset-id>.png` here overrides generated art (edit in Pixelorama/LibreSprite/Krita). Off-palette / wrong-size files fail the build |
| `assets/packed/`                        | `sprites.png` (384×216, 24px cells), `portraits.png` (384×672, 48px cells), `manifest.json`, `asset_index.md`, `scenes/*.png`                                          |
| `tools/art-pipeline/`                   | `pipeline.py` (rules, packing, CLI), `canvas.py`, `shading.py`, `render_characters.py`, `render_tiles.py`, `scenes.py`, `README.md`                                    |

## 4. Hard rules (enforced in code + tests)

1. **Palette:** pixels are fully transparent or an exact palette hex. Drawing code only accepts palette _names_, so off-palette is impossible by construction; PNGs are re-checked on disk.
2. **No dithering:** zero opaque 2×2 checkerboards; isolated single pixels capped.
3. **Naming:** `[category]_[culture-or-biome]_[era]_[variant]_[state]` — exactly 5 segments; hyphens _inside_ a segment (`middle-aged`, `house-a`, `walking-a`), never underscores. Categories: terrain, water, vegetation, prop, building, character, portrait, profession, effect, scene. Eras: origins, village, town, institutions, industry, networks, contemporary, future.
4. **hand_refined is write-protected** (`_guard_write`) and always wins in packing.
5. **Lighting = palette swap** via explicit ramps in the palette file, never alpha blending. Weather overlays are sparse opaque clusters (no alpha).
6. Oblique 2D view, light from top-left. Transition tiles have the edge on the **north** side; the engine/scene composer rotates them.

## 5. What exists (counts)

| Group                                                                                                                                                 | Count |
| ----------------------------------------------------------------------------------------------------------------------------------------------------- | ----- |
| Terrain/water/vegetation (coast, 3 rivers, mountains, scree, forests, fertile, ash, lava, beach, deep/shallow)                                        | 30    |
| Terrain transitions                                                                                                                                   | 8     |
| Roads (4) + bridge                                                                                                                                    | 5     |
| Buildings: 4 house variants, market, workshop, farm, civic — each `intact`/`construction`/`damaged`                                                   | 24    |
| Characters: 12 base (adult idle) + 4 age stages for 3 test chars (mara, tomas, iven) + 4 action states ×12 (`walking-a/b`, `sleeping`, `socializing`) | 69    |
| Professions (fisher, farmer, smith, healer, merchant, priest) × idle/working                                                                          | 12    |
| Portraits: 12 chars × 8 expressions (neutral, content, curious, confident, worried, tired, angry, grieving) + 4 ages for 3 chars                      | 105   |
| Weather overlays: rain-light, ashfall, fog-low                                                                                                        | 3     |
| **Scenes** (separate PNGs): 40×30-tile volcanic island map; 19-building village view in dawn/noon/sunset/night; rain, ashfall, fog variants           | 8     |

Cast cultures: coastal, highland, riverine, ashland, terraced, harbor.

## 6. Retouch decisions (research-backed)

- **Selective outlining** (Lospec): lit edges (top/left) take a dark tint of the neighbouring material, shadow edges stay ink (`Canvas.outline_sel` + `shading.dark_partner`).
- **Hue-shifted ramps** (GameDev.net/PixelJoint): lighting ramps keep hue (greens stay green, shadows cool). First attempt (snap tinted colours into base palette) merged grass into water, so ramps were moved into the palette file.
- **Expressions** (Slynyrd/pixel-portrait guides): exaggerated brow angle, lids, mouth curves; happy = arc eyes + blush; tears/sweat marks so emotion is not colour-only.
- **Transitions** (Red Blob Games): organic edge profile with equal end heights so tiles repeat seamlessly; scene composer rotates/flips tiles.
- Strict naming check caught `middle_aged` → IDs use `middle-aged`.

## 7. Known gaps / next steps

- **Not yet built from §19:** UI panels (world overlay, town intelligence, Life Ledger, career ladder, decision card, family tree, Causal Chronicle, newspaper, Experiment Lab), narrative items (8 event illustrations, 3 newspaper layouts, 4 documents, life timeline), the other character action loops (eating, carrying, celebrating, arguing, grieving, illness).
- Walking frames are subtle at 24px (no body bob/arm swing yet); mountain tiles are simple; night window glow is small; expressions are still subtle at 48px — expect hand refinement.
- Only the 4 era tokens used so far are origins/village/town/institutions; the 8-stage era kits (§10) are not authored.
- Seasonal variants, interiors, vehicles, icons and symbol set (§13) not started.
- Tiles are oblique squares, not true isometric diamonds; confirm camera/grid choice (16 vs 24 px) per Art Bible §05 before scaling content.

## 8. Handy facts for editing

- Add a character: append to `starter_cast.json` (values must exist in `character_layers.json`, skin letters `a–f`).
- Add a building/tile: add an entry to `starter_tiles.json` and a renderer in `render_tiles.py`.
- Hand-refine: copy `assets/raw_generated/<kind>/<id>.png` → `assets/hand_refined/<id>.png`, edit, re-run `build`.
- Full ID + sheet coordinate table: `assets/packed/asset_index.md`.

## 9. Sprint 2 update (what changed since the brief above)

- **New action states for all 12 characters:** `walking-a/b` (real 1px bob + opposing strides), `eating`, `carrying`, `celebrating`, `arguing`, `grieving`, `illness` (plus earlier `sleeping`, `socializing`). 10 actions x 12 = 120 sprites.
- **Terrain/night polish:** layered asymmetric mountains + slab scree; 4x4 windows with 2x2 glass that the night ramp lights PALE GOLD/BRASS. Lighting ramps now cover skin/hair too (villagers in scenes).
- **§13 icons (20, 16x16, `icons.png`):** 6 profession badges (circle), 8 need/emotion (rounded square), 6 overlay (octagon). Data in `data/art/recipes/icons.json` (10x10 ASCII glyphs). Tests enforce WCAG contrast on PARCHMENT and INK.
- **§19 UI (`ui.png`, shelf-packed):** 7 panel styles x (32x32 9-slice frame, 96x16 header, 16x16 corner) + 4 narrative stamps/dividers. Frames TILE (don't stretch); `edge_period` per panel.
- New categories: `icon`, `ui`, `narrative`. `Spec` now carries a per-asset size; manifest `col/row` are `null` for shelf-packed ui assets.
- Gotchas found by tests: sprite bob can't lift (head already touches row 0 for buns/hats) so the contact frame sinks instead; icon glyph 'N' is wood-brown (green read as a tree).
- Still open: UI panel _contents_ (text, charts, portraits slots), the 8 event illustrations, 3 newspaper layouts, 4 documents, life-timeline graphic, remaining 6 character loops (§07: working variants for all professions, arguing/etc. are done), seasons, interiors.

## 10. HD-2D prototype update

- **New pipeline outputs (data, not art, in `manifest.palette_lut` / `manifest.data_maps` / `manifest.island_layout`):** `palette_lut.png` (355x1: base + dawn/sunset/night ramps), `sprites_normal.png` (same UVs as `sprites.png`; `render_characters.normal_sheet`), `island_layout.json` (what `scenes.build_island` pasted, with tile id + UV permutation per cell). `scenes.build_island` was refactored to record cells; the 8 scenes are byte-identical to before.
- **Viewer:** `tools/viewer-3d/` (zero-build ES modules, Three.js 0.160 via CDN or `?local`). Serve the repo root: `python3 -m http.server 8000` -> `http://localhost:8000/tools/viewer-3d/`. 4 passes: low-res nearest render target -> cel-shaded stepped terrain/prism buildings + normal-mapped billboards -> depth ink outline (#171916) -> palette-LUT snap. HUD: time of day, orbit/zoom (0.5/1/2x locked), palette-lock/outline/cel toggles, 480x270 / 640x360.
- **Verification:** `NODE_PATH=$(npm root -g) node tools/viewer-3d/check/smoke.cjs` measures rendered pixels in headless Chromium (0 off-palette pixels when locked at all 4 times of day; integer-scale blocks; ink pixels; night glow). Python-side `TestViewerContract` statically ties the viewer to the manifest/layout.
- **Known limits:** no shadow maps, no sprite animation in 3D, flat water, terrain texels shimmer slightly while orbiting, forest/fields are textured blocks.

## 11. HD-2D pass 2 (performance + composition)

- **O(1) palette lock:** `palette_lut_3d.png` (256x64, 4 time-of-day cubes) replaces the per-pixel palette loop; the shader does one `texelFetch`. Palette colours own their cell so INK stays INK (a first bake mapped it to `hair_black` — caught by the smoke test).
- **Lanterns:** no lights, no per-fragment loop: emissive ground decals (2 stepped rings each) fading in at dusk.
- **Measured (software GL):** 66 -> 20 ms/frame at noon, 113 -> 19 ms at night. Night no longer costs more than day. (CPU rasteriser, not a GPU benchmark.)
- **Camera:** opens at 45 deg yaw / 38 deg pitch (also the Village + Island presets). Billboards lean back 20 deg toward the camera, with 1/cos(elev-tilt) vertical compensation. Sun azimuths were re-tuned so the +x/+z faces the camera sees catch light.
- **Cliffs:** every vertical face samples the scree tile (per-face UV offset). **Props:** 11 new sprites in the pipeline (trees, palm, shrubs, reeds, rocks, crate, barrel, haystack), 172 scattered via `island_layout.json["props"]`, drawn as one instanced mesh.
- Tests: 99 (the viewer-contract tests were updated because the palette loop / torch uniforms were removed on purpose; the 44 original art tests are untouched).

## 12. Sprint 3: textures, animation, new elements

- **Textures:** animated frames for deep sea, shallows, 3 river shapes (flow along the channel / around the bend; banks fixed) and lava (churn + hot-crust pulse). 18 new frames, `<variant>_flow-1..3`.
- **Characters:** 4-frame walk cycle (`walking-a/c/b/d` = contact/passing/contact/passing) for all 12; contact frames sink 1px. Brann now walks in the village (4 walkers).
- **New elements:** fishing boat, gull (new `fauna` category), 3-stage smoke puff; `scenes.place_elements` adds 4 boat lanes + 3 gull loops to `island_layout.json`. (Vegetation comes from the §11 scatter props: this sprint's own trees were dropped in the merge to avoid duplicates.)
- **Manifest:** `animations` list + per-asset `animation.sequence/index/drive`. 420 assets after the merge.
- **Viewer:** `src/anim.js`. Walkers follow the road graph on C1 Bézier paths at constant arc-length speed with eased accel/braking, distance-driven walk frames, lane keeping, mirrored facing; sprites and camera snap to whole texels; SmoothDamp follow-cam (`F`), play/pause (`Space`). Professions work, boats sail, gulls circle, chimney/crater smoke, lantern flicker, lava glows at night. Moving sprites (villagers, professions, boats, gulls, smoke) are one instanced draw, leaning back 20° like the props; lantern decals flicker.
- **Tests:** Python suite gains `TestAnimationAndElements` (8 tests, 107 total); smoke test adds animation + per-walker motion checks (full cycle, >30 tiles/30 s, max step < 0.06 tile/frame, peak accel < 45 tiles/s²).
- **Still open:** side/back walking views (sprites are front-facing and mirrored), shoreline foam animation, seasonal variants, interiors.

## 13. HD-2D look upgrade — asset side (T5, T7, T8, T9 + FX expansion; branch `hd2d-pipeline`)
Every new asset is in `assets/packed/manifest.json` with `id, sheet, x,y,w,h, col,row, uv [u0,v0,u1,v1]` (top-left origin) and `raw`. New sprites are appended last, so existing sprite UVs never moved (tested). The `effects` sheet is a shelf: it grew to 144x288, so read effect UVs from the manifest, never cache them.
- **T5 foliage** — `render_foliage.py`: `vegetation_woodland_origins_leaf-clump-{a,b,c}_base` (raw in `raw_generated/vegetation/`, packed in `sprites.png`); ramp in `manifest["foliage"]`.
- **T7 flipbooks** — `render_effects.py`, `effects` sheet. One asset per effect, a horizontal strip with `animation{frames,fps,frames_px,frames_uv}`; `manifest["flipbooks"]` maps kind -> id. Opaque clusters only, seamless loops.
  - Original 4: `chimney-smoke, lantern-flicker, splash, ashfall`.
  - FX expansion (8): `water-ripple`, `caustics` (turquoise water); `fog-wisp`, `rain-streak` (weather); `status-sleep`, `status-sick`, `status-spark`, `status-anger` (over-head status FX).
  - `island_layout.json` has `emitters` (smoke on chimney buildings, flicker on lanterns, splash on coast, ash).
- **T8 tall characters** — `render_characters_tall.py`: 32x48 (~6 heads), idle + walking-a/b for all 12, sheet `sprites_tall` + `sprites_tall_normal.png`; layout villagers carry a `tall` id map. Pivot [16,45]; world quad 0.667x1.0.
- **T9 grading** — `make_palette.py`: dawn/sunset/night use luminance-only contrast (`CONTRAST`); `default_time_of_day: "noon"`. Night village: stdev ~97 % of noon, 7 bands, mean ~0.64x noon.
- **Surface maps (data, not art)** — `render_surface.py` -> `sprites_surface.png`, `sprites_tall_surface.png` (same UV layout as the sheet they pair with). R = painted strata/brush detail (128 neutral), G = edge wear (convex highlights + rims), B = contact shadow/AO (255 open), A = sprite alpha. Viewer use: `lum += (R-128)/128*uBrush`, wear lightens G pixels, AO multiplies by B/255, all BEFORE the 3D-LUT snap so output stays on-palette.
- **hand_refined** still wins and is never written; tests now also cover foliage, flipbook strips and tall characters (and a wrong-size strip fails the build).
- Recipes: `data/art/recipes/{foliage,effects,tall}.json`. Tests: 136 passing.
