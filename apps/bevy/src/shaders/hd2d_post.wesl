// HD-2D post pass: tilt-shift, bloom, vignette and the grade of the hour, drawn over the small
// art-pixel image when it is shown big (a UI material, so one fragment is one screen pixel and
// every tap reads the nearest art pixel: the blur stays blocky, like the rest of the look).
// Ported from assets/hd/shaders/hd2d_post.wgsl (rust-art); it takes the UI vertex stage instead of
// carrying its own fullscreen triangle.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct Hd2d {
    // x: blur radius in art pixels (0 = off), y: focus line (0..1 from the top),
    // z: focus band half-height, w: bloom amount.
    look: vec4<f32>,
    // rgb: tint multiplied over the scene (the light of the hour), a: vignette strength.
    tone: vec4<f32>,
    // x: bloom threshold (luma), y: art-pixel width in uv, z: art-pixel height in uv.
    extra: vec4<f32>,
}

@group(1) @binding(0) var<uniform> hd: Hd2d;
@group(1) @binding(1) var scene: texture_2d<f32>;
@group(1) @binding(2) var scene_sampler: sampler;

fn luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

fn sample_at(uv: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(scene, scene_sampler, uv, 0.0).rgb;
}

// Golden-angle disc: 12 taps are enough once the radius is a few art pixels.
fn blur(uv: vec2<f32>, radius: f32) -> vec3<f32> {
    let texel = vec2<f32>(hd.extra.y, hd.extra.z);
    var sum = sample_at(uv);
    var weight = 1.0;
    for (var i = 0; i < 12; i = i + 1) {
        let t = (f32(i) + 0.5) / 12.0;
        let angle = f32(i) * 2.39996323;
        let offset = vec2<f32>(cos(angle), sin(angle)) * sqrt(t) * radius;
        let w = 1.0 - t * 0.35;
        sum = sum + sample_at(uv + offset * texel) * w;
        weight = weight + w;
    }
    return sum / weight;
}

fn bright(uv: vec2<f32>) -> vec3<f32> {
    let c = sample_at(uv);
    let k = clamp((luma(c) - hd.extra.x) / max(1.0 - hd.extra.x, 0.001), 0.0, 1.0);
    return c * k;
}

fn glow(uv: vec2<f32>) -> vec3<f32> {
    let texel = vec2<f32>(hd.extra.y, hd.extra.z);
    var sum = vec3<f32>(0.0);
    for (var i = 0; i < 8; i = i + 1) {
        let angle = f32(i) * 0.785398;
        let dir = vec2<f32>(cos(angle), sin(angle));
        sum = sum + bright(uv + dir * texel * 2.0) * 0.6 + bright(uv + dir * texel * 5.0) * 0.4;
    }
    return sum / 8.0;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv;
    // Blur grows smoothly away from the focus band.
    let away = max(abs(uv.y - hd.look.y) - hd.look.z, 0.0);
    let radius = smoothstep(0.0, 0.30, away) * hd.look.x;
    var color = sample_at(uv);
    if (radius > 0.05) {
        color = blur(uv, radius);
    }
    color = color + glow(uv) * hd.look.w;
    color = color * hd.tone.rgb;
    // Vignette: darken the corners a little, never the middle.
    let d = distance(uv, vec2<f32>(0.5, 0.5));
    color = color * (1.0 - smoothstep(0.35, 0.80, d) * hd.tone.a);
    return vec4<f32>(color, 1.0);
}
