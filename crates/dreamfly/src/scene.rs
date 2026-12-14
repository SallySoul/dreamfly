//! The scene and blit passes: the scene uniforms, the offscreen target the
//! scene shader draws into, and the upscale onto the output
//! (app-mvp.md, Design, "Frame", passes 1 and 2; the egui pass is
//! `ui.rs`).

use crate::camera::Camera;
use bytemuck::{Pod, Zeroable};

/// The offscreen target's size as a fraction of the output's, per axis,
/// for a window: one shaded pixel per logical pixel, so `1 / scale_factor`
/// (0.5 on a Retina display, where a 1280×720 logical window is 2560×1440
/// physical). The benchmark's 1280×720 is the shaded resolution (owner,
/// 2026-12-13; app-mvp.md, Decisions), which this gives in a 1280×720
/// window on any display. Not a lever for the frame budget: going below
/// it needs an owner decision (Step notes, step 3a).
pub fn render_scale(scale_factor: f64) -> f32 {
    if scale_factor > 0.0 {
        (1.0 / scale_factor) as f32
    } else {
        1.0
    }
}

/// Scene features that `--bench --disable` can turn off, so the frame time
/// of each can be measured (app-mvp.md, Decisions, 2026-12-13; Validation,
/// "Frame rate"). They are pipeline-overridable constants in scene.wgsl
/// (`FEATURE_*`): a disabled feature is compiled out of the pipeline, not
/// skipped by a branch, so what is measured is the shader without it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Features {
    /// The terrain march; off, every ray sees the sky.
    pub terrain: bool,
    /// Normals, materials and lighting of the terrain; off, a flat grey.
    pub shading: bool,
    /// Height fog (and the fade to the background at `FAR`).
    pub fog: bool,
    /// The cone pre-pass (`ConePass`); off, every ray is marched from the
    /// camera, as before march-start-bounds.md.
    pub cone: bool,
    /// The forest, a second march through the canopy layer; off, the
    /// valleys show their forest floor.
    pub trees: bool,
    /// Soft shadows from the terrain and the trees; off, all is sunlit.
    pub shadows: bool,
    /// The sky's gradient, sun disc and glow; off, the horizon's color.
    pub sky: bool,
}

impl Default for Features {
    fn default() -> Self {
        Self::ALL
    }
}

impl Features {
    pub const ALL: Self = Self {
        terrain: true,
        shading: true,
        fog: true,
        cone: true,
        trees: true,
        shadows: true,
        sky: true,
    };

    /// The names `--disable` takes, in order.
    pub const NAMES: [&'static str; 7] = [
        "terrain", "shading", "fog", "cone", "trees", "shadows", "sky",
    ];

    /// Turns off the named feature; `Err` for an unknown name.
    pub fn disable(&mut self, name: &str) -> Result<(), String> {
        match name {
            "terrain" => self.terrain = false,
            "shading" => self.shading = false,
            "fog" => self.fog = false,
            "cone" => self.cone = false,
            "trees" => self.trees = false,
            "shadows" => self.shadows = false,
            "sky" => self.sky = false,
            _ => {
                return Err(format!(
                    "unknown feature {name:?} (features: {})",
                    Self::NAMES.join(", ")
                ));
            }
        }
        Ok(())
    }

    /// The disabled features' names, comma-separated, or "none".
    pub fn disabled_list(&self) -> String {
        let off: Vec<&str> = [
            self.terrain,
            self.shading,
            self.fog,
            self.cone,
            self.trees,
            self.shadows,
            self.sky,
        ]
        .iter()
        .zip(Self::NAMES)
        .filter(|(on, _)| !**on)
        .map(|(_, name)| name)
        .collect();
        if off.is_empty() {
            "none".into()
        } else {
            off.join(",")
        }
    }

