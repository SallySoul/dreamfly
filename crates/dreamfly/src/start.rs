//! Start distances for the march (prototype; design in
//! `design_docs/proposals/march-start-bounds.md`): a pass before the scene
//! pass that gives each pixel a distance along its ray before which there
//! is no terrain, so the march skips its approach.
//!
//! Two producers, chosen by the `DREAMFLY_START` environment variable
//! (`none`, the default; `mesh`; `cone`), for the A/B measurements:
//!
//! - **mesh**: a coarse height-field mesh built on the CPU around the
//!   camera, every vertex above an interval-arithmetic upper bound of the
//!   terrain over its cells (`terrain::upper_bound`), rasterized
//!   (`shaders/start_mesh.wgsl`). Sound without the march's slope bound.
//! - **cone**: a quarter-resolution pre-pass marching one cone per 4×4
//!   block (`fs_cone` in `shaders/scene.wgsl`). Sound on the march's own
//!   slope bound.

use crate::camera::Camera;
use crate::terrain;
use std::time::Instant;

/// Where the march starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartMode {
    /// At `NEAR`, as before.
    None,
    /// At the rasterized bounding mesh.
    Mesh,
    /// At the cone pre-pass's distance.
    Cone,
}

impl StartMode {
    /// From `DREAMFLY_START` (prototype switch); `None` when unset.
    pub fn from_env() -> Self {
        match std::env::var("DREAMFLY_START").as_deref() {
            Ok("mesh") => Self::Mesh,
            Ok("cone") => Self::Cone,
            Ok("none") | Err(_) => Self::None,
            Ok(other) => panic!("DREAMFLY_START: unknown mode {other:?} (none, mesh, cone)"),
        }
    }

    /// `START_MODE` in scene.wgsl.
    pub fn constant(self) -> f64 {
        match self {
            Self::None => 0.0,
            Self::Mesh => 1.0,
            Self::Cone => 2.0,
        }
    }
}

/// The start texture's format: one distance per texel, read with
/// `textureLoad` (not filtered).
pub const START_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// The cone pre-pass's block, pixels per side (`START_BLOCK` in scene.wgsl).
pub const CONE_BLOCK: u32 = 4;

/// The march's `FAR` and the shader's constants the bound depends on
/// (scene.wgsl; checked by a test).
const FAR: f32 = 24_000.0;
const TERRAIN_TOP: f32 = terrain::BASE + 2.0 * terrain::AMPLITUDE;

/// Cells per side of the bounding mesh (prototype default; override with
/// `DREAMFLY_MESH_N`).
const MESH_CELLS: usize = 512;
/// The mesh's center cell, meters.
const MESH_CENTER_CELL: f64 = 4.0;
/// The mesh is rebuilt around the camera once it is this far from the
/// mesh's center.
const REBUILD_DIST: f32 = 250.0;
/// Half the mesh's width: every point a ray reaches within `FAR` while the
/// camera is within `REBUILD_DIST` of the center.
const MESH_HALF: f64 = (FAR + REBUILD_DIST) as f64 + 50.0;
/// The mesh pass's near plane: the camera is at least this far from the
/// mesh, or it counts as under it (`mesh_above`).
const MESH_NEAR: f32 = 0.25;

/// The octaves the march always evaluates in full within `FAR`, at a
/// resolution of `rows` and a vertical field of view `fov_y`:
/// `floor(lod_octaves(FAR))` (scene.wgsl), at least 3.
pub fn full_octaves(rows: f32, fov_y: f32) -> u32 {
    let pixel = FAR * 2.0 * (0.5 * fov_y).tan() / rows;
    let oct = (1.0 / terrain::SCALE / (2.0 * pixel)).log2();
    (oct.floor() as u32).clamp(3, terrain::MAX_OCTAVES)
}

/// The bounding mesh on the CPU: a grid of `n × n` rectangular cells
/// around `center`, cells growing geometrically away from it in each axis
/// (a separable warp, so every cell is an axis-aligned rectangle), and a
/// height per vertex no lower than `terrain::upper_bound` over any of the
/// cells around it. A triangle's points interpolate its vertices, all at
/// or above the bound over its cell, so the mesh is above the terrain
/// everywhere it covers.
pub struct BoundMesh {
    pub center: [f32; 2],
    /// Vertex offsets from the center along each axis (the same for x and
    /// z), meters.
    pub offsets: Vec<f32>,
    /// `(n + 1)²` heights, row-major in z then x.
    pub heights: Vec<f32>,
}

