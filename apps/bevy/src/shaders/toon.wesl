// Toon look of the Biblia de arte v2: three bands of light, screentones only in shadow, ink lines.
// Runs on the small art-pixel image, so one fragment is one art pixel.
import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::{globals, lights, view},
    view_transformations::{depth_ndc_to_view_z, position_world_to_view},
    shadows::fetch_directional_shadow,
};
@if(DEPTH_PREPASS) import bevy_pbr::prepass::utils::prepass_depth;
@if(NORMAL_PREPASS) import bevy_pbr::prepass::utils::prepass_normal;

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
    // x: water glints on/off, y: strength of drifting cloud shade, z: volumetric fog,
    // w: finishes (grain, highlights, clear coat, light through leaves and skin, rims, penumbra)
    fx: vec4<f32>,
    // x: ambient occlusion, y: its reach in world units, z: caustics, w: 1 on the water (mirror)
    surface: vec4<f32>,
    // xyz: a lamp that warms what is near after dark, w: its reach (0 none)
    lamp: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> look: ToonLook;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var atlas: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var atlas_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var water_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var water_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var cloud_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var cloud_sampler: sampler;
// rg: normal map, b: roughness map, a: height, all grown from noise (`surface.rs`).
@group(constants::MATERIAL_BIND_GROUP) @binding(7) var grain_map: texture_2d<f32>;
// The world flipped through the plane of the sea (`mirror.rs`), pixel for pixel.
@group(constants::MATERIAL_BIND_GROUP) @binding(8) var reflection_map: texture_2d<f32>;

// How each finish of `surface.rs` takes the light, in its order.
// x: roughness, y: clear coat, z: light through it, w: metal.
const MATTE: u32 = 0u;
const METAL: u32 = 3u;
const GLASS: u32 = 4u;
const LEAF: u32 = 5u;
const SKIN: u32 = 6u;
const CLOTH: u32 = 7u;
const FIRE: u32 = 10u;
// Smoke and wings: only a hint of an outline (`surface::AIRY`).
const AIRY: u32 = 11u;
fn finish(id: u32) -> vec4<f32> {
    switch id {
        case 1u: { return vec4(0.70, 0.0, 0.0, 0.0); }  // stone
        case 2u: { return vec4(0.62, 0.0, 0.0, 0.0); }  // wood
        case 3u: { return vec4(0.28, 0.0, 0.0, 1.0); }  // metal
        case 4u: { return vec4(0.12, 1.0, 0.0, 0.0); }  // glass
        case 5u: { return vec4(0.88, 0.0, 0.8, 0.0); }  // leaf
        case 6u: { return vec4(0.50, 0.0, 0.7, 0.0); }  // skin
        case 7u: { return vec4(0.95, 0.0, 0.2, 0.0); }  // cloth
        case 8u: { return vec4(0.55, 0.45, 0.0, 0.0); } // glazed tile
        case 9u: { return vec4(0.10, 1.0, 0.0, 0.0); }  // water
        default: { return vec4(0.90, 0.0, 0.0, 0.0); }
    }
}

// The one wind of the island (`wind.rs`, which a test holds to these): where it blows to, how
// fast a gust crosses the land and how fast its swell turns.
const WIND: vec2<f32> = vec2(0.924, 0.382);
const WIND_SPEED: f32 = 0.85;
const WIND_SWELL: f32 = 1.6;

// The clock of all that moves here. Everything in the game is drawn twelve times a second and
// held (`kit/motion.rs`): water, grass and fog keep the same time as people and trees.
const PER_SECOND: f32 = 12.0;
fn beat() -> f32 {
    return floor(globals.time * PER_SECOND) / PER_SECOND;
}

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
    let to_view = normalize(view.world_position - world);
    let half_vector = normalize(to_light + to_view);
    return select(0.0, 1.0, pow(max(dot(water_normal(world), half_vector), 0.0), 420.0) > 0.5);
}

// Shade of the clouds over this ground point: 1 in the sun, `dim` under a cloud, in two steps.
fn cloud_shade(world: vec3<f32>) -> f32 {
    let t = beat();
    let mask = textureSampleLevel(cloud_map, cloud_sampler, world.xz * 0.012 - WIND * t * 0.0045, 0.0).r;
    return select(1.0, 0.8, mask < 0.72);
}

