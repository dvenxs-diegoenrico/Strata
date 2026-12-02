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

  // Lanterns no longer light fragments (that was a per-pixel loop): they are emissive ground decals, see decalFrag.
  vec3 shade(vec3 albedo, vec3 N, vec3 worldPos) {
    return albedo * (uAmbient + uSunColor * celBand(dot(N, uSunDir)));
  }
`;

// ---------------------------------------------------------------- solid geometry (terrain + buildings)
export const NANIM = 8;      // animated-tile groups (water, shallows, 3 river shapes, lava) -> uAnimXY slots
export const solidVert = /* glsl */ `
  #define NANIM ${NANIM}
  attribute vec2 aLocal;       // 0..1 across the face; may exceed 1 on tall cliffs (tile repeats via fract)
  attribute vec4 aRect;        // atlas rect (u0, v0, du, dv) of the 24x24 tile / sub-rect to sample
  attribute float aAnim;       // animated-tile group, or -1: the CPU points uAnimXY[group] at the current frame's cell
  uniform vec2 uAnimXY[NANIM];
  varying vec2 vLocal; varying vec4 vRect; varying vec3 vN; varying vec3 vW;
  void main() {
    vLocal = aLocal; vRect = aRect;
    if (aAnim > -0.5) vRect.xy = uAnimXY[int(aAnim + 0.5)];  // frame flip: whole 24x24 cell, texel-exact
    vN = normalize(mat3(modelMatrix) * normal);
    vec4 wp = modelMatrix * vec4(position, 1.0);
    vW = wp.xyz;
    gl_Position = projectionMatrix * viewMatrix * wp;
  }
`;

export const solidFrag = /* glsl */ `
  precision highp float;
  uniform sampler2D uAtlas;
  uniform float uGlow;                     // 0..1 window glow (dusk -> night)
  uniform vec3 uGlass, uGlassLo, uGlowHi, uGlowLo, uLavaHot;
  ${LIGHTING}
  varying vec2 vLocal; varying vec4 vRect; varying vec3 vN; varying vec3 vW;
  void main() {
    vec2 f = clamp(fract(vLocal), 0.0005, 0.9995);
    vec4 t = texture2D(uAtlas, vRect.xy + f * vRect.zw);      // NearestFilter: texel-exact
    if (t.a < 0.5) discard;
    vec3 col = shade(t.rgb, normalize(vN), vW);
    // lit windows: the 2x2 glass texels turn warm PALE GOLD over BRASS (Art Bible window glow)
    float hi = step(distance(t.rgb, uGlass),   0.02);
    float lo = step(distance(t.rgb, uGlassLo), 0.02);
    col = mix(col, uGlowHi, hi * uGlow);
    col = mix(col, uGlowLo, lo * uGlow);
    // molten lava is self-lit: its hot texels ignore the dark, so the crater glows at night (terracotta is also a
    // roof colour, so only lava_hot qualifies)
    float lava = step(distance(t.rgb, uLavaHot), 0.02);
    col = mix(col, max(col, t.rgb * 0.92), lava);
    gl_FragColor = vec4(col, 1.0);                               // alpha 1 = solid geometry
  }
`;

// ---------------------------------------------------------------- billboards (24x24 citizens + professions)
export const billboardVert = /* glsl */ `
  uniform vec4 uRect;
  varying vec2 vUv; varying vec3 vRight; varying vec3 vUp; varying vec3 vFacing; varying vec3 vW;
  void main() {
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
  varying vec2 vUv; varying vec3 vRight; varying vec3 vUp; varying vec3 vFacing; varying vec3 vW;
  void main() {
    vec4 t = texture2D(uAtlas, vUv);
    if (t.a < 0.5) discard;
    vec3 n = texture2D(uNormals, vUv).rgb * 2.0 - 1.0;          // +x right, +y up, +z toward the viewer
    vec3 N = normalize(vRight * n.x + vUp * n.y + vFacing * n.z);
    gl_FragColor = vec4(shade(t.rgb, N, vW), 0.0);                // alpha 0 marks "billboard" for the outline pass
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
  varying vec2 vUv; varying vec3 vW; varying float vFlip;
  void main() {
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
  varying vec2 vUv; varying vec3 vW; varying float vFlip;
  void main() {
    vec4 t = texture2D(uAtlas, vUv);
    if (t.a < 0.5) discard;
    vec3 n = texture2D(uNormals, vUv).rgb * 2.0 - 1.0;          // +x right, +y up, +z toward the viewer
    n.x *= vFlip;                                                // mirrored sprite -> mirrored normals
    vec3 N = normalize(uRight * n.x + uUp * n.y + uFacing * n.z);
    gl_FragColor = vec4(shade(t.rgb, N, vW), 0.0);                // alpha 0 marks "billboard" for the outline pass
  }
`;

// ---------------------------------------------------------------- instanced scatter props (trees, shrubs, rocks...)
// One draw call for every prop: the atlas rect is a per-instance attribute; the matrix carries yaw, tilt and scale.
export const propVert = /* glsl */ `
  attribute vec4 aRect;
  varying vec2 vUv; varying vec3 vRight; varying vec3 vUp; varying vec3 vFacing; varying vec3 vW;
  void main() {
    vUv = aRect.xy + vec2(uv.x, 1.0 - uv.y) * aRect.zw;
    mat4 m = modelMatrix;
    #ifdef USE_INSTANCING
      m = modelMatrix * instanceMatrix;
    #endif
    vRight  = normalize(mat3(m)[0]);
    vUp     = normalize(mat3(m)[1]);
    vFacing = normalize(mat3(m)[2]);
    vec4 wp = m * vec4(position, 1.0);
    vW = wp.xyz;
    gl_Position = projectionMatrix * viewMatrix * wp;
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
