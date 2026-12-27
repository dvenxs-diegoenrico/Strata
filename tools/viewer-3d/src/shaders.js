// GLSL for the STRATA HD-2D prototype (WebGL2 / GLSL ES 3.00 via three.js ShaderMaterial).
//
// Passes (all at the low internal resolution, NearestFilter, no MSAA, except the shadow map):
//   0. shadow  : sun/moon depth map of every caster (hard compare -> flat shadow shapes)
//   1. reflect : mirrored scene above the sea plane (soft planar reflection source)
//   2. scene   : cel-shaded terrain / buildings / leaf-card trees / water / billboards -> colour RT (+ depth texture)
//   3. edges   : 1px dark ink on silhouettes + creases, LIGHT lines on creases that face the sun
//   4. palette : snap every pixel via the 3D palette LUT (ONE texelFetch)
//   5. blit    : integer-scaled nearest upscale to the canvas
//
// Colours are written raw (no sRGB conversion anywhere): the art is authored in sRGB hex and we keep it that way.

// ---------------------------------------------------------------- shared lighting (3-band cel + hard shadows)
const LIGHTING = /* glsl */ `
  uniform vec3  uSunDir;      // unit vector pointing TOWARD the sun/moon
  uniform vec3  uSunColor;
  uniform vec3  uAmbient;
  uniform float uCel;         // 1 = 3-band stepped shading, 0 = smooth Lambert (to inspect the raw look)
  uniform float uTime;        // STEPPED world clock (12 fps): water ripples + tree sway
  uniform float uClipY;       // reflection pass: discard everything below the water plane
  uniform float uReflectPass; // reflection pass writes alpha 1 for every pixel that carries geometry
  uniform sampler2D uShadowMap;
  uniform mat4  uLightVP;
  uniform float uShadowOn;

  // 3-band stepped (toon) response: SHADOW / MIDTONE / HIGHLIGHT
  float celBand(float ndl) {
    if (uCel < 0.5) return clamp(ndl, 0.0, 1.0) * 0.6;
    return ndl > 0.60 ? 0.60 : (ndl > 0.12 ? 0.32 : 0.0);
  }

  // Hard shadow-map compare, normal-offset to avoid acne. Result is 0/1: shadows are flat shapes, never gradients.
  float shadowAt(vec3 wp, vec3 N) {
    if (uShadowOn < 0.5) return 0.0;
    vec4 sc = uLightVP * vec4(wp + N * 0.045, 1.0);
    vec3 p = sc.xyz * 0.5 + 0.5;
    if (p.x < 0.0 || p.x > 1.0 || p.y < 0.0 || p.y > 1.0 || p.z > 1.0) return 0.0;
    return (p.z - 0.0009 > texture2D(uShadowMap, p.xy).x) ? 1.0 : 0.0;
  }

  // A cast shadow drops the surface to the SHADOW band (ambient only): same 3 steps, hard edges.
  vec3 shade(vec3 albedo, vec3 N, vec3 worldPos) {
    float b = celBand(dot(N, uSunDir));
    if (shadowAt(worldPos, N) > 0.5) b = 0.0;
    return albedo * (uAmbient + uSunColor * b);
  }
`;

// ---------------------------------------------------------------- solid geometry (terrain + buildings + trunks)
export const solidVert = /* glsl */ `
  attribute vec2 aLocal;       // 0..1 across the face; may exceed 1 on tall cliffs (tile repeats via fract)
  attribute vec4 aRect;        // atlas rect (u0, v0, du, dv) of the 24x24 tile / sub-rect to sample
  varying vec2 vLocal; varying vec4 vRect; varying vec3 vN; varying vec3 vW;
  void main() {
    vLocal = aLocal; vRect = aRect;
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
  uniform vec3 uGlass, uGlassLo, uGlowHi, uGlowLo;
  ${LIGHTING}
  varying vec2 vLocal; varying vec4 vRect; varying vec3 vN; varying vec3 vW;
  void main() {
    if (vW.y < uClipY) discard;
    vec2 f = clamp(fract(vLocal), 0.0005, 0.9995);
    vec4 t = texture2D(uAtlas, vRect.xy + f * vRect.zw);     // NearestFilter: texel-exact
    if (t.a < 0.5) discard;
    vec3 col = shade(t.rgb, normalize(vN), vW);
    // lit windows: the 2x2 glass texels turn warm PALE GOLD over BRASS (Art Bible window glow)
    float hi = step(distance(t.rgb, uGlass),   0.02);
    float lo = step(distance(t.rgb, uGlassLo), 0.02);
    col = mix(col, uGlowHi, hi * uGlow);
    col = mix(col, uGlowLo, lo * uGlow);
    gl_FragColor = vec4(col, 1.0);                           // alpha 1 = solid geometry
  }
`;

