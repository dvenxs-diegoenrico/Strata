// Toon look of the Biblia de arte v2: three bands of light, screentones only in shadow, ink lines.
// Runs on the small art-pixel image, so one fragment is one art pixel.
import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::{globals, lights, view},
    view_transformations::{depth_ndc_to_view_z, position_world_to_view},
    shadows::fetch_directional_shadow,
};
import bevy_pbr::prepass::utils::{prepass_depth, prepass_normal};

struct ToonLook {
    base: vec4<f32>,
    ink: vec4<f32>,
    half: vec4<f32>,
    shadow: vec4<f32>,
    // x: light above, y: shadow below, z: screentone period (art pixels), w: crease strength
    bands: vec4<f32>,
    // rgb: season tone, w: snow amount
    season: vec4<f32>,
    // rgb: snow color, w: 1 if this material can hold snow
    snow: vec4<f32>,
    // xy: one atlas cell, z: texels per world unit, w: pattern strength
    detail: vec4<f32>,
    // x: water glints on/off, y: strength of drifting cloud shade
    fx: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> look: ToonLook;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var atlas: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var atlas_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var water_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var water_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var cloud_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var cloud_sampler: sampler;

// Stable noise per texel of the ground, so snow and dither stick to the world, not the screen.
fn texel_noise(texel: vec2<f32>) -> f32 {
    return fract(sin(dot(texel, vec2(12.9898, 78.233))) * 43758.5453);
}

// How much brighter or darker this ground texel is than its sprite's average (1 = average).
// `origin` is the sprite's cell, `inverse` 1 / its average brightness. `near` fades it to 1 when a
// texel is smaller than a pixel, so far ground stays calm instead of turning to noise.
fn ground_detail(world: vec3<f32>, origin: vec2<f32>, inverse: f32, near: f32) -> f32 {
    let local = clamp(fract(world.xz), vec2(0.5 / look.detail.z), vec2(1.0 - 0.5 / look.detail.z));
    let texel = textureSampleLevel(atlas, atlas_sampler, origin + local * look.detail.xy, 0.0).rgb;
    let luma = dot(texel, vec3(0.2126, 0.7152, 0.0722)) * inverse;
    return mix(1.0, luma, near * look.detail.w);
}

// Sun glints on moving water: two copies of the HD water normal map drift past each other and a
// texel lights up where its tilted normal faces the half vector between the sun and the eye.
// 1 on a glint, 0 elsewhere (a hard step, so a glint is a whole art pixel, like the rest).
fn water_glint(world: vec3<f32>, to_light: vec3<f32>) -> f32 {
    let t = globals.time;
    let a = textureSampleLevel(water_map, water_sampler, world.xz * 0.22 + vec2(t * 0.020, t * 0.011), 0.0).xyz * 2.0 - 1.0;
    let b = textureSampleLevel(water_map, water_sampler, world.xz * 0.40 + vec2(-t * 0.013, t * 0.024), 0.0).xyz * 2.0 - 1.0;
    let n = normalize(vec3(a.xy + b.xy * 0.6, a.z * b.z));
    // Tangent space (x right, y along the ground, z out) to the world (x, up, z).
    let tilted = normalize(vec3(n.x * 1.6, n.z, n.y * 1.6));
    let to_view = normalize(view.world_position - world);
    let half_vector = normalize(to_light + to_view);
    return select(0.0, 1.0, pow(max(dot(tilted, half_vector), 0.0), 48.0) > 0.5);
}

// Shade of the clouds over this ground point: 1 in the sun, `dim` under a cloud, in two steps.
fn cloud_shade(world: vec3<f32>) -> f32 {
    let t = globals.time;
    let mask = textureSampleLevel(cloud_map, cloud_sampler, world.xz * 0.012 + vec2(t * 0.004, t * 0.0015), 0.0).r;
    return select(1.0, 0.8, mask < 0.72);
}

fn neighbour(frag: vec4<f32>, step: vec2<f32>) -> vec4<f32> {
    let size = view.viewport.zw;
    let xy = clamp(frag.xy + step, vec2(0.5), size - vec2(0.5));
    return vec4(xy, frag.z, frag.w);
}

// 0 where nothing happens, 1 on a silhouette (this pixel is in front of a far neighbour),
// look.bands.w on a crease (the surface folds sharply).
fn ink_line(frag: vec4<f32>, normal: vec3<f32>) -> f32 {
    let here = -depth_ndc_to_view_z(prepass_depth(frag, 0u));
    var line = 0.0;
    let steps = array<vec2<f32>, 4>(vec2(1.0, 0.0), vec2(-1.0, 0.0), vec2(0.0, 1.0), vec2(0.0, -1.0));
    for (var i = 0u; i < 4u; i++) {
        let other = neighbour(frag, steps[i]);
        let there = -depth_ndc_to_view_z(prepass_depth(other, 0u));
        // Farther neighbour by more than about a percent of the distance: an outline.
        if there - here > 0.15 + here * 0.012 {
            line = 1.0;
        }
        // A sharp fold: draw it on the side that faces up, so terrace edges get a line on top
        // like a pen stroke, and the line stays one art pixel wide.
        let other_normal = prepass_normal(other, 0u);
        if dot(normal, other_normal) < 0.55 && normal.y > other_normal.y {
            line = max(line, look.bands.w);
        }
    }
    return line;
}

// Diagonal lines one art pixel wide, every `period` pixels, fixed to the screen like printed tone.
fn screentone(frag: vec4<f32>) -> f32 {
    let period = max(u32(look.bands.z), 2u);
    let p = vec2<u32>(frag.xy);
    return select(0.0, 1.0, (p.x + p.y) % period == 0u);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    var base = look.base;
    @if(VERTEX_COLORS) {
        base = base * in.color;
    }
    let normal = normalize(in.world_normal);
    // Texels of ground per screen pixel; derivatives are taken here, outside any branch.
    let units = in.world_position.xz * look.detail.z;
    let footprint = max(length(dpdx(units)), length(dpdy(units)));
    let near = 1.0 - smoothstep(1.4, 2.6, footprint);

    // Ground: the palette color carries height and biome, the pixel art adds its pattern.
    // `uv_b.y` is 0 on cliffs, 1 on ground that can hold snow, 2 on ground that never does.
    var can_snow = look.snow.w * select(0.0, 1.0, normal.y > 0.6);
    var on_water = false;
    @if(VERTEX_UVS_A && VERTEX_UVS_B) {
        let kind = in.uv_b.y;
        on_water = kind > 2.5 && normal.y > 0.6;
        if kind > 0.5 {
            base = vec4(base.rgb * ground_detail(in.world_position.xyz, in.uv, in.uv_b.x, near), base.a);
        }
        can_snow = can_snow * select(0.0, 1.0, kind > 0.5 && kind < 1.5);
    }
    base = vec4(base.rgb * look.season.rgb, base.a);

    // Snow in winter: patchy on low ground, thick on the heights, in whole texels of the ground.
    if look.season.w > 0.0 && can_snow > 0.0 {
        let cover = look.season.w * (0.38 + 0.5 * smoothstep(0.8, 2.0, in.world_position.y));
        let texel = floor(in.world_position.xz * look.detail.z);
        if texel_noise(texel) < cover {
            base = vec4(look.snow.rgb, base.a);
        }
    }

    if look.fx.y > 0.0 {
        base = vec4(base.rgb * mix(1.0, cloud_shade(in.world_position.xyz), look.fx.y), base.a);
    }

    var lit = 1.0;
    var glint = 0.0;
    if lights.n_directional_lights > 0u {
        let to_light = lights.directional_lights[0].direction_to_light;
        if look.fx.x > 0.5 && on_water && near > 0.5 {
            glint = water_glint(in.world_position.xyz, to_light);
        }
        let view_z = position_world_to_view(in.world_position.xyz).z;
        let shadow = fetch_directional_shadow(0u, in.world_position, normal, view_z, in.position.xy);
        lit = max(dot(normal, to_light), 0.0) * shadow;
    }

    var color = base.rgb;
    if lit < look.bands.y {
        color = base.rgb * look.shadow.rgb;
        color = mix(color, look.ink.rgb, screentone(in.position) * 0.55);
    } else if lit < look.bands.x {
        color = base.rgb * look.half.rgb;
    }

    // Glints only on lit water; they take the foam color of the palette.
    if glint > 0.0 && lit >= look.bands.y {
        color = look.snow.rgb;
    }

    color = mix(color, look.ink.rgb, ink_line(in.position, normal));
    return vec4(color, 1.0);
}