// The surface map laid on a point from the three sides, by how much the surface faces each.
// xyz: the normal tilted by the normal map; w: the roughness map.
fn grained(world: vec3<f32>, normal: vec3<f32>, scale: f32, amount: f32) -> vec4<f32> {
    let side = pow(abs(normal), vec3(4.0));
    let w = side / (side.x + side.y + side.z);
    let x = textureSampleLevel(grain_map, water_sampler, world.zy * scale, 0.0);
    let y = textureSampleLevel(grain_map, water_sampler, world.xz * scale, 0.0);
    let z = textureSampleLevel(grain_map, water_sampler, world.xy * scale, 0.0);
    let tx = x.xy * 2.0 - 1.0;
    let ty = y.xy * 2.0 - 1.0;
    let tz = z.xy * 2.0 - 1.0;
    let tilt = vec3(0.0, tx.y, tx.x) * w.x + vec3(ty.x, 0.0, ty.y) * w.y + vec3(tz.x, tz.y, 0.0) * w.z;
    return vec4(normalize(normal + tilt * amount), dot(vec3(x.z, y.z, z.z), w));
}

// Procedural noise in space, 0 to 1: a hash at whole points, eased between them.
fn hash3(p: vec3<i32>) -> f32 {
    var h = ((bitcast<u32>(p.x) * 0x9E3779B1u) ^ (bitcast<u32>(p.y) * 0x85EBCA77u)) ^ (bitcast<u32>(p.z) * 0xC2B2AE3Du);
    h = (h ^ (h >> 15u)) * 0x2C1B3C6Du;
    h = (h ^ (h >> 12u)) * 0x297A2D39u;
    return f32((h ^ (h >> 15u)) & 0xFFFFu) / 65535.0;
}
fn noise3(p: vec3<f32>) -> f32 {
    let i = vec3<i32>(floor(p));
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(hash3(i), hash3(i + vec3(1, 0, 0)), u.x);
    let b = mix(hash3(i + vec3(0, 1, 0)), hash3(i + vec3(1, 1, 0)), u.x);
    let c = mix(hash3(i + vec3(0, 0, 1)), hash3(i + vec3(1, 0, 1)), u.x);
    let d = mix(hash3(i + vec3(0, 1, 1)), hash3(i + vec3(1, 1, 1)), u.x);
    return mix(mix(a, b, u.y), mix(c, d, u.y), u.z);
}
fn fbm(p: vec3<f32>) -> f32 {
    return noise3(p) * 0.6 + noise3(p * 2.3 + 7.1) * 0.28 + noise3(p * 5.1 + 3.7) * 0.12;
}

// The moving water's normal: two copies of the normal map drifting past each other.
fn water_normal(world: vec3<f32>) -> vec3<f32> {
    let t = beat();
    let a = textureSampleLevel(water_map, water_sampler, world.xz * 0.22 - WIND * t * 0.023, 0.0).xyz * 2.0 - 1.0;
    let b = textureSampleLevel(water_map, water_sampler, world.xz * 0.40 - vec2(WIND.x + WIND.y, WIND.y - WIND.x) * t * 0.019, 0.0).xyz * 2.0 - 1.0;
    let n = a.xy + b.xy * 0.6;
    return normalize(vec3(n.x, 1.6, n.y));
}

// Caustics: the net of light that ripples throw on a shallow bed. Two drifting sheets of noise
// are folded where they cross their middle; the light gathers where both folds meet.
fn caustics(world: vec3<f32>) -> f32 {
    let t = beat() * 0.35;
    let p = vec3(world.xz * 5.0, t);
    let warp = vec3(noise3(p * 0.6 + 11.0), noise3(p * 0.6 + 29.0), 0.0) * 1.4;
    let a = 1.0 - abs(noise3(p + warp) * 2.0 - 1.0);
    let b = 1.0 - abs(noise3(p * 1.3 - warp + 5.0) * 2.0 - 1.0);
    return smoothstep(0.80, 0.97, min(a, b) * 0.35 + max(a, b) * 0.65);
}

// Whether this is the world drawn for the sea's mirror (`mirror.rs`), whose eye is under the
// water. A reflection is broken by ripples and seen through the water's own blue, so it goes
// without what would not be told in it: cast shadows, banks of fog and the grain of things.
fn in_mirror() -> bool {
    return view.world_position.y < 0.0;
}

