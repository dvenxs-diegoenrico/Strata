// GLSL for the STRATA HD-2D prototype (WebGL2 / GLSL ES 3.00 via three.js ShaderMaterial).
//
// Pass order (all at the low internal resolution, NearestFilter, no MSAA):
//   1. scene   : cel-shaded terrain / buildings + lit billboards -> colour RT (+ depth texture)
//   2. outline : depth-based #171916 ink lines                   -> colour RT
//   3. palette : snap every pixel via the 3D palette LUT (1 fetch) -> colour RT
//   4. blit    : integer-scaled nearest upscale to the canvas
//
// Colours are written raw (no sRGB conversion anywhere): the art is authored in sRGB hex and we keep it that way.

// ---------------------------------------------------------------- shared lighting
const LIGHTING = /* glsl */ `
  uniform vec3  uSunDir;      // unit vector pointing TOWARD the sun/moon
  uniform vec3  uSunColor;
  uniform vec3  uAmbient;
  uniform float uCel;         // 1 = 3-band stepped shading, 0 = smooth Lambert (to inspect the raw look)

  // 3-band stepped (toon) response: SHADOW / MIDTONE / HIGHLIGHT
  float celBand(float ndl) {
    if (uCel < 0.5) return clamp(ndl, 0.0, 1.0) * 0.6;
    return ndl > 0.60 ? 0.60 : (ndl > 0.12 ? 0.32 : 0.0);
  }

  // t1 cast shadows: one sun/moon depth map (src/shadows.js). A shadowed fragment simply loses the sun term, i.e. it
  // drops to the SHADOW band: shadows are hard-edged, texel-crisp and share the cel ramp with form shading.
  uniform sampler2D uShadowMap;
  uniform mat4  uSunVP;
  uniform float uShadowOn;
  uniform float uShadowBias;
  float sunVis(vec3 wp, vec3 N) {
    if (uShadowOn < 0.5) return 1.0;
    vec4 sp = uSunVP * vec4(wp + N * 0.05, 1.0);                  // normal offset: no acne on slopes
    vec3 c = sp.xyz / sp.w * 0.5 + 0.5;
    if (c.x < 0.0 || c.y < 0.0 || c.x > 1.0 || c.y > 1.0 || c.z > 1.0) return 1.0;
    return c.z - uShadowBias > texture2D(uShadowMap, c.xy).x ? 0.0 : 1.0;
  }
  vec3 shadeV(vec3 albedo, vec3 N, float vis) {
    return albedo * (uAmbient + uSunColor * celBand(dot(N, uSunDir)) * vis);
  }
  // Lanterns no longer light fragments (that was a per-pixel loop): they are emissive ground decals, see decalFrag.
  vec3 shade(vec3 albedo, vec3 N, vec3 worldPos) {
    return shadeV(albedo, N, sunVis(worldPos, N));
  }
  // upright cards (characters, props) are lit or shadowed as a whole by the ground under their feet: a card never
  // shadows itself, and a villager stepping into a building's shadow darkens exactly as the ground does
  vec3 shadeCard(vec3 albedo, vec3 N, vec3 feet) {
    return shadeV(albedo, N, sunVis(feet + vec3(0.0, 0.25, 0.0), vec3(0.0, 1.0, 0.0)));
  }
`;

