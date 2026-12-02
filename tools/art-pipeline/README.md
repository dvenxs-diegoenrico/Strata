# STRATA procedural + free-tool art pipeline

```bash
python3 tools/art-pipeline/pipeline.py build    --root .   # generate, validate, pack, print asset table
python3 tools/art-pipeline/pipeline.py validate --root .   # re-check everything on disk
python3 tests/art/test_pipeline.py                         # 107 tests
python3 tools/art-pipeline/make_palette.py                 # regenerate the palette (incl. lighting ramps)
```

## Layout
| Path | Role |
|---|---|
| `data/art/palettes/strata_core_v1.json` | Art Bible §04 tokens + world/skin/hair/cloth ramps + `lighting` ramps (dawn/sunset/night) |
| `data/art/layers/character_layers.json` | the 12 §06 assembly layers and their legal options |
| `data/art/recipes/starter_cast.json` | 12 characters, age stages, expressions, action states |
| `data/art/recipes/professions.json` | 6 professions (headwear, tool, apron) |
| `data/art/recipes/starter_tiles.json` | terrain, 8 transitions, roads, bridge, 8 buildings x 3 states, weather overlays |
| `data/art/recipes/icons.json` | §13 icon set: 10x10 ASCII glyphs + badge shapes (20 icons) |
| `data/art/recipes/ui_frames.json` | §19 UI: 7 panel styles (frame/header/corner), emblems, 4 narrative stamps/dividers |
| `assets/raw_generated/` | per-asset PNGs (safe to regenerate; stale files are removed) |
| `assets/hand_refined/` | **never written by the pipeline.** Drop `<asset-id>.png` here (edit in Pixelorama / LibreSprite / Krita); it overrides the generated art in the packed sheets. Off-palette or wrong-size files fail the build. |
| `assets/packed/` | `sprites.png`, `portraits.png`, `icons.png` (16px grid), `ui.png` (shelf-packed, mixed sizes), `manifest.json`, `asset_index.md`, `scenes/*.png` |

Code: `canvas.py` (palette-name canvas, sel-out, despeckle), `shading.py` (outline partners),
`render_characters.py`, `render_tiles.py`, `render_icons.py`, `render_ui.py`, `make_palette.py`, `scenes.py` (island map, village, lighting, weather), `pipeline.py` (rules, packing, CLI).

## Rules enforced
* Pixels are fully transparent or an exact palette hex; code can only draw palette *names*.
* No dithering: zero opaque 2x2 checkerboards; capped isolated single pixels.
* IDs: `[category]_[culture-or-biome]_[era]_[variant]_[state]` — five segments, hyphens inside a segment
  (`middle-aged`, `house-a`, `walking-a`), never underscores.
* Lighting is a palette swap using explicit ramps in the palette file, never alpha blending.
* Oblique 2D, light from the top-left. Transition tiles have their edge on the north side (rotate in engine).

