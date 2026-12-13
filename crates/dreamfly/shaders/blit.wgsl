// The blit pass: samples the offscreen scene texture (bilinear) onto the
// output, which may be larger (render_scale < 1; app-mvp.md, Design,
// "Frame").

@group(0) @binding(0) var scene_tex: texture_2d<f32>;
@group(0) @binding(1) var scene_sampler: sampler;

struct VertexOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

// The full-screen triangle, as in scene.wgsl (WGSL has no includes).
// Source: https://www.gdcvault.com/play/1020624/Advanced-Visual-Effects-with-DirectX
// (Bilodeau, "Vertex Shader Tricks", GDC 2014; attribution to be checked
// by the reference list, roadmap item 4.1.)
@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> VertexOut {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u)); // (0,0), (2,0), (0,2)
    var out: VertexOut;
    out.pos = vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
    // Texture v runs down while clip-space y runs up.
    out.uv = vec2<f32>(p.x, 1.0 - p.y);
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    return textureSample(scene_tex, scene_sampler, in.uv);
}