// ---------------------------------------------------------------- shared helpers
const HASH = /* glsl */ `
  float hash3(vec3 p) { p = fract(p * vec3(0.1031, 0.1030, 0.0973)); p += dot(p, p.yxz + 33.33); return fract((p.x + p.y) * p.z); }
`;
// t7 seasons, LAYERED (Art Bible §07: "layered (not tinted) seasonal effects"): every change swaps whole palette
// entries or lays opaque clusters on top; nothing is colour-multiplied. uSeasonFx = 0 once the pipeline ships seasonal
// art (then the viewer swaps sprites instead, see main.js applySeason).
const SEASON = /* glsl */ `
  uniform float uSeason, uSeasonFx, uSnow;
  uniform vec3 uLeaf[3], uAutumnA[3], uAutumnB[3], uSnowHi, uSnowLo;
  // autumn: deciduous foliage (a hashed ~2/3 of plants; the rest read as evergreen) turns ochre or madder
  vec3 autumn(vec3 c, float h) {
    if (uSeasonFx < 0.5 || uSeason < 1.5 || uSeason > 2.5 || h > 0.66) return c;
    for (int i = 0; i < 3; i++) if (distance(c, uLeaf[i]) < 0.02) return h < 0.33 ? uAutumnA[i] : uAutumnB[i];
    return c;
  }
  // winter: snow lies in DRIFTS - smooth 2-octave value noise sampled on the texel grid and thresholded, so patches
  // have clean organic edges (one lo-tone texel band) instead of speckle; more cover with altitude
  float vnoise(vec2 p) {
    vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
    float a = hash3(vec3(i, 3.0)), b = hash3(vec3(i + vec2(1.0, 0.0), 3.0));
    float c = hash3(vec3(i + vec2(0.0, 1.0), 3.0)), d = hash3(vec3(i + vec2(1.0, 1.0), 3.0));
    return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
  }
  vec3 snowAt(vec3 c, vec2 texel, float upness, float alt) {
    if (uSeasonFx < 0.5 || uSnow <= 0.0 || upness < 0.55) return c;
    vec2 p = texel / 24.0;                                       // back to world units, quantised to whole texels
    float n = 0.65 * vnoise(p * 1.3) + 0.35 * vnoise(p * 4.1 + 7.0);
    float th = 1.0 - uSnow * (0.80 + 0.35 * clamp(alt, 0.0, 1.0));
    return n > th + 0.035 ? uSnowHi : (n > th ? uSnowLo : c);
  }
  // sprites: snow caps on top-lit texels, in 2x2-texel clusters on the sprite's own grid
  vec3 snow(vec3 c, vec2 cell, float upness, float alt) {
    if (uSeasonFx < 0.5 || uSnow <= 0.0 || upness < 0.55) return c;
    return hash3(vec3(cell, 11.0)) < uSnow * 0.8 ? uSnowHi : c;
  }
`;

// t2 swell: the open sea rises and falls in WHOLE texels (-1/0/+1 of 1/24 unit), in long diagonal rollers plus a slow
// cross-swell, so the geometry never shows sub-texel wobble. Shared by the water mesh and the foam strips.
const SWELL = /* glsl */ `
  float swell(vec2 p, float t) {
    float w = sin(dot(p, vec2(0.55, 0.83)) * 0.9 - t * 1.25) + 0.45 * sin(p.x * 0.37 - p.y * 0.21 + t * 0.6);
    return clamp(floor(w * 0.85 + 0.5), -1.0, 1.0) / 24.0;
  }
`;

// ---------------------------------------------------------------- solid geometry (terrain + buildings)
export const NANIM = 8;
export const NBLD = 24;      // t8: cutaway slots (one per building; the village has 19)      // animated-tile groups (water, shallows, 3 river shapes, lava) -> uAnimXY slots
export const solidVert = /* glsl */ `
  #define NANIM ${NANIM}
  attribute vec2 aLocal;       // 0..1 across the face; may exceed 1 on tall cliffs (tile repeats via fract)
  attribute vec4 aRect;        // atlas rect (u0, v0, du, dv) of the 24x24 tile / sub-rect to sample
  attribute float aAnim;       // animated-tile group, or -1: the CPU points uAnimXY[group] at the current frame's cell
  uniform vec2 uAnimXY[NANIM];
  uniform float uWaterMask[NANIM];  // 1 = open-sea group (swells); rivers/lava never move
  uniform float uTime;
  #define NBLD ${NBLD}
  attribute vec3 aCut;              // t8: (building, part, floor y) - see world.js PART
  uniform float uCut[NBLD];
  varying vec2 vLocal; varying vec4 vRect; varying vec3 vN; varying vec3 vW; varying float vWater;
  ${SWELL}
  void main() {
    vLocal = aLocal; vRect = aRect; vWater = 0.0;
    vec3 pos = position;
    if (aAnim > -0.5) {
      int g = int(aAnim + 0.5);
      vRect.xy = uAnimXY[g];                                   // frame flip: whole 24x24 cell, texel-exact
      vWater = uWaterMask[g];
      if (vWater > 0.5 && pos.y < 0.25) pos.y += swell(pos.xz, uTime);   // t2: open sea rolls (deep cells only)
    }
    // t8 cutaway: a cut building loses its roof, its walls drop to a 0.14-unit stub and its interior appears;
    // an uncut building hides its interior. Hidden parts collapse to one point (zero-area triangles).
    if (aCut.x > -0.5) {
      float cut = uCut[int(aCut.x + 0.5)];
      if (aCut.y > 2.5) { if (cut < 0.5) pos = vec3(0.0, -200.0, 0.0); }
      else if (cut > 0.5) {
        if (aCut.y > 0.5 && aCut.y < 1.5) pos = vec3(0.0, -200.0, 0.0);
        else if (aCut.y > 1.5) pos.y = min(pos.y, aCut.z + 0.14);
      }
    }
    vN = normalize(mat3(modelMatrix) * normal);
    vec4 wp = modelMatrix * vec4(pos, 1.0);
    vW = wp.xyz;
    gl_Position = projectionMatrix * viewMatrix * wp;
  }
`;