// The sun's shadow with a soft edge: the shadow map asked at the point and round it, across the
// light. The half tone of the look takes the penumbra.
// `pixel` is the size of an art pixel there: an edge finer than that is not seen soft.
const PENUMBRA: f32 = 0.03;
fn soft_shadow(world: vec4<f32>, normal: vec3<f32>, to_light: vec3<f32>, view_z: f32, frag: vec2<f32>, pixel: f32) -> f32 {
    // The mirror's sun throws no shadows (`sun.rs`): it has no map to ask.
    if in_mirror() {
        return 1.0;
    }
    let middle = fetch_directional_shadow(0u, world, normal, view_z, frag);
    if look.fx.w <= 0.0 || pixel > PENUMBRA {
        return middle;
    }
    let side = normalize(cross(to_light, vec3(0.0, 1.0, 0.0)));
    let up = cross(side, to_light);
    let reach = PENUMBRA;
    var sum = middle * 2.0;
    sum += fetch_directional_shadow(0u, vec4(world.xyz + side * reach, 1.0), normal, view_z, frag);
    sum += fetch_directional_shadow(0u, vec4(world.xyz - side * reach, 1.0), normal, view_z, frag);
    sum += fetch_directional_shadow(0u, vec4(world.xyz + up * reach, 1.0), normal, view_z, frag);
    sum += fetch_directional_shadow(0u, vec4(world.xyz - up * reach, 1.0), normal, view_z, frag);
    return sum / 6.0;
}

// Fog that lies on the land and the water, marched from where the eye enters it to the surface:
// noise gives it banks that drift, and the shadow map gives it shafts of sun and of shade.
// rgb: the light it sends to the eye, a: how much of what is behind it still shows.
const FOG_TOP: f32 = 0.9;
const FOG_STEPS: i32 = 6;
fn fog(world: vec3<f32>, frag: vec2<f32>) -> vec4<f32> {
    let eye = view.world_position;
    let along = world - eye;
    let far = length(along);
    let dir = along / max(far, 1e-4);
    // Where the ray comes into the layer; the mirror looks at it from below, folded back.
    let start = clamp((far - (FOG_TOP - abs(world.y)) / max(abs(dir.y), 0.05)), 0.0, far);
    // Looking along the ground the layer has no end: only its nearest stretch is marched, and
    // the haze of distance does the rest.
    let first = max(start, far - 4.0);
    let stride = (far - first) / f32(FOG_STEPS);
    // Each pixel starts at its own part of a step, so steps do not show as sheets.
    let p = vec2<u32>(frag);
    let offset = f32(((p.x & 1u) * 2u + (p.y & 1u) * 3u) % 4u) * 0.25 + 0.125;
    var clear = 1.0;
    var light = vec3(0.0);
    let shade = vec3(0.34, 0.45, 0.58) * lights.ambient_color.rgb;
    let sun = mix(shade, vec3(1.0, 0.95, 0.86) * lights.directional_lights[0].color.rgb, clamp(lights.ambient_color.a, 0.0, 1.0));
    // Over the open sea the air is clearer: the deep keeps its blue.
    let thick = look.fx.z * (1.0 + 0.6 * look.season.w) * select(1.0, 0.45, look.surface.w > 0.0 && world.y < 0.01);
    for (var i = 0; i < FOG_STEPS; i++) {
        let at = eye + dir * (first + (f32(i) + offset) * stride);
        let low = exp(-abs(at.y) * 3.2);
        let bank = smoothstep(0.42, 0.78, fbm(vec3(at.x, at.y * 3.4, at.z) * 0.35 - vec3(WIND.x, 0.0, WIND.y) * beat() * 0.06));
        let density = thick * low * bank;
        // Between banks the air is clear, and there is no light in it to ask about.
        if density * stride < 0.0005 {
            continue;
        }
        let kept = exp(-density * stride);
        let z = position_world_to_view(at).z;
        let lit = fetch_directional_shadow(0u, vec4(at, 1.0), vec3(0.0, 1.0, 0.0), z, frag);
        light += clear * (1.0 - kept) * mix(shade, sun, lit);
        clear *= kept;
    }
    return vec4(light, clear);
}

// Ambient occlusion: how much of the open air over this pixel is taken by what stands near it,
// from the depth of the pixels round it. In four steps, like the rest of the tones.
@if(DEPTH_PREPASS)
fn occlusion(frag: vec4<f32>, normal: vec3<f32>) -> f32 {
    let size = view.viewport.zw;
    let lens = vec2(view.clip_from_view[0][0], view.clip_from_view[1][1]);
    let depth = -depth_ndc_to_view_z(prepass_depth(frag, 0u));
    let ndc = vec2(frag.x / size.x * 2.0 - 1.0, 1.0 - frag.y / size.y * 2.0);
    let here = vec3(ndc * depth / lens, -depth);
    let n = normalize((view.view_from_world * vec4(normal, 0.0)).xyz);
    let reach = look.surface.y;
    let pixels = clamp(reach * lens.y * size.y * 0.5 / depth, 1.5, 24.0);
    var taken = 0.0;
    for (var i = 0; i < 12; i++) {
        let angle = f32(i) * 2.39996323;
        let step = vec2(cos(angle), sin(angle)) * pixels * sqrt((f32(i) + 0.6) / 12.0);
        let other = neighbour(frag, round(step));
        let d = min(-depth_ndc_to_view_z(prepass_depth(other, 0u)), 2000.0);
        let at = vec2(other.x / size.x * 2.0 - 1.0, 1.0 - other.y / size.y * 2.0);
        let to = vec3(at * d / lens, -d) - here;
        let away = length(to);
        // Only what is near counts: a roof far in front of the ground does not darken it.
        taken += max(dot(n, to) / max(away, 1e-4) - 0.12, 0.0) * (1.0 - smoothstep(reach, reach * 2.0, away));
    }
    return round(clamp(1.0 - taken / 12.0 * 1.9, 0.0, 1.0) * 6.0) / 6.0;
}

