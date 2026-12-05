# HD-2D look upgrade — plan (awaiting approval)

Branch `claude/practical-lovelace-hmpmwu`. Baseline = `dc0f215`: 372 assets, 99 Python tests, 29 viewer smoke checks, all green.
Targets: `docs/art/references/target-02-diorama.png` (world), `target-01-character.png` (character proportions/readability only).
Nothing below is implemented yet. One task = one commit. No push, no PR.

## 0. State found before planning

| Item | Finding | Proposed handling |
|---|---|---|
| Interrupted turn | Half-finished uncommitted work (flipbook sprites, night-ramp contrast, denser forests, a rewritten `shaders.js` with shadow/water/leaf code, layout emitters) and no matching `world.js`/`main.js`. | **Stashed** as `stash@{0}` (`git stash list`). Baseline is clean. I will pull pieces out of it for T2, T4, T5, T7, T9 rather than start from nothing. |
| `docs/ART_BIBLE.md` | Does not exist. The Art Bible only lives in the text you pasted earlier in this conversation. | Create it from that text (v1.0) **plus** the Step-0 edits, as commit 0 (docs only). Needs your OK (Q1). |
| `CLAUDE.md` | Does not exist. | Skip unless you want one (Q1). |
| Reference images | Not in the repo yet. | Work proceeds without them; the side-by-side progress images need them (Q2). |
| Weather in the viewer | None. Rain/ashfall/fog exist only as baked 2D scenes. | T7 adds a minimal Weather select (Q5). |
| Per-state character poses | Only `walking-a/b` have two frames. `carrying`, `eating`, `arguing`… are single poses. | T6 flipbooks walkers; others get a stepped 1-texel bob (not a fake flipbook). |

## Cross-cutting design decisions

* **Stepped clock.** One `uStepTime` uniform (8 fps default, 12 fps option). Water glints, tree sway, villager frames and flipbooks read it; the camera never does. A debug hook `__strata.setClock(t)` makes it testable.
* **Render order after the plan** (all low-res, nearest): shadow depth → depth-only prepass → reflection (half-res) → opaque+water+trees (MRT: colour + view normal) → edge pass → palette 3D LUT → integer blit. Each step is behind a HUD checkbox.
* **Test files I will have to edit (and why).** Not weakening: the assertions encoded the old structure. T5: tests read sprites from `raw_generated/sprites/` (leaf clumps go to `raw_generated/vegetation/` as you asked, so the helper resolves the dir from the manifest). T7: `manifest.sheets` set equality and `effect` category count (new `effects` sheet; 4 new effect assets), and the weather-overlay test must filter on `_overlay`. T8: character counts and sheet set (new `tall` sheet). T9: smoke "night darker than noon" threshold (a more readable night is brighter). The 44 original art tests stay untouched.

## T1 — Pixel-snapped camera
* **Files:** `src/main.js` (render), `check/smoke.cjs`, README.
* **Change:** texel = `(camera.right − camera.left) / internalWidth`. Per frame: project camera position on view right/up, round each to whole texels, shift, render, restore (OrbitControls state is untouched). Billboard/prop anchors are snapped in the same view space, otherwise sprites would crawl against the terrain. HUD toggle "Pixel-snap" (default on).
* **Known limit:** continuous orbit *rotation* still resamples terrain texels (inherent to rotating a texture); pan/zoom/bob become crawl-free. I will say so in the README.
* **Check:** with world animation frozen, pan in 0.3-texel steps × 20: every frame equals the previous frame translated by an integer texel vector (≥99.9 % pixel equality outside the exposed border); with snap off at least one frame fails that test.