export const solidFrag = /* glsl */ `
  precision highp float;
  uniform sampler2D uAtlas;
  uniform float uGlow;                     // 0..1 window glow (dusk -> night)
  uniform vec3 uGlass, uGlassLo, uGlowHi, uGlowLo, uLavaHot;
  uniform vec3 uFoam, uViewDir;
  uniform float uTime;
  uniform float uNoInk;                    // 1 = low relief (furrows): never inked, reads as texture not as objects
  ${LIGHTING}
  ${HASH}
  ${SEASON}
  varying vec2 vLocal; varying vec4 vRect; varying vec3 vN; varying vec3 vW; varying float vWater;
  void main() {
    vec2 f = clamp(fract(vLocal), 0.0005, 0.9995);
    vec4 t = texture2D(uAtlas, vRect.xy + f * vRect.zw);      // NearestFilter: texel-exact
    if (t.a < 0.5) discard;
    vec3 alb = autumn(t.rgb, hash3(vec3(floor(vW.xz), 5.0)));
    if (vWater < 0.5 && distance(t.rgb, uLavaHot) > 0.02) alb = snowAt(alb, floor(vW.xz * 24.0), vN.y, (vW.y - 1.4) / 2.5);
    vec3 col = shade(alb, normalize(vN), vW);
    // lit windows: the 2x2 glass texels turn warm PALE GOLD over BRASS (Art Bible window glow)
    float hi = step(distance(t.rgb, uGlass),   0.02);
    float lo = step(distance(t.rgb, uGlassLo), 0.02);
    col = mix(col, uGlowHi, hi * uGlow);
    col = mix(col, uGlowLo, lo * uGlow);
    // molten lava is self-lit: its hot texels ignore the dark, so the crater glows at night (terracotta is also a
    // roof colour, so only lava_hot qualifies)
    float lava = step(distance(t.rgb, uLavaHot), 0.02);
    col = mix(col, max(col, t.rgb * 0.92), lava);
    // t2 glints: sun/moon specks on water, as 2x1-texel clusters that re-roll 4x a second. Probability follows the mirror
    // reflection toward the camera, so the sun path on the sea lights up at dawn/sunset and the moon path at night.
    if (vWater > 0.5 && vN.y > 0.5) {
      vec3 R = reflect(-uSunDir, vec3(0.0, 1.0, 0.0));
      float spec = clamp(dot(R, uViewDir), 0.0, 1.0);
      vec2 cell = floor(vec2(vW.x * 12.0, vW.z * 24.0));
      float h = hash3(vec3(cell, floor(uTime * 4.0)));
      float p = (0.007 + 0.26 * spec * spec * spec) * sunVis(vW, vec3(0.0, 1.0, 0.0)) * step(0.15, uSunDir.y);
      if (h < p) col = uFoam * (0.75 + 0.35 * length(uSunColor) / 1.7);
    }
    gl_FragColor = vec4(col, 1.0 - uNoInk);                      // alpha 1 = solid geometry (0 = skip ink)
  }
`;