fn neighbour(frag: vec4<f32>, step: vec2<f32>) -> vec4<f32> {
    let size = view.viewport.zw;
    let xy = clamp(frag.xy + step, vec2(0.5), size - vec2(0.5));
    return vec4(xy, frag.z, frag.w);
}

// How much of a step in depth is only the surface running away from the eye: such a surface comes
// from as far on the other side. Without it water and plains seen level would be all ink.
@if(DEPTH_PREPASS)
fn running(frag: vec4<f32>, step: vec2<f32>, here: f32) -> f32 {
    let before = -depth_ndc_to_view_z(prepass_depth(neighbour(frag, -step), 0u));
    return max(here - before, 0.0) * 3.0;
}

// How far from this pixel, in pixels, the thing it belongs to ends in one direction; 4 is far enough.
@if(DEPTH_PREPASS)
fn end_of(frag: vec4<f32>, step: vec2<f32>, here: f32, edge: f32) -> f32 {
    for (var n = 1.0; n < 4.0; n += 1.0) {
        if -depth_ndc_to_view_z(prepass_depth(neighbour(frag, step * n), 0u)) - here > edge {
            return n;
        }
    }
    return 4.0;
}

// How hard the pen presses on an outline: full on a form, lightly on what is hardly wider than
// the line itself. A tool's handle, a reed or a lamp post inked on both sides would be all ink,
// so the pen lifts and its own color is seen, whatever the model and however far the eye.
@if(DEPTH_PREPASS)
fn press(frag: vec4<f32>, here: f32, edge: f32) -> f32 {
    let across = end_of(frag, vec2(1.0, 0.0), here, edge) + end_of(frag, vec2(-1.0, 0.0), here, edge);
    let along = end_of(frag, vec2(0.0, 1.0), here, edge) + end_of(frag, vec2(0.0, -1.0), here, edge);
    // One less than the sum is the width: 1 for a single pixel.
    return mix(0.2, 1.0, smoothstep(1.0, 5.0, min(across, along) - 1.0));
}

// The inker's line. 0 where nothing happens, 1 on a silhouette (this pixel is in front of a far
// neighbour), look.bands.w on a crease (the surface folds sharply). `away` is the screen
// direction that points away from the light: on that side the outline is two pixels heavy, as a
// brush leans into the shadow side of a form, and on the lit side it stays one pixel fine.
@if(DEPTH_PREPASS && NORMAL_PREPASS)
fn ink_line(frag: vec4<f32>, normal: vec3<f32>, away: vec2<f32>) -> f32 {
    let here = -depth_ndc_to_view_z(prepass_depth(frag, 0u));
    let edge = 0.15 + here * 0.012;
    var line = 0.0;
    let steps = array<vec2<f32>, 4>(vec2(1.0, 0.0), vec2(-1.0, 0.0), vec2(0.0, 1.0), vec2(0.0, -1.0));
    for (var i = 0u; i < 4u; i++) {
        let other = neighbour(frag, steps[i]);
        let there = -depth_ndc_to_view_z(prepass_depth(other, 0u));
        // Farther neighbour by more than about a percent of the distance: an outline.
        if there - here > edge + running(frag, steps[i], here) {
            line = 1.0;
        }
        // A sharp fold: draw it on the side that faces up, so terrace edges get a line on top
        // like a pen stroke, and the line stays one art pixel wide.
        let other_normal = prepass_normal(other, 0u);
        if dot(normal, other_normal) < 0.55 && normal.y > other_normal.y {
            line = max(line, look.bands.w);
        }
    }
    // The heavy side: one pixel further in, where the form turns from the light.
    if away.x != 0.0 || away.y != 0.0 {
        let far = neighbour(frag, away * 2.0);
        let beyond = -depth_ndc_to_view_z(prepass_depth(far, 0u));
        if beyond - here > edge + running(frag, away * 2.0, here) {
            line = 1.0;
        }
    }
    if line == 1.0 {
        line = press(frag, here, edge);
    }
    return line;
}