## T2 — Stepped cast shadows
* **Files:** `shaders.js` (`shadowAt` in the shared lighting chunk → forces the SHADOW band, no PCF), `world.js` (caster list + depth materials), `main.js` (shadow RT, light camera fit to island bounds every frame, HUD "Shadows", key `S`), smoke.
* **Uniforms/data:** `uShadowMap`, `uLightVP`, `uShadowOn`. 2048² depth texture; bounds fit gives ≥ 34 shadow texels per world unit vs 24 screen texels at 1× zoom, so one shadow texel ≤ one screen texel. Normal-offset bias.
* **Billboards/characters cast shadows** via alpha-tested depth. Risk: camera-facing quads rotate with the orbit, so their shadows would swing. **Proposal:** shadow-pass proxies that face the sun azimuth (stable under orbit), alpha-tested with the same sprite (Q3).
* **Check:** at Noon and Sunset, beside each of the 19 buildings the count of ground pixels that change when shadows toggle is ≥ N (N calibrated on the first render, recorded in the test); palette lock still gives 0 off-palette pixels.

## T3 — Light edge highlights
* **Needs a normal buffer.** Preferred: MRT (`WebGLRenderTarget` `count: 2`, GLSL3 `layout(location=1)` on the scene materials) so geometry is drawn once. Fallback if MRT misbehaves: normal pass with an override material (alpha-tested for sprites/leaves). (Q4)
* **Highlight colour = lightest step of the material's ramp.** The pipeline has ramp data (`ramps`, skin/hair/cloth groups) but no lookup, so this adds one export: `palette_lut_hi_3d.png` (same layout as `palette_lut_3d.png`; each cell → lightest colour of the ramp that the snapped colour belongs to). Python tests: dims, every texel is a palette colour, it is ≥ the input in luminance, ramp membership.
* **Rule in `outlineFrag`:** convex edge (depth second-difference sign) **and** normal jump > `uNormalJump` **and** the nearer face has `dot(N, uSunDir) > 0.3` → paint the highlight; silhouettes and concave creases keep ink. Uniforms: `uEdgeHi`, `uNormalJump`, `tNormal`, `tLutHi`. HUD "Edge light".
* **Check:** highlight pixels exist on roof ridges and rock tops (projected from known world points); for every highlight pixel the buffered normal satisfies `dot(N, sun) > 0.3`; zero highlight pixels on sun-away edges.

## T4 — Water
* **Depth under the surface** needs scene depth that excludes the water, so: depth-only prepass of opaque geometry (cheap) → the water fragment reads it and computes view-space water depth → 3 stepped bands (`water_shallow` / mid / `water_deep`, per time-of-day ramp). Foam (1–2 px) where that depth difference is small: coasts *and* rocks/pillars piercing the surface.
* **Reflection:** mirrored scene about the sea plane into a half-resolution RT (clip below the plane), snapped to the palette through the 3D LUT inside the water shader, mixed at ~25 %, wobbled by a stepped 1-px sine. Rivers use their own level and no reflection.
* **Glints:** short horizontal BONE dashes on `uStepTime`.
* **Terrain change:** water cells get a seabed top again; the water surface is a separate mesh (layers keep it out of the reflection and shadow passes).
* **Check:** ≥ 3 distinct water colours in a water-only region; ≥ 1 foam pixel for every coastline cell footprint; reflection region changes when the camera rotates (excluding foam/glints).

## T5 — Painterly trees
* **Pipeline:** new `render_foliage.py`: 3 leaf-clump cutouts (24×24 / 32×32), palette colours only, no dithering, `vegetation_woodland_origins_leaf-clump-{a,b,c}_base`, written to `raw_generated/vegetation/`, packed into `sprites.png` like other sprites; normal map handled by the existing sheet.
* **Viewer:** tree = short trunk + 20–60 camera-facing leaf cards on an ellipsoid (one `InstancedMesh`, ~160 trees). Lighting uses the **canopy sphere normal** (card centre − canopy centre), so the canopy gets clean 3-band shading (lit top-left, dark underside). Sway ±1 texel on `uStepTime`. Cards are alpha-tested casters (T2) and write the canopy normal to the MRT buffer (T3). Forest blocks are removed (forest cells get a meadow floor); billboard tree props are retired.
* **Check:** pipeline tests (palette, dithering, naming, size); smoke finds ≥ 3 distinct leaf-ramp bands on a tree at Noon after palette lock.