// ---------------------------------------------------------------- billboards (24x24 citizens + professions)
export const billboardVert = /* glsl */ `
  uniform vec4 uRect;
  varying vec2 vUv; varying vec3 vRight; varying vec3 vUp; varying vec3 vFacing; varying vec3 vW; varying vec3 vFeet;
  void main() {
    vFeet = modelMatrix[3].xyz;
    vUv = uRect.xy + vec2(uv.x, 1.0 - uv.y) * uRect.zw;      // atlas is top-down (flipY = false)
    vRight  = normalize(mat3(modelMatrix)[0]);
    vUp     = normalize(mat3(modelMatrix)[1]);               // tilted with the sprite
    vFacing = normalize(mat3(modelMatrix)[2]);
    vec4 wp = modelMatrix * vec4(position, 1.0);
    vW = wp.xyz;
    gl_Position = projectionMatrix * viewMatrix * wp;
  }
`;

export const billboardFrag = /* glsl */ `
  precision highp float;
  uniform sampler2D uAtlas;
  uniform sampler2D uNormals;              // sprites_normal.png: same UV layout as the atlas
  ${LIGHTING}
  ${HASH}
  ${SEASON}
  uniform vec2 uAtlasPx;                   // atlas size in texels: snow clusters stay on the sprite's own texel grid
  varying vec2 vUv; varying vec3 vRight; varying vec3 vUp; varying vec3 vFacing; varying vec3 vW; varying vec3 vFeet;
  void main() {
    vec4 t = texture2D(uAtlas, vUv);
    if (t.a < 0.5) discard;
    vec3 n = texture2D(uNormals, vUv).rgb * 2.0 - 1.0;          // +x right, +y up, +z toward the viewer
    vec3 N = normalize(vRight * n.x + vUp * n.y + vFacing * n.z);
    vec3 alb = autumn(t.rgb, hash3(vec3(floor(vFeet.xz * 3.0), 5.0)));
    alb = snow(alb, floor(vUv * uAtlasPx * 0.5), n.y + 0.2, 0.5);             // snow caps on top-lit texels (2x2 clusters)
    gl_FragColor = vec4(shadeCard(alb, N, vFeet), 0.0);                // alpha 0 marks "billboard" for the outline pass
  }
`;

// ---------------------------------------------------------------- moving sprites: ONE instanced draw (src/anim.js)
// Villagers, walkers, professions, boats, gulls and smoke. Per instance: feet position, atlas rect (the CPU swaps it
// to animate), mirror/scale/sway. Same lean-back + vertical compensation as the props (uUp is the tilted up vector,
// uStretch = 1/cos(elev - tilt)). The feet are snapped to the render target's pixel grid every frame, so moving
// sprites glide one whole texel at a time: no sub-texel resampling, no shimmer, at any speed.
export const spriteVert = /* glsl */ `
  attribute vec3 iPos;         // feet (world)
  attribute vec4 iRect;        // atlas rect (u0, v0, du, dv)
  attribute vec4 iMisc;        // x: facing (+1 / -1 = mirrored), y: integer scale, z: sway at the top (world units), w: sway phase
  uniform vec3 uRight, uUp;    // camera-facing basis (uUp leans back toward the camera)
  uniform float uStretch;
  uniform float uTime;
  uniform vec2 uRes;           // internal render-target size (px)
  varying vec2 vUv; varying vec3 vW; varying float vFlip; varying vec3 vFeet;
  void main() {
    vFeet = iPos;
    vec2 q = position.xy * iMisc.y;                              // plane: x in [-.5,.5], y in [0,1] (pivot at the feet)
    q.x += iMisc.z * sin(uTime * 1.7 + iMisc.w) * position.y * position.y;   // wind sway, rooted at the feet
    vec3 wp = iPos + uRight * q.x + uUp * (q.y * uStretch);
    vec4 clip = projectionMatrix * viewMatrix * vec4(wp, 1.0);
    vec4 o = projectionMatrix * viewMatrix * vec4(iPos, 1.0);
    vec2 px = (o.xy / o.w * 0.5 + 0.5) * uRes;
    clip.xy += (floor(px + 0.5) - px) / uRes * 2.0 * clip.w;     // snap the feet to a pixel corner
    gl_Position = clip;
    vFlip = iMisc.x;
    vUv = iRect.xy + vec2(iMisc.x > 0.0 ? uv.x : 1.0 - uv.x, 1.0 - uv.y) * iRect.zw;   // atlas is top-down
    vW = wp;
  }
`;