// Diagonal lines one art pixel wide, every `period` pixels, fixed to the screen like printed tone.
fn screentone(frag: vec4<f32>, period: u32) -> f32 {
    let p = vec2<u32>(frag.xy);
    return select(0.0, 1.0, (p.x + p.y) % max(period, 2u) == 0u);
}

// The same lines the other way, to cross the first set where the shade is deepest.
fn crosstone(frag: vec4<f32>, period: u32) -> f32 {
    let p = vec2<u32>(frag.xy);
    let n = max(period, 2u);
    return select(0.0, 1.0, (p.x + n * 4096u - p.y) % n == 0u);
}

// The wind over open land, seen in what grows on it: gusts that cross the grass and the crops as
// paler bands and close behind them. 1 on a gust, 0 between them, in two steps like the clouds.
fn gust(world: vec3<f32>) -> f32 {
    let t = beat();
    let along = dot(world.xz, WIND) - t * WIND_SPEED;
    let across = world.z * WIND.x - world.x * WIND.y;
    // The swell that bends the woods, broken up from one place to the next.
    let swell = 0.5 - 0.5 * sin(along * WIND_SWELL / WIND_SPEED);
    let front = mix(noise3(vec3(along * 1.5, across * 0.38, t * 0.06)), swell, 0.35);
    // Blades bend one by one: the edge of a gust is broken into texels.
    let blades = texel_noise(floor(world.xz * look.detail.z)) * 0.10;
    return 0.5 * (step(0.60, front + blades) + step(0.72, front + blades));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // The mirror of the sea (`mirror.rs`) looks from under the water and sees only what is above.
    if in_mirror() && in.world_position.y < 0.0 {
        discard;
    }
    var base = look.base;
    @if(VERTEX_COLORS) {
        base = base * in.color;
    }
    let normal = normalize(in.world_normal);
    // Texels of ground per screen pixel; derivatives are taken here, outside any branch.
    let units = in.world_position.xz * look.detail.z;
    let footprint = max(length(dpdx(units)), length(dpdy(units)));
    let near = 1.0 - smoothstep(1.4, 2.6, footprint);
    let pixel = footprint / look.detail.z;

    // Ground: the palette color carries height and biome, the pixel art adds its pattern.
    // `uv_b.y` is 0 on cliffs, 1 on ground that can hold snow, 1.25 on ploughed land,
    // where it lies in the furrows, 1.4 on trodden ground, where little is left, 2 on ground that never does.
    var can_snow = look.snow.w * select(0.0, 1.0, normal.y > 0.35);
    var on_water = false;
    var furrow = 0.0;
    @if(VERTEX_UVS_A && VERTEX_UVS_B) {
        let kind = in.uv_b.y;
        on_water = kind > 2.5 && normal.y > 0.6;
        if kind > 0.5 {
            let detail = ground_detail(in.world_position.xyz, in.uv, in.uv_b.x, near);
            base = vec4(base.rgb * detail, base.a);
            // How deep in a furrow this is: the dark lines of the field's drawing.
            if kind > 1.1 && kind < 1.3 {
                furrow = clamp(1.0 - detail, -0.25, 0.25) * 1.4 - 0.10;
            } else if kind > 1.3 && kind < 1.5 {
                furrow = -0.22;
            }
        }
        can_snow = can_snow * select(0.0, 1.0, kind > 0.5 && kind < 1.5 && normal.y > 0.6);
    }
    base = vec4(base.rgb * look.season.rgb, base.a);
    let world = in.world_position.xyz;

    // The wind in the grass, where a pixel is fine enough to follow it and no snow lies.
    @if(VERTEX_UVS_A && VERTEX_UVS_B) {
        let green = base.g > base.b * 1.25 && base.g > base.r * 0.72;
        if near > 0.0 && green && normal.y > 0.8 && !on_water && in.uv_b.y > 0.5 && look.season.w <= 0.0 && !in_mirror() {
            base = vec4(base.rgb * (1.0 + 0.20 * gust(world) * near), base.a);
        }
    }

    // What it is made of. Ground from the relief is earth, whatever color it is painted.
    var made = MATTE;
    var is_ground = false;
    @if(VERTEX_COLORS) {
        made = u32(round((1.0 - in.color.a) * 16.0));
    }
    @if(VERTEX_UVS_A && VERTEX_UVS_B) {
        is_ground = true;
        made = select(MATTE, 9u, on_water);
    }
    let sea = look.surface.w > 0.0;
    on_water = on_water || sea;
    var matter = finish(made);
    if on_water {
        matter = finish(9u);
    }
    // The grain of rough things, from the normal map, where a pixel is fine enough to hold it.
    var fine = normal;
    if look.fx.w > 0.0 && near > 0.0 && !in_mirror() && !on_water && made != GLASS && made != SKIN && made != CLOTH && made != LEAF {
        let grain = grained(world, normal, select(2.2, 0.7, is_ground), select(0.42, 0.30, is_ground) * near);
        fine = grain.xyz;
        matter.x = clamp(matter.x * mix(1.0, 0.55 + 0.9 * grain.w, near), 0.05, 1.0);
    }

    // Snow in winter: it lies in drifts, with bare ground left between them on the low land and
    // hardly any on the heights. Whole texels of the ground, so its edge is drawn like the rest.
    // It never settles on fire, smoke, skin, glass or water.
    let bare = made == FIRE || made == AIRY || made == SKIN || made == GLASS || made == 9u;
    if look.season.w > 0.0 && can_snow > 0.0 && !bare {
        let texel = floor(in.world_position.xz * look.detail.z);
        let spot = (texel + 0.5) / look.detail.z;
        // On a roof or a bough it lies thicker than on the warm ground.
        let low = select(0.80, 0.60, is_ground);
        // Much of it slides off a steep roof.
        let slid = 0.32 * smoothstep(0.75, 0.40, normal.y);
        let cover = look.season.w * mix(low, 1.0, smoothstep(0.7, 1.8, in.world_position.y)) - slid;
        // From far away the crumbs at the edge are smaller than a pixel: there it is only drift.
        let crumbs = (texel_noise(texel) - 0.5) * 0.07 * near;
        let depth = cover - fbm(vec3(spot.x, 3.0, spot.y) * select(6.0, 0.85, is_ground)) + crumbs + furrow;
        if depth > 0.0 {
            // Thin at the edge, where the cold ground shows through it.
            let thin = 1.0 - smoothstep(0.0, 0.07, depth);
            base = vec4(mix(look.snow.rgb, look.snow.rgb * vec3(0.80, 0.87, 0.95), step(0.5, thin)), base.a);
        }
    }

    if look.fx.y > 0.0 {
        base = vec4(base.rgb * mix(1.0, cloud_shade(in.world_position.xyz), look.fx.y), base.a);
    }

    var lit = 1.0;
    // How squarely the surface faces the light, before any cast shadow, and the screen
    // direction away from the light, for the weight of the line.
    var facing = 1.0;
    var away = vec2(0.0);
    var glint = 0.0;
    var sunlit = 1.0;
    var through = 0.0;
    var to_light_kept = vec3(0.0, 1.0, 0.0);
    let to_eye = normalize(view.world_position - world);
    if lights.n_directional_lights > 0u {
        let to_light = lights.directional_lights[0].direction_to_light;
        to_light_kept = to_light;
        if look.fx.x > 0.5 && on_water && near > 0.5 {
            glint = water_glint(in.world_position.xyz, to_light);
        }
        let view_z = position_world_to_view(in.world_position.xyz).z;
        let shadow = soft_shadow(in.world_position, normal, to_light, view_z, in.position.xy, pixel);
        // The tones are judged against level ground under this very light: with the sun low the
        // open land is still in the sun, and only what turns away from it is in the shade.
        let gain = max(1.0, 0.62 / max(to_light.y, 0.05));
        facing = dot(fine, to_light) * gain;
        lit = max(facing, 0.0) * shadow;
        sunlit = shadow;
        if look.fx.w > 0.0 && matter.z > 0.0 {
            // Light goes a little way into leaves, skin and cloth and comes out past the edge
            // of the shade; and what stands between the eye and the sun glows through.
            let wrap = matter.z * 0.45;
            lit = max(lit, clamp((facing + wrap) / (1.0 + wrap), 0.0, 1.0) * shadow);
            let behind = max(dot(to_eye, -normalize(to_light + normal * 0.35)), 0.0);
            through = matter.z * shadow * (behind * behind + 0.35 * smoothstep(0.35, -0.15, facing) * smoothstep(-0.6, -0.1, facing));
        }
        // The light in the view, flipped to the screen (y runs down) and snapped to the eight
        // directions a pixel has neighbours in.
        let seen = (view.view_from_world * vec4(to_light, 0.0)).xy;
        let from_light = vec2(-seen.x, seen.y);
        if length(from_light) > 0.2 {
            away = round(normalize(from_light));
        }
    }

    // Three tones, inked the way a brush would lay them: flat light; a half tone whose darker
    // edge is feathered with sparse lines where it nears the shadow; and shadow under a tone of
    // diagonal lines, crossed by a second set on the side of a form that turns its back to the
    // light.
    if made == AIRY {
        // Light gets into smoke and through a wing: they have a soft half tone and no lines.
        lit = max(lit, mix(look.bands.y, look.bands.x, 0.7));
    }
    let period = u32(look.bands.z);
    var color = base.rgb;
    if lit < look.bands.y {
        color = base.rgb * look.shadow.rgb;
        var tone = screentone(in.position, period);
        if facing < 0.0 {
            // The crossing set is half as dense, so the shade deepens without closing up.
            tone = max(tone, crosstone(in.position, period * 2u));
        }
        color = mix(color, look.ink.rgb, tone * 0.55);
    } else if lit < look.bands.x {
        color = base.rgb * look.half.rgb;
        let feather = look.bands.y + (look.bands.x - look.bands.y) * 0.4;
        if lit < feather {
            color = mix(color, look.ink.rgb, screentone(in.position, period * 2u) * 0.35);
        }
    }

    // The hour. The light of the sky (`sky.rs`) comes in three parts: the color of what the sun
    // or the moon falls on, the color of the shade, and how much one tells from the other. At
    // noon both are white and the look is as drawn.
    let lamp = lights.directional_lights[0].color.rgb;
    let dim = lights.ambient_color.rgb;
    let direct = clamp(lights.ambient_color.a, 0.0, 1.0);
    var share = select(0.0, 0.6, lit >= look.bands.y);
    share = select(share, 1.0, lit >= look.bands.x);
    let hour = mix(dim, lamp, share);
    // With neither up there are no shadows to draw: the tones run together.
    color = mix(base.rgb * 0.86, color, clamp(0.25 + direct * 1.5, 0.0, 1.0)) * hour;
    let night = 1.0 - smoothstep(0.30, 0.62, dim.g);

    // Shade gathers in corners, under eaves and at the foot of things.
    @if(DEPTH_PREPASS) {
        if look.surface.x > 0.0 && !on_water {
            let open = occlusion(in.position, normal);
            color *= mix(vec3(1.0), mix(look.shadow.rgb, vec3(1.0), open), look.surface.x);
        }
    }

    if look.fx.w > 0.0 {
        let sky = look.snow.rgb * dim;
        let sun = vec3(1.0, 0.94, 0.82) * lamp * direct;
        let over = clamp(dot(fine, to_eye), 0.0, 1.0);
        let graze = pow(1.0 - over, 5.0);
        let halfway = normalize(to_light_kept + to_eye);
        if on_water {
            // The net of light on the bed, where the water is shallow enough to see it.
            var shallow = 0.0;
            @if(VERTEX_COLORS) {
                shallow = smoothstep(0.12, 0.22, in.color.g);
            }
            if near > 0.0 && shallow > 0.0 && lit >= look.bands.y {
                color = mix(color, look.snow.rgb * lamp, caustics(world) * shallow * near * look.surface.z * 0.45 * direct);
            }
            // The more the eye skims it, the more it is a mirror. The sea shows the world, a
            // little broken by the ripples; streams, which slope, show the sky.
            let ripple = water_normal(world);
            let skim = 0.04 + 0.96 * pow(1.0 - clamp(dot(ripple, to_eye), 0.0, 1.0), 5.0);
            var seen = mix(sky, base.rgb * hour, 0.35);
            if sea {
                // The mirror lies at the height of the sea. Water higher up reads it where its own
                // image falls, which is right for what stands beside it.
                let size = vec2<f32>(textureDimensions(reflection_map));
                let image = view.clip_from_world * vec4(world.x, -world.y, world.z, 1.0);
                let spot = (image.xy / image.w * vec2(0.5, -0.5) + 0.5) * view.viewport.zw;
                let shift = ripple.xz * vec2(5.0, 7.0);
                let at = clamp(spot + shift, vec2(0.0), size - 1.0);
                // Water keeps some of its own blue in whatever it shows.
                seen = textureLoad(reflection_map, vec2<i32>(at), 0).rgb * vec3(0.52, 0.76, 0.95);
            }
            color = mix(color, seen, clamp(0.10 + skim * 1.1, 0.0, 0.85) * select(0.6, 1.0, sea));
        } else {
            // One highlight for the surface, as tight as it is smooth, and in the metal's own
            // color; a second, sharp and white, for the clear coat over it.
            let tight = 2.0 / max(matter.x * matter.x * matter.x * matter.x, 0.0008) - 1.0;
            let shine = pow(max(dot(fine, halfway), 0.0), max(tight, 1.0)) * (1.0 - matter.x) * sunlit;
            color += mix(sun, base.rgb * 2.2 * lamp * direct, matter.w) * smoothstep(0.18, 0.42, shine) * mix(0.22, 0.75, max(matter.w, matter.y));
            if matter.y > 0.0 {
                let coat = pow(max(dot(normal, halfway), 0.0), 220.0) * sunlit;
                color = mix(color, sky, matter.y * clamp(0.05 + graze * 0.8, 0.0, 0.8));
                color += lamp * direct * smoothstep(0.25, 0.6, coat) * matter.y * 0.8;
            }
            // Light that came through: warm in leaves, red in skin.
            let glow = select(vec3(1.25, 1.2, 0.55), vec3(1.5, 0.62, 0.45), made == SKIN);
            color += base.rgb * glow * lamp * direct * smoothstep(0.05, 0.4, through) * 0.85;
            // The rim: edges turning from the eye catch the sky, most on the sunny side.
            if !is_ground {
                // Leaves are cut in flat facets, which would light up whole: they get a trace.
                let edge = select(1.0, 0.25, made == LEAF) * smoothstep(0.25, 0.65, pow(1.0 - clamp(dot(normal, to_eye), 0.0, 1.0), 2.5));
                color += (sky * 0.14 + look.snow.rgb * lamp * direct * 0.34 * sunlit * max(facing, 0.0)) * edge;
            }
        }
    }

    // After dusk somebody lights the lamps: panes that stand upright glow. (Solar panels, which
    // are glass too, lie back to the sky.)
    // They are lit one after another as it gets dark, each at its own moment, and put out the
    // same way at dawn; no two burn quite alike.
    if made == GLASS && !is_ground && abs(normal.y) < 0.3 && night > 0.0 {
        let own = smoothstep(0.2, 0.8, noise3(world * vec3(6.0, 4.0, 6.0)));
        let lamp_on = smoothstep(own * 0.75, own * 0.75 + 0.2, night);
        color = mix(color, mix(vec3(1.0, 0.62, 0.24), vec3(1.0, 0.76, 0.42), own), lamp_on * 0.9);
    }
    // The light of one lamp or fire, in three steps like the light of the day. It starts from
    // the color of the thing itself, so what the night turned blue comes back.
    if look.lamp.w > 0.0 && night > 0.0 {
        let to_lamp = look.lamp.xyz - world;
        let far = length(to_lamp) / look.lamp.w;
        let sway = 1.0 + 0.03 * sin(beat() * 7.0) * sin(beat() * 2.3);
        let turned = 0.45 + 0.55 * max(dot(fine, normalize(to_lamp)), 0.0);
        let near_lamp = max(1.0 - far * far, 0.0) * turned * sway;
        let steps = 0.34 * (step(0.10, near_lamp) + step(0.30, near_lamp)) + 0.24 * step(0.55, near_lamp);
        color = mix(color, base.rgb * vec3(1.0, 0.76, 0.48), steps * night);
    }
    // Fire gives its own light.
    if made == FIRE {
        color = mix(color, base.rgb * 1.25, night);
    }

    // Glints only on lit water; they take the foam color of the palette.
    if glint > 0.0 && lit >= look.bands.y {
        color = mix(color, look.snow.rgb * lamp, clamp(direct * 1.2, 0.0, 1.0));
    }

    @if(DEPTH_PREPASS && NORMAL_PREPASS) {
        color = mix(color, look.ink.rgb, ink_line(in.position, normal, away) * select(1.0, 0.22, made == AIRY));
    }
    if look.fx.z > 0.0 {
        if !in_mirror() {
            let air = fog(world, in.position.xy);
            color = color * air.a + air.rgb;
        }
        // Looking out level, the air itself fades what is far into the horizon.
        let line = world - view.world_position;
        let far = length(line);
        let level = pow(1.0 - clamp(abs(line.y) / max(far, 1e-3), 0.0, 1.0), 10.0);
        let haze = (1.0 - exp(-far * 0.012)) * level;
        // The horizon of `sky.wesl`, which is darker at night than the shade on the land.
        let rim = vec3(0.58, 0.74, 0.80) * mix(dim, lamp, 0.35 * direct) * mix(0.36, 1.0, smoothstep(0.25, 0.60, dim.g));
        color = mix(color, rim, haze);
    }
    return vec4(color, 1.0);
}