## T6 — Animation on 2s
* `uStepTime = floor(t·fps)/fps`, fps 8 default, 12 selectable. Villagers: seeded per-villager phase; walkers alternate `walking-a/b` and patrol the street in stepped hops; non-walkers get a 1-texel bob. Professions alternate `idle`/`working`. Water glints and tree sway already use the clock.
* **Check:** inject the clock; capture 10 frames 1/60 s apart with a static camera: world pixels change only on frames that cross a step boundary.

## T7 — Flipbook effects
* **Pipeline:** `render_effects.py` → four strips (4–6 frames × 24×24): `effect_volcanic_village_chimney-smoke_loop`, `effect_volcanic_village_lantern-flicker_loop`, `effect_coastal_village_splash_loop`, `effect_volcanic_village_ashfall_loop`; new `effects` shelf sheet; manifest `animation: {frames, fps}`; state token `loop`. Opaque clusters only. (My stashed `render_flipbook` frames are the starting art.)
* **Viewer:** instanced billboards on the stepped clock. Smoke on chimney buildings (intact/damaged), flicker on lanterns when glow > 0.3, splashes at coast cells from layout emitters, ashfall when Weather = Ashfall (Q5).
* **Check:** pipeline tests (palette, dithering, naming, frame count); smoke finds smoke-palette pixels in the screen region above chimney buildings.

## T8 — Taller characters (street zoom)
* **Pipeline:** `render_characters_tall.py`: 32×48, ~6 heads tall, larger face, same layer assembly. Idle + `walking-a/b` for all 12 → 36 sprites in a new `tall` grid sheet (12 columns) + matching normal sheet. IDs: `character_<culture>_<era>_<id>-tall_<state>`.
* **World scale:** the tall sprite is the 24 px sprite at 2× resolution (quad 0.667 × 1.0 world units), so a person stays one tile tall. Viewer swaps sheets at zoom 2×; keeps a stepped palette-locked oval drop shadow under every character.
* **Check:** palette, dithering, naming, size; identity test: the tall sprite contains the same skin/hair/cloth-base hexes as its 24 px sibling.
* **Risk:** this is the most art-heavy task; expect one contact-sheet iteration.

## T9 — Grading + night readability
* Retune dawn/sunset/night ramps (`make_palette.py`): value expansion about a pivot + gentler blue tint; keep the warm window/lantern glow. Default Noon on load (explicit, tested).
* **Proposed thresholds (Q7):** night keeps ≥ 4 distinct luminance bands (0.12 steps) across terrain+building pixels and a luminance stdev ≥ 70 % of Noon's; still 0 off-palette.

## Progress evidence
After each task: `docs/art/progress/T<n>-{before,after}-{noon,sunset}.png` and a side-by-side with `target-02-diorama.png` (once that file exists). I will show them to you before starting the next task.

## Questions needing your answer before I start

1. **Q1.** OK to create `docs/ART_BIBLE.md` from the Art Bible text you pasted (v1.0) with the Step-0 edits, as commit 0? Do you want a `CLAUDE.md`?
2. **Q2.** Please add the two reference images (I can't see them yet).
3. **Q3.** Billboard shadows: sun-facing proxy cards (stable) or camera-facing quads (swing with orbit)?
4. **Q4.** T3: MRT normal buffer (my preference) or a second normal pass?
5. **Q5.** T7: add a minimal Weather select (Clear / Ashfall) to the HUD?
6. **Q6.** Stepped clock default 8 fps or 12 fps?
7. **Q7.** T9 thresholds as proposed?

## Appendix — Step 0 diff (proposed, not applied)

See the chat reply; it is the single-bullet change in §02 plus two approved references in §03.