export const spriteFrag = /* glsl */ `
  precision highp float;
  uniform sampler2D uAtlas;
  uniform sampler2D uNormals;              // sprites_normal.png: same UV layout as the atlas
  uniform vec3 uRight, uUp, uFacing;
  ${LIGHTING}
  varying vec2 vUv; varying vec3 vW; varying float vFlip; varying vec3 vFeet;
  void main() {
    vec4 t = texture2D(uAtlas, vUv);
    if (t.a < 0.5) discard;
    vec3 n = texture2D(uNormals, vUv).rgb * 2.0 - 1.0;          // +x right, +y up, +z toward the viewer
    n.x *= vFlip;                                                // mirrored sprite -> mirrored normals
    vec3 N = normalize(uRight * n.x + uUp * n.y + uFacing * n.z);
    gl_FragColor = vec4(shadeCard(t.rgb, N, vFeet), 0.0);                // alpha 0 marks "billboard" for the outline pass
  }
`;

// ---------------------------------------------------------------- instanced scatter props (trees, shrubs, rocks...)
// One draw call for every prop: the atlas rect is a per-instance attribute; the matrix carries yaw, tilt and scale.
export const propVert = /* glsl */ `
  attribute vec4 aRect;
  varying vec2 vUv; varying vec3 vRight; varying vec3 vUp; varying vec3 vFacing; varying vec3 vW; varying vec3 vFeet;
  void main() {
    vUv = aRect.xy + vec2(uv.x, 1.0 - uv.y) * aRect.zw;
    mat4 m = modelMatrix;
    #ifdef USE_INSTANCING
      m = modelMatrix * instanceMatrix;
    #endif
    vRight  = normalize(mat3(m)[0]);
    vUp     = normalize(mat3(m)[1]);
    vFacing = normalize(mat3(m)[2]);
    vFeet   = m[3].xyz;
    vec4 wp = m * vec4(position, 1.0);
    vW = wp.xyz;
    gl_Position = projectionMatrix * viewMatrix * wp;
  }
`;

// ---------------------------------------------------------------- t1: shadow (depth-only) pass, rendered from the sun
// Depth is all that matters; fragments only discard transparent texels so cut-outs (scaffolds, roof holes, leaves)
// cast the right silhouette.
export const depthPlainFrag = /* glsl */ `
  void main() { gl_FragColor = vec4(1.0); }
`;
export const depthSolidFrag = /* glsl */ `
  precision highp float;
  uniform sampler2D uAtlas;
  varying vec2 vLocal; varying vec4 vRect; varying vec3 vN; varying vec3 vW;
  void main() {
    vec2 f = clamp(fract(vLocal), 0.0005, 0.9995);
    if (texture2D(uAtlas, vRect.xy + f * vRect.zw).a < 0.5) discard;
    gl_FragColor = vec4(1.0);
  }
`;
// cards in the shadow pass turn to face the sun (upright, no lean), so their shadow is the sprite silhouette
export const depthPropVert = /* glsl */ `
  attribute vec4 aRect;
  uniform vec3 uSunRight;
  varying vec2 vUv;
  void main() {
    vUv = aRect.xy + vec2(uv.x, 1.0 - uv.y) * aRect.zw;
    mat4 m = modelMatrix;
    #ifdef USE_INSTANCING
      m = modelMatrix * instanceMatrix;
    #endif
    float sc = length(m[0].xyz);
    vec3 wp = m[3].xyz + uSunRight * position.x * sc + vec3(0.0, position.y * sc, 0.0);
    gl_Position = projectionMatrix * viewMatrix * vec4(wp, 1.0);
  }
`;
export const depthCardFrag = /* glsl */ `
  precision highp float;
  uniform sampler2D uAtlas;
  varying vec2 vUv;
  void main() { if (texture2D(uAtlas, vUv).a < 0.5) discard; gl_FragColor = vec4(1.0); }
`;

