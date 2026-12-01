# STRATA procedural + free-tool art pipeline

```bash
python3 tools/art-pipeline/pipeline.py build    --root .   # generate, validate, pack, print asset table
python3 tools/art-pipeline/pipeline.py validate --root .   # re-check everything on disk
python3 tests/art/test_pipeline.py                         # 44 tests
```

## Layout
| Path | Role |
|---|---|
| `data/art/palettes/strata_core_v1.json` | Art Bible §04 tokens + world/skin/hair/cloth ramps + `lighting` ramps (dawn/sunset/night) |
| `data/art/layers/character_layers.json` | the 12 §06 assembly layers and their legal options |
| `data/art/recipes/starter_cast.json` | 12 characters, age stages, expressions, action states |
| `data/art/recipes/professions.json` | 6 professions (headwear, tool, apron) |
| `data/art/recipes/starter_tiles.json` | terrain, 8 transitions, roads, bridge, 8 buildings x 3 states, weather overlays |
| `assets/raw_generated/` | per-asset PNGs (safe to regenerate; stale files are removed) |
| `assets/hand_refined/` | **never written by the pipeline.** Drop `<asset-id>.png` here (edit in Pixelorama / LibreSprite / Krita); it overrides the generated art in the packed sheets. Off-palette or wrong-size files fail the build. |
| `assets/packed/` | `sprites.png`, `portraits.png`, `manifest.json`, `asset_index.md`, `scenes/*.png` |

Code: `canvas.py` (palette-name canvas, sel-out, despeckle), `shading.py` (outline partners),
`render_characters.py`, `render_tiles.py`, `scenes.py` (island map, village, lighting, weather), `pipeline.py` (rules, packing, CLI).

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
