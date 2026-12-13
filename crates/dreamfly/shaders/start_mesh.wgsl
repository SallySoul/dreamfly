// The bounding mesh's pass (start.rs; march-start-bounds.md): a coarse
// height-field mesh that lies above the terrain everywhere, rasterized
// from the camera. Each pixel gets the distance along its ray to the
// nearest mesh surface, which the scene shader's march starts from.
//
// The depth test keeps the nearest surface; the depth written is the
// distance itself over DEPTH_RANGE (linear, in a 32-bit float buffer, so
// the order is right to millimeters at 30 km). A back face nearest means
// the ray starts under the mesh: it is marched from NEAR (0 here).
// Source: https://doi.org/10.1145/1186562.1015799
// (Losasso and Hoppe, "Geometry Clipmaps", SIGGRAPH 2004: a terrain mesh
// centered on the viewer, finer near it.)

struct MeshUniforms {
    // The camera's basis and the projection's scale (1/(tan(fov/2) aspect),
    // 1/tan(fov/2)), near and far.
    right: vec3<f32>,
    sx: f32,
    up: vec3<f32>,
    sy: f32,
    fwd: vec3<f32>,
    near: f32,
    // The camera's position minus the mesh's center, in meters.
    cam_rel: vec3<f32>,
    far: f32,
}

@group(0) @binding(0) var<uniform> m: MeshUniforms;

const DEPTH_RANGE: f32 = 100000.0;

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    // The vertex relative to the camera, meters.
    @location(0) rel: vec3<f32>,
}

@vertex
fn vs_mesh(@location(0) pos: vec3<f32>) -> VsOut {
    let v = pos - m.cam_rel;
    let x = dot(v, m.right);
    let y = dot(v, m.up);
    let z = dot(v, m.fwd);
    var out: VsOut;
    // Clip space with w = view depth; z only clips to [near, far].
    out.clip = vec4<f32>(x * m.sx, y * m.sy, (z - m.near) * m.far / (m.far - m.near), z);
    out.rel = v;
    return out;
}

struct FsOut {
    @location(0) start: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

@fragment
fn fs_mesh(in: VsOut, @builtin(front_facing) front: bool) -> FsOut {
    let t = length(in.rel);
    var out: FsOut;
    // A margin for the rasterizer's sub-pixel rounding, which moves the
    // interpolated point along a grazing ray (march-start-bounds.md).
    out.start = vec4<f32>(select(0.0, max(t * (1.0 - 2e-3) - 1.0, 0.0), front), 0.0, 0.0, 1.0);
    out.depth = t / DEPTH_RANGE;
    return out;
}