    /// The pipeline-overridable constants of scene.wgsl.
    fn constants(&self) -> [(&'static str, f64); 7] {
        let b = |on: bool| if on { 1.0 } else { 0.0 };
        [
            ("FEATURE_TERRAIN", b(self.terrain)),
            ("FEATURE_SHADING", b(self.shading)),
            ("FEATURE_FOG", b(self.fog)),
            ("FEATURE_CONE", b(self.cone_pass())),
            ("FEATURE_TREES", b(self.trees)),
            ("FEATURE_SHADOWS", b(self.shadows)),
            ("FEATURE_SKY", b(self.sky)),
        ]
    }

    /// Whether the cone pre-pass runs: it serves the terrain march only.
    fn cone_pass(&self) -> bool {
        self.cone && self.terrain
    }
}

/// The cone pre-pass's block: one cone ray per `CONE_BLOCK`² pixels
/// (`CONE_BLOCK` in scene.wgsl, the same). 4: the cone's radius, 1.5√2
/// pixels per unit distance, stays small against the march's balls until
/// the last few pixels of height (march-start-bounds.md, Design).
pub const CONE_BLOCK: u32 = 4;

/// The cone texture's format: one distance per texel, read with
/// `textureLoad` (not filtered).
const CONE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;

/// GPU timestamps of a frame's passes, where the adapter supports
/// `TIMESTAMP_QUERY`: the scene pass writes queries 0 (start) and 1 (end),
/// the blit pass 2 and 3 (`bench.rs` says which spans it reports). With
/// the cone pre-pass, query 0 is written at the cone pass's start instead,
/// so the "scene pass" span is both passes, the terrain's whole cost.
pub const TIMESTAMP_QUERIES: u32 = 4;

/// The offscreen color format. The scene shader writes linear color and
/// the hardware encodes it as sRGB; the blit samples it back as linear,
/// so the bilinear upscale filters in linear space and the sRGB output
/// encodes again (step 1's Step note in app-mvp.md).
pub const OFFSCREEN_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

/// The scene shader: `terrain.wgsl` (the height field, shared with the
/// CPU-reference test) followed by `scene.wgsl` (WGSL has no includes).
pub const SCENE_WGSL: &str = concat!(
    include_str!("../shaders/terrain.wgsl"),
    "\n",
    include_str!("../shaders/scene.wgsl")
);

/// The sun's direction (towards the sun), fixed in the world: a morning
/// sun, 20° above the horizon, ahead and to the left of the start heading,
/// so slopes facing the start pose are lit from the side and show relief.
pub const SUN_DIR: [f32; 3] = [0.55, 0.342, 0.762];

/// The scene shader's uniforms, written once a frame. Layout matches
/// `SceneUniforms` in `shaders/scene.wgsl` (each `vec3` padded to 16 bytes).
#[repr(C)]
#[derive(Pod, Zeroable, Clone, Copy, Debug)]
pub struct SceneUniforms {
    pub resolution: [f32; 2],
    pub time: f32,
    pub fov_y: f32,
    pub cam_pos: [f32; 3], // world space, meters
    pub _p0: f32,
    pub cam_right: [f32; 3],
    pub _p1: f32,
    pub cam_up: [f32; 3],
    pub _p2: f32,
    pub cam_fwd: [f32; 3],
    pub _p3: f32,
    pub sun_dir: [f32; 3],
    pub _p4: f32,
}

impl SceneUniforms {
    pub fn new(camera: &Camera, resolution: (u32, u32), time: f32) -> Self {
        let basis = camera.basis();
        let sun = SUN_DIR;
        let len = (sun[0] * sun[0] + sun[1] * sun[1] + sun[2] * sun[2]).sqrt();
        Self {
            resolution: [resolution.0 as f32, resolution.1 as f32],
            time,
            fov_y: camera.fov_y,
            cam_pos: camera.pos,
            cam_right: basis.right,
            cam_up: basis.up,
            cam_fwd: basis.fwd,
            sun_dir: [sun[0] / len, sun[1] / len, sun[2] / len],
            ..Zeroable::zeroed()
        }
    }
}

/// The offscreen target's size for an output of `size` pixels.
pub fn offscreen_size(size: (u32, u32), render_scale: f32) -> (u32, u32) {
    let scale = |n: u32| ((n as f32 * render_scale).round() as u32).max(1);
    (scale(size.0), scale(size.1))
}

/// The scene pass into an offscreen texture, then the blit pass onto an
/// output view of `output_format` (the window's surface, or the
/// screenshot's texture).
pub struct ScenePasses {
    scene_pipeline: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    scene_layout: wgpu::BindGroupLayout,
    scene_bind_group: wgpu::BindGroup,
    lattice_bind_group: wgpu::BindGroup,
    cone: Option<ConePass>,
    /// The cone texture the scene pass binds: the cone pass's target, or
    /// a 1×1 texture it never reads when the pass is off.
    cone_view: wgpu::TextureView,
    blit_pipeline: wgpu::RenderPipeline,
    blit_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    offscreen: wgpu::TextureView,
    offscreen_size: (u32, u32),
    render_scale: f32,
    blit_bind_group: wgpu::BindGroup,
}

impl ScenePasses {
    /// `render_scale` is the offscreen target's size over the output's
    /// (`render_scale()` for a window, 1.0 for a screenshot); `features`
    /// are compiled into the scene pipeline.
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        output_format: wgpu::TextureFormat,
        output_size: (u32, u32),
        render_scale: f32,
        features: Features,
    ) -> Self {
        let scene_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("scene.wgsl"),
            source: wgpu::ShaderSource::Wgsl(SCENE_WGSL.into()),
        });
        let blit_shader = device.create_shader_module(wgpu::include_wgsl!("../shaders/blit.wgsl"));

        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("scene uniforms"),
            size: std::mem::size_of::<SceneUniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let scene_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("scene bind group layout"),
            entries: &[uniform_entry(), cone_texture_entry()],
        });
        let lattice_layout = crate::terrain::lattice_layout(device);
        let lattice_bind_group = crate::terrain::lattice_bind_group(device, queue, &lattice_layout);
        let size = offscreen_size(output_size, render_scale);
        let constants = features.constants();
        let cone = features.cone_pass().then(|| {
            ConePass::new(
                device,
                &scene_shader,
                &uniforms,
                &lattice_layout,
                &constants,
                size,
            )
        });
        let cone_view = match &cone {
            Some(c) => c.view.clone(),
            None => create_cone_texture(device, (1, 1)),
        };
        let scene_bind_group = scene_bind_group(device, &scene_layout, &uniforms, &cone_view);
        let scene_pipeline = fullscreen_pipeline(
            device,
            "scene",
            &scene_shader,
            &[&scene_layout, &lattice_layout],
            OFFSCREEN_FORMAT,
            "fs_main",
            &constants,
        );

        let blit_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("blit bind group layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let blit_pipeline = fullscreen_pipeline(
            device,
            "blit",
            &blit_shader,
            &[&blit_layout],
            output_format,
            "fs_main",
            &[],
        );
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("blit sampler (bilinear)"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let offscreen = create_offscreen(device, size);
        let blit_bind_group = blit_bind_group(device, &blit_layout, &offscreen, &sampler);
        Self {
            scene_pipeline,
            uniforms,
            scene_layout,
            scene_bind_group,
            lattice_bind_group,
            cone,
            cone_view,
            blit_pipeline,
            blit_layout,
            sampler,
            offscreen,
            offscreen_size: size,
            render_scale,
            blit_bind_group,
        }
    }

    /// The size the scene renders at; `SceneUniforms::resolution` is this.
    pub fn render_size(&self) -> (u32, u32) {
        self.offscreen_size
    }

    /// Re-creates the offscreen target when the output's size or the
    /// render scale (the window moved to another display) changes.
    pub fn resize(&mut self, device: &wgpu::Device, output_size: (u32, u32), render_scale: f32) {
        self.render_scale = render_scale;
        let size = offscreen_size(output_size, render_scale);
        if size == self.offscreen_size {
            return;
        }
        self.offscreen = create_offscreen(device, size);
        self.offscreen_size = size;
        self.blit_bind_group =
            blit_bind_group(device, &self.blit_layout, &self.offscreen, &self.sampler);
        if let Some(cone) = &mut self.cone {
            cone.resize(device, size);
            self.cone_view = cone.view.clone();
            self.scene_bind_group =
                scene_bind_group(device, &self.scene_layout, &self.uniforms, &self.cone_view);
        }
    }

    /// The cone pre-pass's start distances, one texel per block (the
    /// 1×1 placeholder when the pass is off).
    #[cfg(test)]
    pub fn cone_view(&self) -> &wgpu::TextureView {
        &self.cone_view
    }

    /// Records the cone pre-pass alone (nothing when it is off), writing
    /// timestamp `query` at its start when given.
    pub fn encode_cone(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        timestamp: Option<(&wgpu::QuerySet, u32)>,
    ) {
        if let Some(cone) = &self.cone {
            cone.encode(encoder, &self.lattice_bind_group, timestamp);
        }
    }

    pub fn write_uniforms(&self, queue: &wgpu::Queue, uniforms: &SceneUniforms) {
        queue.write_buffer(&self.uniforms, 0, bytemuck::bytes_of(uniforms));
    }

    /// Records the scene pass and the blit pass onto `output`, with their
    /// start and end timestamps in `timestamps` when given
    /// (`TIMESTAMP_QUERIES`).
    pub fn encode(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        output: &wgpu::TextureView,
        timestamps: Option<&wgpu::QuerySet>,
    ) {
        // With the cone pre-pass, query 0 is written at its start, so the
        // "scene pass" span covers both passes (TIMESTAMP_QUERIES).
        let has_cone = self.cone.is_some();
        self.encode_cone(encoder, timestamps.map(|q| (q, 0)));
        for (index, (label, target, pipeline, bind_group)) in [
            (
                "scene pass",
                &self.offscreen,
                &self.scene_pipeline,
                &self.scene_bind_group,
            ),
            (
                "blit pass",
                output,
                &self.blit_pipeline,
                &self.blit_bind_group,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let timestamp_writes = timestamps.map(|query_set| wgpu::RenderPassTimestampWrites {
                query_set,
                beginning_of_pass_write_index: (index > 0 || !has_cone).then_some(2 * index as u32),
                end_of_pass_write_index: Some(2 * index as u32 + 1),
            });
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(label),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    // Every pixel is written by the full-screen triangle.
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
            if index == 0 {
                pass.set_bind_group(1, &self.lattice_bind_group, &[]);
            }
            pass.draw(0..3, 0..1); // the full-screen triangle
        }
    }
}

