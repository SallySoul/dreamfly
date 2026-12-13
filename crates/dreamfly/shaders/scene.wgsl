// The scene shader: one ray per pixel of the offscreen target.
//
// Step 1 of design_docs/proposals/app-mvp.md: a placeholder sky gradient.
// Terrain, forest, lighting and fog (Design, "Scene shader") replace it in
// steps 2 and 3. Units are meters; y is up. Output is linear color; the
// sRGB target encodes it.

struct SceneUniforms {
    resolution: vec2<f32>,
    time: f32,
    fov_y: f32,
    cam_pos: vec3<f32>,
    cam_right: vec3<f32>,
    cam_up: vec3<f32>,
    cam_fwd: vec3<f32>,
    sun_dir: vec3<f32>,
}

@group(0) @binding(0) var<uniform> u: SceneUniforms;

// The full-screen triangle: three vertices made from the vertex index, with
// no vertex buffer, covering the viewport with one triangle instead of two
// (no diagonal seam where pixel quads would be shaded twice).
// Source: https://www.gdcvault.com/play/1020624/Advanced-Visual-Effects-with-DirectX
// (Bilodeau, "Vertex Shader Tricks", GDC 2014; attribution to be checked
// by the reference list, roadmap item 4.1.)
@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u)); // (0,0), (2,0), (0,2)
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

// The view ray through a pixel of a pinhole camera with vertical field of
// view fov_y. `frag` is in pixels from the top-left corner.
fn camera_ray(frag: vec2<f32>) -> vec3<f32> {
    // ndc: x in [-aspect, aspect], y in [-1, 1], y up.
    let ndc = vec2<f32>(2.0 * frag.x - u.resolution.x, u.resolution.y - 2.0 * frag.y) / u.resolution.y;
    let t = tan(0.5 * u.fov_y);
    return normalize(ndc.x * t * u.cam_right + ndc.y * t * u.cam_up + u.cam_fwd);
}

// Placeholder sky: a blend from a pale horizon to a deeper zenith blue
// above the horizon, and a dark haze below it. Not a published technique;
// step 3 replaces it with the sky of Design, "Atmosphere".
fn sky(dir: vec3<f32>) -> vec3<f32> {
    let zenith = vec3<f32>(0.04, 0.12, 0.45);
    let horizon = vec3<f32>(0.70, 0.78, 0.85);
    let below = vec3<f32>(0.20, 0.22, 0.25);
    if (dir.y < 0.0) {
        return mix(horizon, below, sqrt(min(-dir.y * 4.0, 1.0)));
    }
    return mix(horizon, zenith, sqrt(dir.y));
}

@fragment
fn fs_main(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let dir = camera_ray(frag.xy);
    return vec4<f32>(sky(dir), 1.0);
}
