// t1: cast shadows (Art Bible §05: "one dominant light direction; consistent cast shadows across terrain, buildings,
// people, props").
//
// One orthographic depth map rendered from the sun (or the moon at night) over the whole island. Every receiving
// shader (solid, props, sprites) compares against it in LIGHTING.sunVis(): a shadowed fragment loses the sun term and
// falls into the cel SHADOW band, so shadows are hard-edged and use the same 3-step ramp as form shading.
//
// * The sun camera is fixed per time of day (it never follows the view camera), so shadows do not swim while the view
//   pans, orbits or follows a walker. Moving sprites re-render into it every frame and snap to its texel grid.
// * Upright cards (props, villagers, boats, gulls, smoke) turn to FACE THE SUN in this pass, so they cast their sprite
//   silhouette; transparent texels are discarded. They receive as a whole from the ground under their feet.
// * Lantern decals never cast.
import * as THREE from 'three';
import { solidVert, emissiveVert, depthPlainFrag, depthSolidFrag, depthPropVert, depthCardFrag, spriteVert } from './shaders.js';

export const SHADOW_SIZE = 2048;          // ~37 shadow texels per tile over the 40x30 island: crisper than the 24px art
const DIST = 100;

export class SunShadow {
  constructor({ layout, atlasTex, animUniform, layer, lighting }) {
    const [W, H] = layout.size;
    this.center = new THREE.Vector3(W / 2, 1.5, H / 2);
    const r = Math.hypot(W, H) / 2 + 3;
    this.cam = new THREE.OrthographicCamera(-r, r, r, -r, 1, DIST * 2 + 20);
    this.target = new THREE.WebGLRenderTarget(SHADOW_SIZE, SHADOW_SIZE, {
      minFilter: THREE.NearestFilter, magFilter: THREE.NearestFilter, generateMipmaps: false, depthBuffer: true });
    this.target.depthTexture = new THREE.DepthTexture(SHADOW_SIZE, SHADOW_SIZE);
    this.target.depthTexture.minFilter = this.target.depthTexture.magFilter = THREE.NearestFilter;
    this.sunRight = new THREE.Vector3(1, 0, 0);
    const atlas = { value: atlasTex };
    this.mats = {
      plain: new THREE.ShaderMaterial({ vertexShader: emissiveVert, fragmentShader: depthPlainFrag, side: THREE.DoubleSide }),
      solid: new THREE.ShaderMaterial({ vertexShader: solidVert, fragmentShader: depthSolidFrag, side: THREE.DoubleSide,
        uniforms: { uAtlas: atlas, ...animUniform } }),
      prop: new THREE.ShaderMaterial({ vertexShader: depthPropVert, fragmentShader: depthCardFrag, side: THREE.DoubleSide,
        uniforms: { uAtlas: atlas, uSunRight: { value: this.sunRight } } }),
      // the moving-sprite layer: same vertex shader as the main pass, fed a sun-facing basis and the shadow-map size
      sprite: new THREE.ShaderMaterial({ vertexShader: spriteVert, fragmentShader: depthCardFrag, side: THREE.DoubleSide,
        uniforms: { uAtlas: atlas, uRight: { value: this.sunRight }, uUp: { value: new THREE.Vector3(0, 1, 0) },
          uStretch: { value: 1 }, uTime: layer.uniforms.uTime, uRes: { value: new THREE.Vector2(SHADOW_SIZE, SHADOW_SIZE) } } }),
    };
    // receiver uniforms live in the shared `lighting` object (declared in main.js before any material spreads it)
    if (!lighting.uShadowMap) throw new Error('declare the shadow uniforms in `lighting` before creating materials');
    lighting.uShadowMap.value = this.target.depthTexture;
    this.lighting = lighting;
    this.enabled = true;
  }

  /** aim the sun camera; `dir` points TOWARD the light */
  aim(dir) {
    const d = dir.clone().normalize();
    if (d.y < 0.05) d.y = 0.05;                          // never graze: keeps the map finite at the horizon
    this.cam.position.copy(this.center).addScaledVector(d.normalize(), DIST);
    this.cam.up.set(0, 1, 0);
    if (Math.abs(d.y) > 0.999) this.cam.up.set(0, 0, -1);
    this.cam.lookAt(this.center);
    this.cam.updateMatrixWorld(); this.cam.updateProjectionMatrix();
    // cards face the sun: their right axis is horizontal and perpendicular to the sun's azimuth
    this.sunRight.set(d.z, 0, -d.x);
    if (this.sunRight.lengthSq() < 1e-6) this.sunRight.set(1, 0, 0);
    this.sunRight.normalize();
    this.lighting.uSunVP.value.multiplyMatrices(this.cam.projectionMatrix, this.cam.matrixWorldInverse);
  }

  render(renderer, scene) {
    this.lighting.uShadowOn.value = this.enabled ? 1 : 0;
    if (!this.enabled) return;
    const swapped = [];
    scene.traverse((o) => {
      if (!o.isMesh) return;
      const kind = o.userData.shadow ?? (o.material.blending === THREE.CustomBlending ? 'none' : 'plain');
      swapped.push([o, o.material, o.visible]);
      if (kind === 'none') o.visible = false;
      else o.material = this.mats[kind];
    });
    renderer.setRenderTarget(this.target);
    renderer.setClearColor(0xffffff, 1); renderer.clear();
    renderer.render(scene, this.cam);
    for (const [o, m, v] of swapped) { o.material = m; o.visible = v; }
  }
}