// ---------------------------------------------------------------- t6: shoreline foam (procedural placeholder)
// Strips lying on the water along every sea/land edge. aShore.x runs along the coast (world units), aShore.y goes from
// the shore (0) out to sea (1 = STRIP width). A foam line laps in and out on whole texels with a coast-specific phase,
// trailed by lace that breaks up into 2-texel clusters. If the pipeline ships a foam sequence, uFoamRect samples it
// instead (see docs/ART_BIBLE.md, viewer asset contracts).
export const foamVert = /* glsl */ `
  attribute vec2 aShore;
  uniform float uTime;
  varying vec2 vShore; varying vec3 vW;
  void main() {
    vShore = aShore;
    vec4 wp = modelMatrix * vec4(position, 1.0);
    vW = wp.xyz;
    gl_Position = projectionMatrix * viewMatrix * wp;
  }
`;
export const foamFrag = /* glsl */ `
  precision highp float;
  uniform float uTime, uWidth, uUseAtlas;
  uniform vec3 uFoam, uFoamLo;
  uniform sampler2D uAtlas;
  uniform vec4 uFoamRect;
  ${LIGHTING}
  ${HASH}
  varying vec2 vShore; varying vec3 vW;
  void main() {
    float texel = 1.0 / 24.0;
    float along = floor(vShore.x * 24.0), out_ = floor(vShore.y * uWidth * 24.0) * texel;   // texel grid
    vec3 c;
    if (uUseAtlas > 0.5) {
      vec4 t = texture2D(uAtlas, uFoamRect.xy + vec2(fract(vShore.x), vShore.y) * uFoamRect.zw);
      if (t.a < 0.5) discard;
      c = t.rgb;
    } else {
      float ph = hash3(vec3(floor(vShore.x * 0.5), 7.0, 1.0)) * 6.283;         // each stretch of coast has its own beat
      float lap = 0.5 + 0.5 * sin(uTime * 1.3 + ph + vShore.x * 0.6);
      float front = floor((0.05 + 0.16 * lap) * 24.0) * texel;                  // the breaking line, whole texels
      float d = out_ - front;
      bool line = d >= 0.0 && d < 2.0 * texel;
      float lace = hash3(vec3(floor(along * 0.5), floor(out_ * 12.0), floor(uTime * 2.0 + ph)));
      bool trail = d < 0.0 && lace < 0.45 * (1.0 - out_ / max(front, texel));  // wash behind the line thins toward shore
      bool gap = hash3(vec3(floor(along / 3.0), 3.0, floor(uTime * 0.7 + ph))) < 0.18;   // the line breaks now and then
      if (!(line && !gap) && !trail) discard;
      c = line ? uFoam : uFoamLo;
    }
    gl_FragColor = vec4(shadeV(c, vec3(0.0, 1.0, 0.0), sunVis(vW, vec3(0.0, 1.0, 0.0))) * 1.25, 1.0);
  }
`;

// ---------------------------------------------------------------- lantern light pools (emissive ground decals)
// A flat disc blended over the ground: RGB mixes toward warm brass, destination alpha is preserved so the outline pass
// still sees solid geometry. Two stepped rings per lantern read as a banded pool of light after the palette snap.
export const decalFrag = /* glsl */ `
  precision highp float;
  uniform vec3 uColor;
  uniform float uAlpha;
  void main() { gl_FragColor = vec4(uColor, uAlpha); }
`;

// ---------------------------------------------------------------- unlit emissive props (lantern lamps)
export const emissiveFrag = /* glsl */ `
  precision highp float;
  uniform vec3 uColor;
  void main() { gl_FragColor = vec4(uColor, 1.0); }
`;
export const emissiveVert = /* glsl */ `
  void main() { gl_Position = projectionMatrix * viewMatrix * modelMatrix * vec4(position, 1.0); }
`;

// ---------------------------------------------------------------- full-screen helpers
export const fsVert = /* glsl */ `
  varying vec2 vUv;
  void main() { vUv = uv; gl_Position = vec4(position.xy, 0.0, 1.0); }
`;

