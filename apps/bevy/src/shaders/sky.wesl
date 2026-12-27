// The dome of the sky (`sky.rs`): the color of the air by the height of the sun, the sun and the
// moon with its true phase, planets, stars that turn with the hours, the milky way and thin
// clouds. The mirror draws it too, so the sea shows it.
import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::{globals, lights, view},
};

struct Dome {
    to_stars: array<vec4<f32>, 3>,
    sun: vec4<f32>,
    moon: vec4<f32>,
    planets: array<vec4<f32>, 3>,
    planet_colors: array<vec4<f32>, 3>,
    shade: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> dome: Dome;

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
    return noise3(p) * 0.55 + noise3(p * 2.1 + 7.1) * 0.29 + noise3(p * 4.7 + 3.7) * 0.16;
}

// The light of one star, if this direction falls on it. Space is cut in cells and a few of the
// cells the sphere goes through hold a star; `size` is its radius.
fn star_field(dir: vec3<f32>, cells: f32, share: f32, size: f32) -> vec3<f32> {
    let p = dir * cells;
    let cell = vec3<i32>(floor(p));
    let luck = hash3(cell);
    if luck > share {
        return vec3(0.0);
    }
    let at = vec3(hash3(cell + 101), hash3(cell + 211), hash3(cell + 307)) * 0.6 + 0.2;
    let star = normalize(vec3<f32>(cell) + at);
    let magnitude = pow(hash3(cell + 401), 3.0);
    let near = length(dir - star);
    if near > size * (0.8 + magnitude) {
        return vec3(0.0);
    }
    // From red through white to blue, as they burn.
    let heat = hash3(cell + 503);
    let color = mix(vec3(1.0, 0.76, 0.58), vec3(0.72, 0.84, 1.0), heat);
    let twinkle = 0.82 + 0.18 * sin(globals.time * (2.0 + heat * 4.0) + luck * 900.0);
    return color * (0.35 + 0.9 * magnitude) * twinkle;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let dir = normalize(in.world_position.xyz - view.world_position);
    let up = max(dir.y, 0.0);
    let high = dome.sun.y;
    let day = smoothstep(-0.10, 0.22, high) * (1.0 - 0.85 * dome.shade.w);
    let night = 1.0 - smoothstep(-0.22, -0.02, high) * (1.0 - 0.8 * dome.shade.w);

    // The air: deep overhead, pale at the horizon, and dark with a trace of blue at night.
    let zenith = mix(vec3(0.012, 0.020, 0.052), vec3(0.16, 0.36, 0.62), day);
    let horizon = mix(vec3(0.040, 0.060, 0.120), vec3(0.58, 0.74, 0.80), day);
    var color = mix(horizon, zenith, pow(up, 0.55));
    // Dawn and dusk: a band of fire on the sun's side, rose on the other.
    let low = smoothstep(-0.26, -0.02, high) * (1.0 - smoothstep(0.06, 0.34, high));
    let flat_dir = normalize(vec3(dir.x, 0.0001, dir.z));
    let flat_sun = normalize(vec3(dome.sun.x, 0.0001, dome.sun.z));
    let side = dot(flat_dir, flat_sun) * 0.5 + 0.5;
    let band = exp(-up * 5.5);
    color = mix(color, mix(vec3(0.42, 0.26, 0.38), vec3(1.0, 0.44, 0.16), side * side), low * band * (0.35 + 0.6 * side));

    // Stars, where the sky is dark enough and the air is thin enough.
    let dark = night * smoothstep(0.02, 0.22, dir.y);
    if dark > 0.01 {
        let to = mat3x3<f32>(dome.to_stars[0].xyz, dome.to_stars[1].xyz, dome.to_stars[2].xyz);
        let among = to * dir;
        // The milky way: a ragged band of faint light along a great circle, split by dust.
        let off = dot(among, normalize(vec3(0.42, 0.60, 0.68)));
        let ragged = fbm(among * 9.0);
        let way = exp(-off * off * 26.0) * smoothstep(0.32, 0.70, ragged);
        let dust = smoothstep(0.03, 0.0, abs(off + (ragged - 0.5) * 0.12)) * 0.5;
        color += vec3(0.21, 0.22, 0.31) * way * (1.0 - dust) * dark;
        var stars = star_field(among, 24.0, 0.16, 0.0015);
        stars += star_field(among, 64.0, 0.12 + 0.35 * way, 0.0011) * 0.75;
        color += stars * dark;
        for (var i = 0; i < 3; i++) {
            let near = length(dir - dome.planets[i].xyz);
            color += dome.planet_colors[i].rgb * (1.0 - smoothstep(0.0032, 0.0046, near)) * dark * 1.1;
        }
    }

    // The sun: a glow in the air round it, and its disc. In an eclipse, the corona.
    let from_sun = length(dir - dome.sun.xyz);
    let warm = mix(vec3(1.0, 0.52, 0.22), vec3(1.0, 0.95, 0.80), smoothstep(0.0, 0.35, high));
    if high > -0.08 {
        let glow = exp(-from_sun * 9.0) * 0.45 + exp(-from_sun * 34.0) * 0.5;
        color += warm * glow * smoothstep(-0.08, 0.05, high) * (1.0 - 0.7 * dome.shade.w);
        color += vec3(0.8, 0.86, 1.0) * dome.shade.w * exp(-max(from_sun - dome.sun.w, 0.0) * 38.0) * (0.5 + 0.5 * noise3(normalize(dir - dome.sun.xyz) * 4.0));
        color = mix(color, warm * 1.4, 1.0 - smoothstep(dome.sun.w * 0.94, dome.sun.w, from_sun));
    }

    // The moon: a ball lit by the sun where the sun really is, so its phase is its own. By day
    // it is pale, and in front of the sun it is only its shadow.
    let from_moon = dir - dome.moon.xyz;
    let r = length(from_moon) / dome.moon.w;
    if r < 1.0 {
        let face = normalize(from_moon / dome.moon.w - dome.moon.xyz * sqrt(1.0 - r * r));
        let sunward = smoothstep(-0.04, 0.10, dot(face, normalize(dome.sun.xyz - dome.moon.xyz * 0.02)));
        let seas = smoothstep(0.42, 0.62, fbm(face * 2.6 + 4.0));
        let craters = smoothstep(0.70, 0.78, noise3(face * 8.0 + 9.0));
        let ground = vec3(0.92, 0.91, 0.84) * (1.0 - 0.30 * seas - 0.14 * craters);
        let veil = mix(color, vec3(0.02, 0.025, 0.045), max(night * 0.8, dome.shade.w));
        color = mix(veil, mix(color, ground, 0.35 + 0.65 * night), sunward);
    } else {
        let full = clamp(0.5 - 0.5 * dot(dome.sun.xyz, dome.moon.xyz), 0.0, 1.0);
        color += vec3(0.55, 0.62, 0.78) * exp(-(r - 1.0) * 1.6) * 0.20 * night * full;
    }

    // Thin clouds, drawn out by the wind, that take the color of the hour.
    if dir.y > 0.03 {
        let sheet = dir.xz / (dir.y + 0.12);
        let t = globals.time * 0.006;
        let wisps = fbm(vec3(sheet.x * 0.9 + t, 2.0, sheet.y * 2.4));
        let cloud = smoothstep(0.54, 0.80, wisps) * smoothstep(0.03, 0.18, dir.y) * 0.62;
        let lamp = lights.directional_lights[0].color.rgb;
        let tint = mix(dome.shade.rgb * 0.85, lamp, 0.55) * mix(0.30, 1.0, max(day, low));
        color = mix(color, tint, cloud);
    }
    return vec4(color, 1.0);
}