impl BoundMesh {
    pub fn build(center: [f32; 2], n: usize, full_octaves: u32) -> Self {
        let offsets = warp_offsets(n);
        let n1 = n + 1;
        // Bounds per cell, rows in parallel.
        let mut cells = vec![0.0f32; n * n];
        let threads = std::thread::available_parallelism().map_or(4, |p| p.get());
        let rows_per = n.div_ceil(threads);
        std::thread::scope(|scope| {
            for (chunk_index, chunk) in cells.chunks_mut(rows_per * n).enumerate() {
                let offsets = &offsets;
                scope.spawn(move || {
                    for (k, out) in chunk.iter_mut().enumerate() {
                        let j = chunk_index * rows_per + k / n;
                        let i = k % n;
                        let x0 = center[0] + offsets[i];
                        let x1 = center[0] + offsets[i + 1];
                        let z0 = center[1] + offsets[j];
                        let z1 = center[1] + offsets[j + 1];
                        *out = terrain::upper_bound(x0, x1, z0, z1, full_octaves)
                            .min(TERRAIN_TOP + 0.01);
                    }
                });
            }
        });
        let mut heights = vec![f32::MIN; n1 * n1];
        for j in 0..n {
            for i in 0..n {
                let b = cells[j * n + i];
                for (dj, di) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                    let v = &mut heights[(j + dj) * n1 + i + di];
                    *v = v.max(b);
                }
            }
        }
        Self {
            center,
            offsets,
            heights,
        }
    }

    /// The highest vertex of the cells within `radius` of `(x, z)` (world),
    /// or `None` outside the mesh.
    pub fn highest_near(&self, x: f32, z: f32, radius: f32) -> Option<f32> {
        let (rx, rz) = (x - self.center[0], z - self.center[1]);
        let range = |a: f32| {
            let lo = self.offsets.partition_point(|&o| o <= a - radius);
            let hi = self.offsets.partition_point(|&o| o < a + radius);
            (lo.max(1) - 1, hi.min(self.offsets.len() - 1))
        };
        let (i0, i1) = range(rx);
        let (j0, j1) = range(rz);
        if rx.abs() + radius >= *self.offsets.last()?
            || rz.abs() + radius >= *self.offsets.last()?
        {
            return None;
        }
        let n1 = self.offsets.len();
        let mut top = f32::MIN;
        for j in j0..=j1 {
            for i in i0..=i1 {
                top = top.max(self.heights[j * n1 + i]);
            }
        }
        Some(top)
    }

    /// Vertices relative to the center, `[x, y, z]`.
    fn vertices(&self) -> Vec<[f32; 3]> {
        let n1 = self.offsets.len();
        let mut v = Vec::with_capacity(n1 * n1);
        for j in 0..n1 {
            for i in 0..n1 {
                v.push([self.offsets[i], self.heights[j * n1 + i], self.offsets[j]]);
            }
        }
        v
    }
}