/// The cone pre-pass (march-start-bounds.md): one cone-marched ray per
/// `CONE_BLOCK`² block of the offscreen target, into an `R32Float`
/// texture the scene pass reads its rays' start distances from (`fs_cone`
/// in scene.wgsl). Its bind group 0 holds the uniforms only, not the
/// texture it renders to; group 1 is the lattice.
struct ConePass {
    pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
    view: wgpu::TextureView,
}

impl ConePass {
    fn new(
        device: &wgpu::Device,
        shader: &wgpu::ShaderModule,
        uniforms: &wgpu::Buffer,
        lattice_layout: &wgpu::BindGroupLayout,
        constants: &[(&str, f64)],
        render_size: (u32, u32),
    ) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("cone bind group layout"),
            entries: &[uniform_entry()],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("cone bind group"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        let pipeline = fullscreen_pipeline(
            device,
            "cone",
            shader,
            &[&layout, lattice_layout],
            CONE_FORMAT,
            "fs_cone",
            constants,
        );
        Self {
            pipeline,
            bind_group,
            view: create_cone_texture(device, cone_size(render_size)),
        }
    }

    fn resize(&mut self, device: &wgpu::Device, render_size: (u32, u32)) {
        self.view = create_cone_texture(device, cone_size(render_size));
    }

    fn encode(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        lattice: &wgpu::BindGroup,
        timestamp: Option<(&wgpu::QuerySet, u32)>,
    ) {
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
            timestamp_writes: timestamp.map(|(query_set, index)| wgpu::RenderPassTimestampWrites {
                query_set,
                beginning_of_pass_write_index: Some(index),
                end_of_pass_write_index: None,
            }),
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind_group, &[]);
        pass.set_bind_group(1, lattice, &[]);
        pass.draw(0..3, 0..1);
    }
}

/// The cone texture's size for a render of `render_size`: a texel per
/// block, partial blocks at the edges included.
pub fn cone_size(render_size: (u32, u32)) -> (u32, u32) {
    (
        render_size.0.div_ceil(CONE_BLOCK).max(1),
        render_size.1.div_ceil(CONE_BLOCK).max(1),
    )
}

fn create_cone_texture(device: &wgpu::Device, size: (u32, u32)) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("cone start distances"),
            size: wgpu::Extent3d {
                width: size.0,
                height: size.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: CONE_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

/// Binding 0 of the scene's (and the cone pass's) group 0: the uniforms.
fn uniform_entry() -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

/// Binding 1 of the scene's group 0: the cone texture (`R32Float` is not
/// filterable; it is read with `textureLoad`).
fn cone_texture_entry() -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding: 1,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: false },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}