// ---------------------------------------------------------------- leaf-card trees
// Each tree is a cluster of small cards carrying a leafy cutout; card normals point out of the canopy so the same
// 3-band cel step paints highlight / mid / shadow clumps across it. Sway is applied on the stepped clock, in the shadow
// pass too, so the cast shadow sways with the leaves.
const SWAY = /* glsl */ `
  vec3 swayPos(vec3 wp, float w) {
    wp.x += sin(uTime * 2.6 + wp.z * 1.3 + wp.x * 0.7) * 0.030 * w;
    wp.z += cos(uTime * 2.1 + wp.x * 1.1) * 0.020 * w;
    return wp;
  }
`;
export const leafVert = /* glsl */ `
  attribute vec3 aTint; attribute float aSway;
  uniform float uTime;
  ${SWAY}
  varying vec2 vUv; varying vec3 vN; varying vec3 vW; varying vec3 vTint;
  void main() {
    vUv = uv; vTint = aTint;
    vN = normalize(mat3(modelMatrix) * normal);
    vec3 wp = swayPos((modelMatrix * vec4(position, 1.0)).xyz, aSway);
    vW = wp;
    gl_Position = projectionMatrix * viewMatrix * vec4(wp, 1.0);
  }
`;
export const leafFrag = /* glsl */ `
  precision highp float;
  uniform sampler2D uLeaf;
  ${LIGHTING}
  varying vec2 vUv; varying vec3 vN; varying vec3 vW; varying vec3 vTint;
  void main() {
    if (vW.y < uClipY) discard;
    vec4 t = texture2D(uLeaf, vUv);
    if (t.a < 0.5) discard;
    gl_FragColor = vec4(shade(t.rgb * vTint, normalize(vN), vW), 1.0);
  }
`;

// ---------------------------------------------------------------- shadow-map casters (depth only)
export const depthVert = /* glsl */ `
  void main() { gl_Position = projectionMatrix * viewMatrix * modelMatrix * vec4(position, 1.0); }
`;
export const depthFrag = /* glsl */ `
  precision highp float;
  void main() { gl_FragColor = vec4(1.0); }
`;
export const leafDepthVert = /* glsl */ `
  attribute float aSway;
  uniform float uTime;
  ${SWAY}
  varying vec2 vUv;
  void main() {
    vUv = uv;
    vec3 wp = swayPos((modelMatrix * vec4(position, 1.0)).xyz, aSway);
    gl_Position = projectionMatrix * viewMatrix * vec4(wp, 1.0);
  }
`;
export const leafDepthFrag = /* glsl */ `
  precision highp float;
  uniform sampler2D uLeaf;
  varying vec2 vUv;
  void main() {
    if (texture2D(uLeaf, vUv).a < 0.5) discard;              // leafy cutout shadow, not a square
    gl_FragColor = vec4(1.0);
  }
`;

// ---------------------------------------------------------------- billboards (24x24 citizens + professions) + instanced props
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
    if (vW.y < uClipY) discard;
    vec4 t = texture2D(uAtlas, vUv);
    if (t.a < 0.5) discard;
    vec3 n = texture2D(uNormals, vUv).rgb * 2.0 - 1.0;          // +x right, +y up, +z toward the viewer
    vec3 N = normalize(vRight * n.x + vUp * n.y + vFacing * n.z);
    // alpha 0 marks "billboard" for the edge pass (sprites carry their own outline); the reflection pass wants alpha 1
    gl_FragColor = vec4(shade(t.rgb, N, vW), uReflectPass > 0.5 ? 1.0 : 0.0);
  }
`;

// One draw call for every scatter prop / effect: the atlas rect is a per-instance attribute; the matrix carries yaw, tilt, scale.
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

// Flipbook effects (smoke, lantern flicker, splash, ash): unlit sprites; `uLit` dims them with the ambient light.
export const effectFrag = /* glsl */ `
  precision highp float;
  uniform sampler2D uAtlas;
  uniform float uLit;
  uniform vec3 uAmbient;
  uniform float uClipY, uReflectPass;
  varying vec2 vUv; varying vec3 vRight; varying vec3 vUp; varying vec3 vFacing; varying vec3 vW;
  void main() {
    if (vW.y < uClipY) discard;
    vec4 t = texture2D(uAtlas, vUv);
    if (t.a < 0.5) discard;
    vec3 col = t.rgb;
    if (uLit > 0.5) col *= min(vec3(1.0), uAmbient * 1.5 + 0.08);
    gl_FragColor = vec4(col, uReflectPass > 0.5 ? 1.0 : 0.0);
  }