/// The vertex offsets from the center along an axis for `n` cells:
/// `W(s) = sign(s)·E·(e^{a|s|} − 1)/(e^a − 1)` at `s = 2i/n − 1`, `E =
/// MESH_HALF`, with `a` chosen so the center cells are `MESH_CENTER_CELL`
/// wide: cells grow geometrically with distance, about a constant number
/// of pixels wide (ours).
fn warp_offsets(n: usize) -> Vec<f32> {
    let half = n as f64 / 2.0;
    // The center cell: E·a/(e^a − 1)/half; decreasing in a.
    let cell = |a: f64| MESH_HALF * a / (a.exp() - 1.0) / half;
    let (mut lo, mut hi) = (1e-6, 50.0);
    for _ in 0..100 {
        let mid = 0.5 * (lo + hi);
        if cell(mid) > MESH_CENTER_CELL {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let a = 0.5 * (lo + hi);
    (0..=n)
        .map(|i| {
            let s = 2.0 * i as f64 / n as f64 - 1.0;
            let w = MESH_HALF * ((a * s.abs()).exp() - 1.0) / (a.exp() - 1.0);
            (w * s.signum()) as f32
        })
        .collect()
}

/// Two triangles per cell, counter-clockwise seen from above.
fn grid_indices(n: usize) -> Vec<u32> {
    let n1 = n as u32 + 1;
    let mut idx = Vec::with_capacity(n * n * 6);
    for j in 0..n as u32 {
        for i in 0..n as u32 {
            let v00 = j * n1 + i;
            let v10 = v00 + 1; // +x
            let v01 = v00 + n1; // +z
            let v11 = v01 + 1;
            idx.extend_from_slice(&[v00, v01, v11, v00, v11, v10]);
        }
    }
    idx
}

#[repr(C)]
#[derive(bytemuck::Pod, bytemuck::Zeroable, Clone, Copy)]
struct MeshUniforms {
    right: [f32; 3],
    sx: f32,
    up: [f32; 3],
    sy: f32,
    fwd: [f32; 3],
    near: f32,
    cam_rel: [f32; 3],
    far: f32,
}

struct MeshGpu {
    pipeline: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    index_count: u32,
    depth: wgpu::TextureView,
    cells: usize,
    cpu: Option<BoundMesh>,
    full_octaves: u32,
    /// CPU time of each rebuild, ms.
    rebuild_ms: Vec<f64>,
}

/// The start pass: its target (the scene shader's `start_tex`) and the
/// producer that fills it.
pub struct StartPass {
    pub mode: StartMode,
    view: wgpu::TextureView,
    mesh: Option<MeshGpu>,
    cone: Option<(wgpu::RenderPipeline, wgpu::BindGroup)>,
    /// `SceneUniforms::mesh_above`: 1 when the camera is above the mesh.
    pub mesh_above: f32,
}

impl StartPass {
    /// `render_size` is the scene's; `scene_uniforms` the scene's uniform
    /// buffer (the cone pass reads it).
    pub fn new(
        device: &wgpu::Device,
        mode: StartMode,
        render_size: (u32, u32),
        scene_module: &wgpu::ShaderModule,
        scene_uniforms: &wgpu::Buffer,
        constants: &[(&str, f64)],
    ) -> Self {
        let size = match mode {
            StartMode::None => (1, 1),
            StartMode::Mesh => render_size,
            StartMode::Cone => (
                render_size.0.div_ceil(CONE_BLOCK),
                render_size.1.div_ceil(CONE_BLOCK),
            ),
        };
        let view = texture(device, "start distances", size, START_FORMAT);
        let mesh = (mode == StartMode::Mesh).then(|| MeshGpu::new(device, render_size));
        let cone = (mode == StartMode::Cone).then(|| {
            let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("cone pass"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });
            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("cone pass"),
                layout: &layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: scene_uniforms.as_entire_binding(),
                }],
            });
            let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("cone pass"),
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            });
            let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("cone pass"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: scene_module,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: scene_module,
                    entry_point: Some("fs_cone"),
                    compilation_options: wgpu::PipelineCompilationOptions {
                        constants,
                        ..Default::default()
                    },
                    targets: &[Some(START_FORMAT.into())],
                }),
                multiview_mask: None,
                cache: None,
            });
            (pipeline, bind_group)
        });
        Self {
            mode,
            view,
            mesh,
            cone,
            mesh_above: 0.0,
        }
    }

    pub fn view(&self) -> &wgpu::TextureView {
        &self.view
    }

    /// Before a frame: rebuilds the mesh when the camera has moved too far
    /// from its center, writes the mesh pass's uniforms, and sets
    /// `mesh_above`.
    pub fn update(&mut self, queue: &wgpu::Queue, camera: &Camera, render_size: (u32, u32)) {
        let Some(mesh) = self.mesh.as_mut() else {
            return;
        };
        let full = full_octaves(render_size.1 as f32, camera.fov_y);
        let [cx, cy, cz] = camera.pos;
        let stale = mesh
            .cpu
            .as_ref()
            .is_none_or(|m| (cx - m.center[0]).hypot(cz - m.center[1]) > REBUILD_DIST)
            || full != mesh.full_octaves;
        if stale {
            let start = Instant::now();
            let cpu = BoundMesh::build([cx, cz], mesh.cells, full);
            mesh.rebuild_ms.push(start.elapsed().as_secs_f64() * 1e3);
            queue.write_buffer(&mesh.vertices, 0, bytemuck::cast_slice(&cpu.vertices()));
            mesh.cpu = Some(cpu);
            mesh.full_octaves = full;
        }
        let cpu = mesh.cpu.as_ref().expect("built above");
        self.mesh_above = match cpu.highest_near(cx, cz, 2.0) {
            Some(top) if cy > top + 2.0 * MESH_NEAR => 1.0,
            _ => 0.0,
        };
        let basis = camera.basis();
        let tan = (0.5 * camera.fov_y).tan();
        let aspect = render_size.0 as f32 / render_size.1 as f32;
        let uniforms = MeshUniforms {
            right: basis.right,
            sx: 1.0 / (tan * aspect),
            up: basis.up,
            sy: 1.0 / tan,
            fwd: basis.fwd,
            near: MESH_NEAR,
            cam_rel: [cx - cpu.center[0], cy, cz - cpu.center[1]],
            far: 2.0 * MESH_HALF as f32,
        };
        queue.write_buffer(&mesh.uniforms, 0, bytemuck::bytes_of(&uniforms));
    }

    /// The rebuilds' CPU times so far, ms (mesh mode).
    pub fn rebuild_ms(&self) -> &[f64] {
        self.mesh.as_ref().map_or(&[], |m| &m.rebuild_ms)
    }

    /// Records the pass; `timestamp` is the query its start is written to.
    pub fn encode(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        timestamp: Option<(&wgpu::QuerySet, u32)>,
    ) {
        let timestamp_writes =
            timestamp.map(|(query_set, index)| wgpu::RenderPassTimestampWrites {
                query_set,
                beginning_of_pass_write_index: Some(index),
                end_of_pass_write_index: None,
            });
        if let Some(mesh) = &self.mesh {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("bounding mesh pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: -1.0,
                            g: 0.0,
                            b: 0.0,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &mesh.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes,
                ..Default::default()
            });
            pass.set_pipeline(&mesh.pipeline);
            pass.set_bind_group(0, &mesh.bind_group, &[]);
            pass.set_vertex_buffer(0, mesh.vertices.slice(..));
            pass.set_index_buffer(mesh.indices.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..mesh.index_count, 0, 0..1);
        } else if let Some((pipeline, bind_group)) = &self.cone {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cone pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                timestamp_writes,
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, bind_group, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

impl MeshGpu {
    fn new(device: &wgpu::Device, render_size: (u32, u32)) -> Self {
        use wgpu::util::DeviceExt;
        let cells = std::env::var("DREAMFLY_MESH_N")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(MESH_CELLS);
        let module = device.create_shader_module(wgpu::include_wgsl!("../shaders/start_mesh.wgsl"));
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mesh uniforms"),
            size: std::mem::size_of::<MeshUniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("mesh pass"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("mesh pass"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("mesh pass"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("mesh pass"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_mesh"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 12,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3],
                })],
            },
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_mesh"),
                compilation_options: Default::default(),
                targets: &[Some(START_FORMAT.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        let n1 = (cells + 1) as u64;
        let vertices = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mesh vertices"),
            size: n1 * n1 * 12,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let index_data = grid_indices(cells);
        let indices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("mesh indices"),
            contents: bytemuck::cast_slice(&index_data),
            usage: wgpu::BufferUsages::INDEX,
        });
        let depth = texture(device, "mesh depth", render_size, DEPTH_FORMAT);
        Self {
            pipeline,
            uniforms,
            bind_group,
            vertices,
            indices,
            index_count: index_data.len() as u32,
            depth,
            cells,
            cpu: None,
            full_octaves: 0,
            rebuild_ms: Vec::new(),
        }
    }
}

fn texture(
    device: &wgpu::Device,
    label: &str,
    size: (u32, u32),
    format: wgpu::TextureFormat,
) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: size.0,
                height: size.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_warp_spans_the_mesh() {
        let o = warp_offsets(512);
        assert_eq!(o.len(), 513);
        assert!((o[512] as f64 - MESH_HALF).abs() < 1.0);
        assert!((o[256]).abs() < 1e-3);
        let center = o[257] - o[256];
        assert!((center as f64 - MESH_CENTER_CELL).abs() < 0.05, "{center}");
        // Monotone.
        assert!(o.windows(2).all(|w| w[1] > w[0]));
    }

    #[test]
    fn full_octaves_at_the_benchmark() {
        // lod_octaves(FAR) at 720 rows and 60°: log2(4000 / (2 × 38.5 m)) = 5.7.
        assert_eq!(full_octaves(720.0, 60f32.to_radians()), 5);
    }

    #[test]
    fn constants_match_the_shader() {
        let src = crate::scene::SCENE_WGSL;
        assert!(src.contains("const FAR: f32 = 24000.0;"));
        assert!(src.contains("const START_BLOCK: i32 = 4;"));
    }
}