// ---------------------------------------------------------------- 3. depth-based ink outline
// A 3x3 depth kernel (slope-compensated: second differences, so a tilted plane gives ~0 while silhouettes and
// creases spike). Silhouettes ink the FAR side pixel (1px, hugging the nearer solid); creases (cliff tops, roof
// ridges) use non-maximum suppression to stay 1px. Billboards (alpha 0) never get inked: their sprites carry
// their own selective outline.
export const outlineFrag = /* glsl */ `
  precision highp float;
  uniform sampler2D tColor, tDepth;
  uniform vec2  uTexel;
  uniform float uEnable, uNear, uFar, uJump, uCrease;
  uniform vec3  uInk;
  varying vec2 vUv;
  float D(vec2 o) { return texture2D(tDepth, vUv + o * uTexel).x * (uFar - uNear); }
  float A(vec2 o) { return texture2D(tColor, vUv + o * uTexel).a; }
  void main() {
    vec4 c = texture2D(tColor, vUv);
    if (uEnable > 0.5) {
      float d0 = D(vec2(0.0));
      float dl = D(vec2(-1.0, 0.0)), dr = D(vec2(1.0, 0.0)), du = D(vec2(0.0, 1.0)), dd = D(vec2(0.0, -1.0));
      float dmin = min(min(dl, dr), min(du, dd));
      float dmax = max(max(abs(dl - d0), abs(dr - d0)), max(abs(du - d0), abs(dd - d0)));
      bool ink = false;
      if (d0 - dmin > uJump && d0 < (uFar - uNear) * 0.999) {
        // silhouette: we are the far pixel; ink only if the nearer neighbour is solid geometry (not a billboard)
        vec2 o = vec2(0.0);
        float best = d0;
        if (dl < best) { best = dl; o = vec2(-1.0, 0.0); }
        if (dr < best) { best = dr; o = vec2(1.0, 0.0); }
        if (du < best) { best = du; o = vec2(0.0, 1.0); }
        if (dd < best) { best = dd; o = vec2(0.0, -1.0); }
        ink = A(o) > 0.5;
      } else if (dmax < uJump && c.a > 0.5 && A(vec2(-1.0,0.0)) > 0.5 && A(vec2(1.0,0.0)) > 0.5 && A(vec2(0.0,1.0)) > 0.5 && A(vec2(0.0,-1.0)) > 0.5) {
        // crease: second difference with non-maximum suppression so the line stays 1px
        float lh  = abs(dl + dr - 2.0 * d0);
        float lv  = abs(du + dd - 2.0 * d0);
        float lhl = abs(D(vec2(-2.0, 0.0)) + d0 - 2.0 * dl), lhr = abs(D(vec2(2.0, 0.0)) + d0 - 2.0 * dr);
        float lvu = abs(D(vec2(0.0, 2.0)) + d0 - 2.0 * du),  lvd = abs(D(vec2(0.0, -2.0)) + d0 - 2.0 * dd);
        bool h = lh > uCrease && lh > lhl && lh >= lhr;
        bool v = lv > uCrease && lv > lvu && lv >= lvd;
        ink = h || v;
      }
      if (ink) c.rgb = uInk;
    }
    gl_FragColor = c;
  }
`;

// ---------------------------------------------------------------- 4. palette lock (O(1))
// palette_lut_3d.png bakes "nearest official hex" for a 16x16x16 RGB grid into 256x(16*rows) texels: texel(x = r + 16*b,
// y = row*16 + g). Snapping a pixel is ONE texelFetch - no loop over the palette. Row = active time of day
// (0 noon/base palette, 1 dawn, 2 sunset, 3 night), so lighting ramps are honoured too.
export const paletteFrag = /* glsl */ `
  precision highp float;
  uniform sampler2D tColor, tLut3D;
  uniform float uEnable, uRow;
  varying vec2 vUv;
  void main() {
    vec4 c = texture2D(tColor, vUv);
    if (uEnable > 0.5) {
      vec3 q = floor(clamp(c.rgb, 0.0, 1.0) * 15.0 + 0.5);                       // 0..15 per channel
      ivec2 p = ivec2(int(q.r) + 16 * int(q.b), int(uRow) * 16 + int(q.g));
      c.rgb = texelFetch(tLut3D, p, 0).rgb;
    }
    gl_FragColor = c;
  }
`;

export const blitFrag = /* glsl */ `
  precision highp float;
  uniform sampler2D tColor;
  varying vec2 vUv;
  void main() { gl_FragColor = vec4(texture2D(tColor, vUv).rgb, 1.0); }
`;