fn scene_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    uniforms: &wgpu::Buffer,
    cone: &wgpu::TextureView,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("scene bind group"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(cone),
            },
        ],
    })
}

/// A pipeline that draws one full-screen triangle (no vertex buffers; the
/// vertex shader makes the corners from the vertex index) with one color
/// target and no blending; `fragment` is its entry point and `constants`
/// the fragment shader's pipeline-overridable constants.
fn fullscreen_pipeline(
    device: &wgpu::Device,
    name: &str,
    shader: &wgpu::ShaderModule,
    layouts: &[&wgpu::BindGroupLayout],
    format: wgpu::TextureFormat,
    fragment: &str,
    constants: &[(&str, f64)],
) -> wgpu::RenderPipeline {
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(name),
        bind_group_layouts: &layouts.iter().map(|l| Some(*l)).collect::<Vec<_>>(),
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(name),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some(fragment),
            compilation_options: wgpu::PipelineCompilationOptions {
                constants,
                ..Default::default()
            },
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

fn create_offscreen(device: &wgpu::Device, size: (u32, u32)) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("scene offscreen target"),
            size: wgpu::Extent3d {
                width: size.0,
                height: size.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: OFFSCREEN_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

fn blit_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    offscreen: &wgpu::TextureView,
    sampler: &wgpu::Sampler,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("blit bind group"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(offscreen),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uniforms_match_the_wgsl_layout() {
        // WGSL: vec2 + 2 × f32 = 16 bytes, then five vec3s padded to 16.
        assert_eq!(std::mem::size_of::<SceneUniforms>(), 96);
        assert_eq!(std::mem::offset_of!(SceneUniforms, cam_pos), 16);
        assert_eq!(std::mem::offset_of!(SceneUniforms, sun_dir), 80);
    }

    #[test]
    fn offscreen_size_is_never_zero() {
        assert_eq!(offscreen_size((0, 0), 1.0), (1, 1));
        assert_eq!(offscreen_size((1280, 720), 1.0), (1280, 720));
    }

    #[test]
    fn a_retina_window_shades_its_logical_pixels() {
        // The benchmark's window: 1280×720 logical, 2560×1440 physical on
        // the owner's Retina display; 1280×720 shaded either way.
        assert_eq!(render_scale(2.0), 0.5);
        assert_eq!(offscreen_size((2560, 1440), render_scale(2.0)), (1280, 720));
        assert_eq!(offscreen_size((1280, 720), render_scale(1.0)), (1280, 720));
    }

    #[test]
    fn features_are_named() {
        let mut f = Features::ALL;
        assert_eq!(f.disabled_list(), "none");
        f.disable("fog").unwrap();
        f.disable("terrain").unwrap();
        assert_eq!(f.disabled_list(), "terrain,fog");
        assert!(f.disable("clouds").is_err());
        f.disable("shadows").unwrap();
        assert_eq!(f.disabled_list(), "terrain,fog,shadows");
        // Every name is an override in the shader.
        for (name, _) in Features::ALL.constants() {
            assert!(
                SCENE_WGSL.contains(&format!("override {name}: bool")),
                "{name}"
            );
        }
    }

    #[test]
    fn cone_block_matches_the_shader() {
        assert!(SCENE_WGSL.contains(&format!("const CONE_BLOCK: i32 = {CONE_BLOCK};")));
        // A texel per block, partial blocks included.
        assert_eq!(cone_size((1280, 720)), (320, 180));
        assert_eq!(cone_size((1281, 1)), (321, 1));
    }

    #[test]
    fn shaders_parse_and_validate() {
        // naga is wgpu's shader translator; this catches WGSL errors
        // without a GPU.
        for (name, source) in [
            ("terrain.wgsl + scene.wgsl", SCENE_WGSL),
            ("blit.wgsl", include_str!("../shaders/blit.wgsl")),
        ] {
            let module = wgpu::naga::front::wgsl::parse_str(source)
                .unwrap_or_else(|e| panic!("{name}: {e}"));
            wgpu::naga::valid::Validator::new(Default::default(), Default::default())
                .validate(&module)
                .unwrap_or_else(|e| panic!("{name}: {e:?}"));
        }
    }

    /// The march test's compute shader: the scene shader, plus an entry
    /// point that marches every `STRIDE`-th pixel's ray with `march` and
    /// with a reference march on the same geometry (`terrain_height` at
    /// `lod_octaves`, and the forest): steps of `0.05 ×` the height above
    /// the terrain (safe for slopes up to 20; the terrain's steepest is
    /// about 6), or of `0.4 ×` the tree distance (to `TREE_SKIP`) where
    /// that is less, unless the point is above the canopy's top altitude;
    /// not `canopy_free`'s other balls or `tree_skip`, which the march
    /// and the cone pass rest on and this checks.
    /// Per ray: `(march t, march steps, march octaves, reference t)`,
    /// `(start t, restarted, cone pass octaves per pixel, march hit a
    /// tree)` and `(reference hit a tree, shadow origin height, 0, 0)`:
    /// the shadow origin's height above the march's terrain
    /// (`lod_octaves` of the hit), for a terrain hit; 1 otherwise.
    fn march_test_shader() -> String {
        format!(
            "{SCENE_WGSL}\n{}",
            r#"
@group(0) @binding(2) var<storage, read_write> out: array<vec4<f32>>;
const STRIDE: u32 = 4u;

var<private> reference_tree: bool;
fn reference_march(ro: vec3<f32>, rd: vec3<f32>) -> f32 {
    var t = NEAR;
    reference_tree = false;
    if (ro.y > TERRAIN_TOP) {
        if (rd.y >= 0.0) {
            return -1.0;
        }
        t = max(t, (ro.y - TERRAIN_TOP) / -rd.y);
    }
    for (var i = 0; i < 100000; i++) {
        if (t > FAR) {
            return -1.0;
        }
        let p = ro + rd * t;
        if (p.y > TERRAIN_TOP && rd.y >= 0.0) {
            return -1.0;
        }
        let h = terrain_height(p.xz, lod_octaves(t));
        let dy = p.y - h;
        if (dy < HIT_PER_METER * t) {
            return t;
        }
        var step = max(0.05 * dy, 0.01);
        if (FEATURE_TREES && t <= TREE_FAR && p.y < CANOPY_TOP) {
            let d = forest_sdf(p.xz, dy, forest_line(p.xz, h), tree_fade(t)).d;
            if (d < 0.5 * HIT_PER_METER * t) {
                reference_tree = true;
                return t;
            }
            step = min(step, max(0.4 * min(d, TREE_SKIP), 0.01));
        }
        t += step;
    }
    return -2.0;
}

@compute @workgroup_size(8, 8)
fn march_main(@builtin(global_invocation_id) id: vec3<u32>) {
    let cols = u32(u.resolution.x) / STRIDE;
    let rows = u32(u.resolution.y) / STRIDE;
    if (id.x >= cols || id.y >= rows) {
        return;
    }
    let frag = vec2<f32>(id.xy * STRIDE) + vec2<f32>(0.5);
    let ro = u.cam_pos;
    let rd = camera_ray(frag);
    // The cone pre-pass's cost for this pixel's block: its octaves over
    // the block's pixel count (the distance itself is read from the cone
    // pass's texture, start_distance).
    var cone_octaves = 0.0;
    if (FEATURE_CONE) {
        let center = floor(frag / f32(CONE_BLOCK)) * f32(CONE_BLOCK) + vec2<f32>(0.5 * f32(CONE_BLOCK));
        let _c = cone_start(ro, camera_ray(center), cone_delta());
        cone_octaves = march_octaves / f32(CONE_BLOCK * CONE_BLOCK);
    }
    let t0 = start_distance(frag);
    var t = -1.0;
    march_steps = 0;
    march_octaves = 0.0;
    march_restarts = 0;
    march_hit_tree = false;
    if (t0 < FAR) {
        t = march(ro, rd, t0);
    }
    let steps = f32(march_steps);
    let octaves = march_octaves;
    let tree = select(0.0, 1.0, march_hit_tree);
    var lift = 1.0;
    if (t > 0.0 && !march_hit_tree) {
        let o = shadow_origin(ro + rd * t, t);
        lift = o.y - terrain_height(o.xz, lod_octaves(t));
    }
    let r = reference_march(ro, rd);
    let i = 3u * (id.y * cols + id.x);
    out[i] = vec4<f32>(t, steps, octaves, r);
    out[i + 1u] = vec4<f32>(t0, f32(march_restarts), cone_octaves, tree);
    out[i + 2u] = vec4<f32>(select(0.0, 1.0, reference_tree), lift, 0.0, 0.0);
}
"#
        )
    }

    /// Runs `march_test_shader` for `camera` at 1280×720, with the cone
    /// pre-pass (rendered first, by `ScenePasses`) when `cone`: per ray,
    /// every fourth pixel each way, the three `vec4`s `march_test_shader`
    /// describes.
    fn march_rays(gpu: &crate::gpu::Gpu, camera: &Camera, cone: bool) -> Vec<[[f32; 4]; 3]> {
        let (cols, rows) = (1280 / 4, 720 / 4);
        let features = Features {
            cone,
            ..Features::ALL
        };
        let out = scene_compute(
            gpu,
            &march_test_shader(),
            "march_main",
            camera,
            features,
            3 * cols * rows,
            (cols.div_ceil(8), rows.div_ceil(8)),
        );
        out.as_chunks::<3>().0.to_vec()
    }

    /// Runs the compute entry point `entry` of `source` (the scene shader
    /// plus a test's own code) for `camera` at 1280×720 with `features`,
    /// after the cone pre-pass when it is on: group 0 holds the uniforms
    /// (binding 0), the cone texture (1) and an output of `len` `vec4`s
    /// (2); group 1 the lattice. Returns the output.
    fn scene_compute(
        gpu: &crate::gpu::Gpu,
        source: &str,
        entry: &str,
        camera: &Camera,
        features: Features,
        len: u32,
        workgroups: (u32, u32),
    ) -> Vec<[f32; 4]> {
        use wgpu::util::DeviceExt;
        let device = &gpu.device;
        let (w, h) = (1280u32, 720u32);
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(entry),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
        let passes = ScenePasses::new(device, &gpu.queue, OFFSCREEN_FORMAT, (w, h), 1.0, features);
        let uniforms_data = SceneUniforms::new(camera, (w, h), 0.0);
        passes.write_uniforms(&gpu.queue, &uniforms_data);
        let uniforms = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("test uniforms"),
            contents: bytemuck::bytes_of(&uniforms_data),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let size = u64::from(len) * 16;
        let output = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("test output"),
            size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("test readback"),
            size,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let (pipeline, layout0, lattice) = crate::terrain::terrain_compute_pipeline(
            gpu,
            &module,
            entry,
            &[
                crate::terrain::buffer_binding(wgpu::BufferBindingType::Uniform),
                wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: false },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                crate::terrain::buffer_binding(wgpu::BufferBindingType::Storage {
                    read_only: false,
                }),
            ],
            &features.constants(),
        );
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(entry),
            layout: &layout0,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniforms.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(passes.cone_view()),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: output.as_entire_binding(),
                },
            ],
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        passes.encode_cone(&mut encoder, None);
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.set_bind_group(1, &lattice, &[]);
            pass.dispatch_workgroups(workgroups.0, workgroups.1, 1);
        }
        encoder.copy_buffer_to_buffer(&output, 0, &readback, 0, size);
        gpu.queue.submit([encoder.finish()]);
        let slice = readback.slice(..);
        slice.map_async(wgpu::MapMode::Read, |r| r.expect("map the readback"));
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("wait for the GPU");
        let mapped = slice.get_mapped_range().expect("read the readback");
        bytemuck::cast_slice(&mapped).to_vec()
    }

    /// The forest's layout, checked at 64×64 cells and 4,096 points on the
    /// GPU (the scene shader's own functions; scene.wgsl, "The forest"):
    /// (1) the tree hash does not repeat with the lattice texture's period:
    /// cells 256 apart (2.56 km) hold different trees, as they would not if
    /// the hash were the lattice table read unoffset; (2) a tree's foot is
    /// within `TREE_JITTER` of its cell's center, which `tree_skip` rests
    /// on; (3) `forest_sdf`, which reads the 2x2 nearest cells, capped at
    /// `tree_skip`, is never farther than the distance to the trees of the
    /// 6x6 cells around the point (read one by one): the cap holds.
    /// Per invocation: `(hash moved at +256 x, at +256 z, foot offset in
    /// cells, 0)` and `(forest_sdf capped, brute force, y, 0)`.
    #[test]
    fn the_forest_layout_holds() {
        let source = format!(
            "{SCENE_WGSL}\n{}",
            r#"
@group(0) @binding(2) var<storage, read_write> out: array<vec4<f32>>;

@compute @workgroup_size(8, 8)
fn forest_main(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= 64u || id.y >= 64u) {
        return;
    }
    let c = vec2<i32>(id.xy) * vec2<i32>(37, 53) - vec2<i32>(1200, 900);
    let a = tree_cell(c);
    let bx = tree_cell(c + vec2<i32>(256, 0));
    let bz = tree_cell(c + vec2<i32>(0, 256));
    let moved_x = select(0.0, 1.0, any(a != bx));
    let moved_z = select(0.0, 1.0, any(a != bz));
    let tree = tree_at(c, 1.0, vec3<f32>(0.0), vec2<f32>(0.0), 1.0);
    let center = (vec2<f32>(c) + 0.5) * TREE_CELL;
    let offset = max(abs(tree.x - center.x), abs(tree.y - center.y)) / TREE_CELL;

    // A point in the forest (full line), anywhere in a 640 m square, at a
    // height from the ground to above the canopy.
    let r = tree_cell(vec2<i32>(id.xy) + vec2<i32>(7777, -3333));
    let xz = (vec2<f32>(id.xy) + r.xy) * 10.0 - vec2<f32>(3000.0, 1000.0);
    let y = r.z * (TREE_MAX_HEIGHT + 6.0);
    let fast = min(forest_sdf(xz, y, 1.0, 1.0).d, tree_skip(y));
    let w = clearing_noise(xz);
    let base = vec2<i32>(floor(xz / TREE_CELL)) - vec2<i32>(3);
    var brute = 1e9;
    for (var j = 0; j < 6; j++) {
        for (var i = 0; i < 6; i++) {
            let t = tree_at(base + vec2<i32>(i, j), 1.0, w, xz, 1.0);
            let q = vec2<f32>(length(xz - t.xy), y);
            var d = length(q);
            if (t.z > 0.01) {
                d = cone_sdf(q, t.z, TREE_RADIUS * t.z);
            }
            brute = min(brute, d);
        }
    }
    let k = 2u * (id.y * 64u + id.x);
    out[k] = vec4<f32>(moved_x, moved_z, offset, 0.0);
    out[k + 1u] = vec4<f32>(fast, brute, y, 0.0);
}
"#
        );
        let gpu = pollster::block_on(crate::gpu::Gpu::new(crate::gpu::Gpu::instance(), None))
            .expect("this test needs a GPU (the owner's Mac has one)");
        let out = scene_compute(
            &gpu,
            &source,
            "forest_main",
            &Camera::at(0.0, 0.0, 0.0),
            Features::ALL,
            2 * 64 * 64,
            (8, 8),
        );
        let n = out.len() / 2;
        let (mut same_x, mut same_z, mut worst_offset, mut too_far) = (0, 0, 0.0f32, 0);
        let mut worst_excess = f32::NEG_INFINITY;
        for pair in out.as_chunks::<2>().0 {
            let [moved_x, moved_z, offset, _] = pair[0];
            let [fast, brute, _, _] = pair[1];
            same_x += usize::from(moved_x == 0.0);
            same_z += usize::from(moved_z == 0.0);
            worst_offset = worst_offset.max(offset);
            worst_excess = worst_excess.max(fast - brute);
            too_far += usize::from(fast > brute + 1e-3);
        }
        println!(
            "forest layout: {n} cells, same tree 256 cells over {same_x} (x) {same_z} (z); \
             foot offset at most {worst_offset:.3} cells; forest_sdf beyond the brute \
             force at {too_far} of {n} points (worst {worst_excess:.4} m)"
        );
        assert_eq!((same_x, same_z), (0, 0), "trees repeat every 256 cells");
        assert!(
            worst_offset <= 0.2 + 1e-4,
            "a foot {worst_offset} cells off center"
        );
        assert_eq!(too_far, 0, "forest_sdf's cap does not hold");
    }

    /// The march against the reference march at the three screenshot poses
    /// (cheaper-lattice.md, Decisions: chosen for the texture lattice's
    /// landscape; `--pose X,Z,HEADING` with the heading in degrees): how often it **tunnels** (the
    /// reference hits the terrain and the march misses it or stops more
    /// than 1% + 1 m beyond; the thin-ridge pinholes of step 2's notes),
    /// how often it stops **short** (more than 1% + 1 m before the
    /// reference: out of steps, or a hit too early), and its cost in steps
    /// and octave evaluations per ray. Prints the numbers app-mvp.md's
    /// Step notes quote, and pins the tunnelling (step 3a: the
    /// optimisations must not make it noticeably worse).
    #[test]
    fn the_march_matches_a_fine_reference_march() {
        let gpu = pollster::block_on(crate::gpu::Gpu::new(crate::gpu::Gpu::instance(), None))
            .expect("this test needs a GPU (the owner's Mac has one)");
        let poses = [
            ("start", 0.0, 0.0, 0.0f32),
            ("ridge", 0.0, -2000.0, 136.0),
            ("peaks", 3500.0, -5750.0, 131.0),
        ];
        // A quarter of the trees' spacing (scene.wgsl, TREE_CELL).
        const TREE_TOL: f32 = 2.5;
        for cone in [false, true] {
            for (name, x, z, heading) in poses {
                let rays = march_rays(&gpu, &Camera::at(x, z, heading.to_radians()), cone);
                let n = rays.len() as f64;
                let tol = |r: f32| 1.0 + 0.01 * r;
                let (mut tunnel, mut short, mut undecided) = (0usize, 0usize, 0usize);
                let (mut late, mut restarts) = (0usize, 0usize);
                let mut steps: Vec<f64> = Vec::new();
                let (mut octaves, mut cone_octaves) = (0.0f64, 0.0f64);
                // The forest: the reference's tree hits, the march's, the
                // tunnelled rays among the reference's tree hits, the
                // grazes (the march calls a tree hit within about 0.78 of a
                // pixel, HIT_PER_METER * t / TREE_STEP, the reference within
                // 0.31, half of HIT_PER_METER * t: rays that pass a crown between
                // the two stop short of the reference, as the terrain's
                // silhouettes grew in step 3a), and the lowest shadow
                // origin.
                let (mut tree_ref, mut tree_hits, mut tree_tunnel) = (0usize, 0usize, 0usize);
                let mut grazes = 0usize;
                let mut lowest_lift = f32::INFINITY;
                for &[
                    [t, s, o, r],
                    [t0, restarted, co, tree],
                    [r_tree, lift, _, _],
                ] in &rays
                {
                    // A tree hit is tunnelled past more than a quarter of
                    // the trees' spacing beyond the reference's: farther
                    // than about 800 m, 1% + 1 m would exceed the spacing
                    // and miss a ray that went through one crown into the
                    // next.
                    let tol_hit = if r_tree > 0.0 {
                        tol(r).min(TREE_TOL)
                    } else {
                        tol(r)
                    };
                    let tunnelled = r > 0.0 && (t < 0.0 || t > r + tol_hit);
                    if r_tree > 0.0 {
                        tree_ref += 1;
                        tree_tunnel += usize::from(tunnelled);
                    }
                    tree_hits += usize::from(tree > 0.0);
                    if t > 0.0 {
                        lowest_lift = lowest_lift.min(lift);
                    }
                    steps.push(f64::from(s));
                    octaves += f64::from(o);
                    cone_octaves += f64::from(co);
                    restarts += usize::from(restarted > 0.0);
                    // The start distance's own soundness: no ray starts
                    // past the reference's hit (beyond its tolerance).
                    if r > 0.0 && t0 > r + tol(r) {
                        late += 1;
                    }
                    if r == -2.0 {
                        undecided += 1;
                    } else if tunnelled {
                        tunnel += 1;
                    } else if t > 0.0 && (r < 0.0 || t < r - tol(r)) {
                        if tree > 0.0 {
                            grazes += 1;
                        } else {
                            short += 1;
                        }
                    }
                }
                let pct = |k: usize| 100.0 * k as f64 / n;
                let mode = if cone { "cone" } else { "no cone" };
                println!(
                    "march ({mode}) at {name}: {} rays; steps mean {:.1}, p50 {}, p99 {}, \
                     max {}; octaves per ray mean {:.0} march + {:.0} cone pass = {:.0}; \
                     tunnelled {} ({:.3}%), short {} ({:.3}%), started past the hit {}, \
                     restarted {}, reference undecided {}",
                    rays.len(),
                    steps.iter().sum::<f64>() / n,
                    crate::bench::percentile(&steps, 0.5),
                    crate::bench::percentile(&steps, 0.99),
                    crate::bench::percentile(&steps, 1.0),
                    octaves / n,
                    cone_octaves / n,
                    (octaves + cone_octaves) / n,
                    tunnel,
                    pct(tunnel),
                    short,
                    pct(short),
                    late,
                    restarts,
                    undecided,
                );
                println!(
                    "forest ({mode}) at {name}: tree hits {tree_hits} ({:.1}%; reference \
                     {tree_ref}), of which tunnelled {tree_tunnel} ({:.3}% of all rays); \
                     grazes {grazes} ({:.3}%); lowest shadow origin {lowest_lift:.3} m above \
                     the terrain",
                    pct(tree_hits),
                    pct(tree_tunnel),
                    pct(grazes),
                );
                // Step 2's march tunnelled 3, 11 and 5 of these 57,600 rays
                // (0.005%, 0.019%, 0.009%); step 3a's 3, 5 and 10 (the old
                // lattice and poses); with the texture lattice at the new
                // poses, 2, 11 and 9; step 3b's, with the forest, 1, 5 and 7
                // (and no ray into a tree). More than 0.03% would be
                // noticeably worse.
                assert!(
                    pct(tunnel) < 0.03,
                    "{mode} at {name}: {:.3}% of rays tunnelled",
                    pct(tunnel)
                );
                // The cone pre-pass never starts a ray past its surface
                // (march-start-bounds.md, Design, "Soundness").
                assert_eq!(late, 0, "{mode} at {name}: rays started past the hit");
                // A shadow ray never starts inside the terrain
                // (shadow_origin).
                assert!(
                    lowest_lift > 0.0,
                    "{mode} at {name}: a shadow origin {lowest_lift} m below the terrain"
                );
            }
        }
    }

    /// The terrain's soft shadow (`terrain_shadow`) against a long, fine
    /// reference march, at the four screenshot poses: every eighth pixel
    /// each way whose march hits the terrain facing the sun. The
    /// reference takes the same penumbra rule (`SHADOW_K * dy / s`,
    /// smoothstepped) and the same terrain (`shadow_octaves`), in steps of
    /// 5% of the height above the terrain, at least 0.2% of the distance
    /// plus 5 cm, to 20 km or above `TERRAIN_TOP`: what the
    /// shadow would be with no limit on steps or reach. Prints, per pose,
    /// the mean difference, the share of pixels more than 0.1 too bright
    /// or too dark, the shadow's octave evaluations per pixel, and pins
    /// the share too bright (a shadow that ends too soon: app-mvp.md,
    /// Step notes, step 3b).
    #[test]
    fn terrain_shadows_reach_as_far_as_a_long_march() {
        let source = format!(
            "{SCENE_WGSL}\n{}",
            r#"
@group(0) @binding(2) var<storage, read_write> out: array<vec4<f32>>;
const STRIDE: u32 = 8u;

var<private> reference_hard: bool;
fn reference_shadow(o: vec3<f32>, t: f32) -> f32 {
    let oct0 = lod_octaves(t);
    reference_hard = false;
    var res = 1.0;
    var s = 0.0;
    for (var i = 0; i < 200000; i++) {
        let q = o + u.sun_dir * s;
        if (q.y > TERRAIN_TOP || s > 20000.0) {
            break;
        }
        let dy = q.y - terrain_height(q.xz, min(oct0, shadow_octaves(s)));
        if (dy < 0.0) {
            reference_hard = true;
            return 0.0;
        }
        if (s > 0.0) {
            res = min(res, SHADOW_K * dy / s);
        }
        s += max(0.05 * dy, 0.05 + 0.002 * s);
    }
    return smoothstep(0.0, 1.0, res);
}

@compute @workgroup_size(8, 8)
fn shadow_main(@builtin(global_invocation_id) id: vec3<u32>) {
    let cols = u32(u.resolution.x) / STRIDE;
    let rows = u32(u.resolution.y) / STRIDE;
    if (id.x >= cols || id.y >= rows) {
        return;
    }
    let frag = vec2<f32>(id.xy * STRIDE) + vec2<f32>(0.5);
    let ro = u.cam_pos;
    let rd = camera_ray(frag);
    let t = march(ro, rd, start_distance(frag));
    var r = vec4<f32>(-1.0, -1.0, 0.0, 0.0);
    if (t > 0.0 && !march_hit_tree) {
        let p = ro + rd * t;
        let f = terrain_fbm(p.xz, min(lod_octaves(t) + SHADING_EXTRA_OCTAVES, SHADING_MAX_OCTAVES));
        let n = normalize(vec3<f32>(-f.y, 1.0, -f.z));
        if (dot(n, u.sun_dir) > 0.0) {
            let o = shadow_origin(p, t);
            let fast = terrain_shadow(o, t);
            r = vec4<f32>(fast, reference_shadow(o, t), shadow_octaves_used, select(0.0, 1.0, reference_hard));
        }
    }
    out[id.y * cols + id.x] = r;
}
"#
        );
        let gpu = pollster::block_on(crate::gpu::Gpu::new(crate::gpu::Gpu::instance(), None))
            .expect("this test needs a GPU (the owner's Mac has one)");
        let (cols, rows) = (1280 / 8, 720 / 8);
        let poses = [
            ("start", 0.0, 0.0, 0.0f32),
            ("ridge", 0.0, -2000.0, 136.0),
            ("peaks", 3500.0, -5750.0, 131.0),
            ("valley", 1200.0, -900.0, 200.0),
        ];
        for (name, x, z, heading) in poses {
            let out = scene_compute(
                &gpu,
                &source,
                "shadow_main",
                &Camera::at(x, z, heading.to_radians()),
                Features::ALL,
                cols * rows,
                (cols.div_ceil(8), rows.div_ceil(8)),
            );
            let lit: Vec<_> = out.iter().filter(|r| r[0] >= 0.0).collect();
            let n = lit.len().max(1) as f64;
            let mean = lit
                .iter()
                .map(|r| f64::from((r[0] - r[1]).abs()))
                .sum::<f64>()
                / n;
            let bright = lit.iter().filter(|r| r[0] > r[1] + 0.1).count();
            let dark = lit.iter().filter(|r| r[0] < r[1] - 0.1).count();
            let octaves = lit.iter().map(|r| f64::from(r[2])).sum::<f64>() / n;
            let in_shadow = lit.iter().filter(|r| r[1] < 0.5).count();
            let hard = lit.iter().filter(|r| r[3] > 0.0).count();
            println!(
                "shadow at {name}: {} pixels facing the sun, {:.1}% in the reference's shadow \
                 ({:.1}% behind terrain it hits); \
                 mean |difference| {mean:.3}; more than 0.1 too bright {:.2}%, too dark {:.2}%; \
                 octaves per pixel {octaves:.0}",
                lit.len(),
                100.0 * in_shadow as f64 / n,
                100.0 * hard as f64 / n,
                100.0 * bright as f64 / n,
                100.0 * dark as f64 / n,
            );
            assert!(
                (bright as f64) < 0.02 * n,
                "{name}: {:.2}% of pixels lit where the long march finds shadow",
                100.0 * bright as f64 / n
            );
        }
    }
}