`;

// ---------------------------------------------------------------- lantern light pools (emissive ground decals) + blob shadows
// A flat disc blended over the ground: RGB mixes toward the colour, destination alpha is preserved so the edge pass still
// sees solid geometry. Used for the warm lantern pools AND the hard flat shadows under billboards.
export const decalFrag = /* glsl */ `
  precision highp float;
  uniform vec3 uColor;
  uniform float uAlpha;
  void main() { gl_FragColor = vec4(uColor, uAlpha); }
`;
export const decalInstVert = /* glsl */ `
  void main() {
    mat4 m = modelMatrix;
    #ifdef USE_INSTANCING
      m = modelMatrix * instanceMatrix;
    #endif
    gl_Position = projectionMatrix * viewMatrix * m * vec4(position, 1.0);
  }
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

// ---------------------------------------------------------------- water
// Surface colour by DEPTH in three flat bands (SLATE shallow -> mid -> deep), a 1px BONE foam line where the water meets land
// (+ a broken second line), soft planar reflections (3 vertically-offset taps from the mirrored low-res pass, wobbled by a
// stepped 1px sine), BONE 1px ripple dashes on the stepped clock, and the same hard cast shadows as everything else.
export const waterVert = /* glsl */ `
  attribute float aDepth; attribute float aEdge; attribute float aRefl;
  varying vec3 vW; varying float vDepth; varying float vEdge; varying float vRefl;
  void main() {
    vDepth = aDepth; vEdge = aEdge; vRefl = aRefl;
    vec4 wp = modelMatrix * vec4(position, 1.0);
    vW = wp.xyz;
    gl_Position = projectionMatrix * viewMatrix * wp;
  }
`;
export const waterFrag = /* glsl */ `
  precision highp float;
  uniform sampler2D uReflect;
  uniform vec2 uRes;
  uniform float uReflectOn, uRipple;
  uniform vec3 uShallow, uMid, uDeep, uBone;
  ${LIGHTING}
  varying vec3 vW; varying float vDepth; varying float vEdge; varying float vRefl;
  float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
  void main() {
    float d = vDepth;
    vec3 base = d < 0.30 ? uShallow : (d < 0.65 ? uMid : uDeep);              // 3 flat depth bands
    vec2 suv = gl_FragCoord.xy / uRes;
    float wob = floor(sin(vW.x * 4.0 + vW.z * 3.0 + uTime * 2.2) * 1.4 + 0.5) / uRes.y;   // stepped 1px wobble
    vec4 r0 = texture2D(uReflect, suv + vec2(0.0, wob));
    vec4 r1 = texture2D(uReflect, suv + vec2(0.0, wob + 1.0 / uRes.y));
    vec4 r2 = texture2D(uReflect, suv + vec2(0.0, wob + 2.0 / uRes.y));
    float asum = r0.a + r1.a + r2.a;
    vec3 refl = (r0.rgb * r0.a + r1.rgb * r1.a + r2.rgb * r2.a) / max(asum, 0.001);
    vec3 col = mix(base, mix(refl, uMid, 0.25), uReflectOn * vRefl * 0.60 * (asum / 3.0));   // soft: partial strength
    if (shadowAt(vW, vec3(0.0, 1.0, 0.0)) > 0.5) col *= 0.72;                // flat cast-shadow band
    // foam where the water meets rock/land: ~1px line + a broken line one step inside (width follows zoom via fwidth)
    float fw = max(fwidth(vEdge), 1e-4);
    float line1 = step(1.0 - 1.1 * fw, vEdge);
    float line2 = step(1.0 - 3.6 * fw, vEdge) * (1.0 - step(1.0 - 2.5 * fw, vEdge)) * step(0.42, hash(floor(vW.xz * 5.0) + floor(uTime * 1.5)));
    col = mix(col, uBone, max(line1, line2));
    // BONE ripple dashes: 1px high, 4px long, screen-space, re-rolled on the stepped clock
    vec2 fc = floor(gl_FragCoord.xy);
    float cell = floor(fc.x / 8.0), lx = mod(fc.x, 8.0);
    float off = floor(hash(vec2(cell + 3.0, fc.y)) * 5.0);
    float dash = step(0.975, hash(vec2(cell, fc.y + floor(uTime * 1.2) * 5.0))) * step(off, lx) * step(lx, off + 3.0);
    col = mix(col, uBone, dash * uRipple * step(0.12, d));
    gl_FragColor = vec4(col, 1.0);
  }
`;