## Art references used (descriptive, not imitation)
* Selective outlining / coloured outlines — Lospec, *Pixel Art Outlines Part 2: Using Color*
  (https://lospec.com/articles/pixel-art-outlines-part-2-using-color)
* Hue-shifted ramps (cool shadows, warm highlights; more shift on hard materials) — GameDev.net *Color Palettes*
  (https://gamedev.net/articles/visual-arts/color-palettes-r4964/) and PixelJoint palette threads.
* Small-portrait expressions: exaggerate brow angle, eyelids and mouth curve; one pixel moves the read —
  Slynyrd *Pixelblog 29: anime faces and hair* (https://www.slynyrd.com/blog/2020/7/28/pixelblog-29-anime-faces-and-hair).
* Organic transition tiles, repeated variants to avoid a stamped look — Red Blob Games *Autotile*
  (https://www.redblobgames.com/articles/autotile/) and Wang-tile references on OpenGameArt.

## Sprint 2 additions
* **Action loops (24x24, all 12 characters):** `walking-a/b` (contact frame sinks 1px, opposite leg/arm strides),
  `sleeping`, `socializing`, `eating`, `carrying`, `celebrating`, `arguing`, `grieving`, `illness`.
* **Terrain:** layered, asymmetric mountain ridges (lit left faces, shadowed right faces, strata ledges, snow cap)
  and slab-based scree. Windows are 4x4 frames with a 2x2 glass cluster; the night ramp maps glass to
  PALE GOLD over BRASS so lit windows read as warm 2x2 clusters.
* **Icons (`icon_system_origins_<name>_intact`, 16x16):** 6 professions (circle badge), 8 needs/emotions
  (rounded-square badge), 6 world overlays (octagon badge). Category is shape-coded; light fill + dark glyph +
  selective outline (lit edge warm_charcoal, shadow edge ink) reads on both PARCHMENT and INK.
* **UI (`ui_system_origins_<panel>-frame|header|corner_base`):** 7 panels (world-overlay, life-ledger,
  career-ladder, decision-card, causal-chronicle, newspaper, experiment-lab). Frames are 32x32, 8px corners,
  **tile** (don't stretch) the 16px edges; `edge_period` in the manifest says how the trim repeats. Headers are 96x16
  (3-slice 16/16); corner ornaments 16x16 (mirror for other corners).
* **Narrative (`narrative_system_origins_<name>_base`):** wax seal, ink seal, ledger divider, chronicle divider.
* **Scenes:** 12 villagers in action on the streets; night village uses the warm window ramp.

## Shader / 3D support data (for `tools/viewer-3d/`)
Written to `assets/packed/` by `build` and listed in `manifest.json` (**not** under `sheets`: they are data, not art,
so the "every pixel on the palette" rule applies to `sprites.png` / `portraits.png` / `icons.png` / `ui.png` only).
* `palette_lut.png` — 1-row texture of every official hex: `[base 89][dawn 89][sunset 89][night 88]` (each segment
  de-duplicated). `manifest.palette_lut.segments` gives offsets/counts; a shader snaps to base + the active ramp.
* `palette_lut_3d.png` — **O(1) palette lock**: 256×64 = four 16×16×16 RGB→palette cubes (rows `noon` = base palette, `dawn`,
  `sunset`, `night` = base + that ramp). `texel(x = r + 16·b, y = row·16 + g)`, channel value = index·17; a shader snaps a pixel
  with a single `texelFetch(floor(c·15 + 0.5))`. A palette colour owns the cell it falls in, so INK maps to INK in every row.
* `sprites_normal.png` — same UV layout/size as `sprites.png`. `rgb = n*0.5+0.5`, +x right, +y up, +z toward the viewer,
  alpha = sprite alpha. Silhouette-driven bulge (edges lean outward, 3px radius) + a top-lit vertical slope for
  free-standing sprites; solid terrain tiles are flat. Generated from the *final packed* pixels, so hand-refined art is honoured.
  Code: `render_characters.normal_sheet()`.
* `island_layout.json` — the 40x30 island exactly as the 2D scenes compose it: per-cell tile id + UV corner permutation
  (rotation/flip), materials, river/road/bridge, 19 buildings, 12 villagers, 6 professions, 6 lanterns.
* **Scatter props** (`prop_*`/`vegetation_*`, 11 transparent 24×24 sprites: two trees, palm, two shrubs, reeds, two rocks, crate,
  barrel, haystack) are in `sprites.png` like everything else, and `island_layout.json["props"]` lists 172 deterministic
  placements (sprite id, sub-tile x/y, scale) around the village ring, forest, shoreline, volcano and market.

## Sprint 3: textures, animation, new elements
* **Walk cycle is now 4 frames** for every character: `walking-a` (contact, left leg forward, body 1px down), `walking-c`
  (passing: legs under the body, swing leg lifted, body high), `walking-b` (contact, right forward), `walking-d` (passing).
  Sequence in `manifest.animations` (`<char>_walk`, `drive: "distance"`, `stride_tiles` 0.6, `speed_tiles` 1.9, `rest` = idle).
* **Animated tiles** (`starter_tiles.json` → `animated`): deep sea and shallows sway, the 3 river shapes flow (straight rivers
  roll 6px/frame along the channel; the bend rotates 22.5°/frame around its pivot; banks never move), lava churns and its
  hot crust pulses. IDs `<base variant>_flow-1..3`; frame 0 is the base tile. All frames are derived from the validated base
  so they tile seamlessly and stay on-palette.
* **New elements** (`elements`): fishing boat, gull (`fauna` category, `flap-a`/`flap-b`), smoke puffs (`puff-a/b/c`, soft
  rim, no ink). Vegetation is the scatter props above.
* Every manifest entry's `animation` block now names its `sequence`, `index` and `drive` when it belongs to one;
  `manifest.animations` lists all sequences (time / distance / lifetime driven).
* `island_layout.json` adds `boats` (deep-water lanes), `gulls` (loops) and `element_sprites`.

## HD-2D asset additions (T5/T7/T8/T9 + FX expansion)
- `render_foliage.py` leaf clumps, `render_effects.py` 12 flipbook strips (smoke, flicker, splash, ashfall, water-ripple, caustics, fog-wisp, rain-streak, 4 status FX), `render_characters_tall.py` 32x48 characters, `render_surface.py` surface data maps (R brush/strata, G edge wear, B contact AO).
- Recipes in `data/art/recipes/{foliage,effects,tall}.json`; new sheets `effects` (shelf) and `sprites_tall` (grid 32x48); data maps `sprites_normal`, `sprites_tall_normal`, `sprites_surface`, `sprites_tall_surface` (exempt from the palette).
- `make_palette.py` generates dawn/sunset/night ramps with luminance-only contrast; `default_time_of_day` = noon.
- Full contract for viewers: `ART_PIPELINE_HANDOFF.md` section 12. Progress images: `docs/art/progress/assets-*.png`.