// ---------------------------------------------------------------- full-screen helpers
export const fsVert = /* glsl */ `
  varying vec2 vUv;
  void main() { vUv = uv; gl_Position = vec4(position.xy, 0.0, 1.0); }
`;

// ---------------------------------------------------------------- 3. edges: dark ink + LIGHT lines facing the sun
// A 3x3 depth kernel (slope-compensated second differences, so a tilted plane gives ~0 while silhouettes and creases spike).
// Silhouettes ink the FAR side pixel (1px, hugging the nearer solid). Creases (cliff tops, roof ridges, pillar corners) use
// non-maximum suppression to stay 1px; the surface normals either side of a crease are rebuilt from the depth buffer and,
// where the sharper-lit side faces the sun, the line is drawn LIGHT instead of ink. Billboards (alpha 0) never get edges.
export const outlineFrag = /* glsl */ `
  precision highp float;
  uniform sampler2D tColor, tDepth;
  uniform vec2  uTexel;
  uniform float uEnable, uNear, uFar, uJump, uCrease, uPix, uLightOn;
  uniform vec3  uInk, uLightEdge, uSunDir;
  uniform mat3  uViewToWorld;
  varying vec2 vUv;
  float D(vec2 o) { return texture2D(tDepth, vUv + o * uTexel).x * (uFar - uNear); }
  float A(vec2 o) { return texture2D(tColor, vUv + o * uTexel).a; }
  // view-space normal from forward differences of linear depth (ortho: pixel = uPix world units), rotated to world space
  vec3 nrm(vec2 o) {
    float d0 = D(o), dx = D(o + vec2(1.0, 0.0)), dy = D(o + vec2(0.0, 1.0));
    return normalize(uViewToWorld * normalize(vec3(uPix * (dx - d0), uPix * (dy - d0), uPix * uPix)));
  }
  void main() {
    vec4 c = texture2D(tColor, vUv);
    if (uEnable > 0.5) {
      float d0 = D(vec2(0.0));
      float dl = D(vec2(-1.0, 0.0)), dr = D(vec2(1.0, 0.0)), du = D(vec2(0.0, 1.0)), dd = D(vec2(0.0, -1.0));
      float dmin = min(min(dl, dr), min(du, dd));
      float dmax = max(max(abs(dl - d0), abs(dr - d0)), max(abs(du - d0), abs(dd - d0)));
      vec3 edge = uInk; bool ink = false;
      if (d0 - dmin > uJump && d0 < (uFar - uNear) * 0.999) {
        vec2 o = vec2(0.0); float best = d0;
        if (dl < best) { best = dl; o = vec2(-1.0, 0.0); }
        if (dr < best) { best = dr; o = vec2(1.0, 0.0); }
        if (du < best) { best = du; o = vec2(0.0, 1.0); }
        if (dd < best) { best = dd; o = vec2(0.0, -1.0); }
        ink = A(o) > 0.5;
      } else if (dmax < uJump && c.a > 0.5 && A(vec2(-1.0,0.0)) > 0.5 && A(vec2(1.0,0.0)) > 0.5 && A(vec2(0.0,1.0)) > 0.5 && A(vec2(0.0,-1.0)) > 0.5) {
        float lh  = abs(dl + dr - 2.0 * d0);
        float lv  = abs(du + dd - 2.0 * d0);
        float lhl = abs(D(vec2(-2.0, 0.0)) + d0 - 2.0 * dl), lhr = abs(D(vec2(2.0, 0.0)) + d0 - 2.0 * dr);
        float lvu = abs(D(vec2(0.0, 2.0)) + d0 - 2.0 * du),  lvd = abs(D(vec2(0.0, -2.0)) + d0 - 2.0 * dd);
        bool h = lh > uCrease && lh > lhl && lh >= lhr;
        bool v = lv > uCrease && lv > lvu && lv >= lvd;
        ink = h || v;
        if (ink && uLightOn > 0.5) {
          vec2 ax = h ? vec2(1.0, 0.0) : vec2(0.0, 1.0);
          float la = dot(nrm(-2.0 * ax), uSunDir), lb = dot(nrm(2.0 * ax), uSunDir);
          float hi = max(la, lb), lo = min(la, lb);
          if (hi > 0.45 && hi - lo > 0.2) edge = uLightEdge;                 // the edge faces the light: bright line
        }
      }
      if (ink) c.rgb = edge;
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
