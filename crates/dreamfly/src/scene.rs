//! The scene and blit passes: the scene uniforms, the offscreen target the
//! scene shader draws into, and the upscale onto the output
//! (app-mvp.md, Design, "Frame", passes 1 and 2; the egui pass is
//! `ui.rs`).

use crate::camera::Camera;
use crate::start::{StartMode, StartPass};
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
    };

    /// The names `--disable` takes, in order.
    pub const NAMES: [&'static str; 3] = ["terrain", "shading", "fog"];

    /// Turns off the named feature; `Err` for an unknown name.
    pub fn disable(&mut self, name: &str) -> Result<(), String> {
        match name {
            "terrain" => self.terrain = false,
            "shading" => self.shading = false,
            "fog" => self.fog = false,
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
        let off: Vec<&str> = [self.terrain, self.shading, self.fog]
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
    fn constants(&self) -> [(&'static str, f64); 3] {
        let b = |on: bool| if on { 1.0 } else { 0.0 };
        [
            ("FEATURE_TERRAIN", b(self.terrain)),
            ("FEATURE_SHADING", b(self.shading)),
            ("FEATURE_FOG", b(self.fog)),
        ]
    }
}

/// GPU timestamps of a frame's passes, where the adapter supports
/// `TIMESTAMP_QUERY`: the scene pass writes queries 0 (start) and 1 (end),
/// the blit pass 2 and 3 (`bench.rs` says which spans it reports).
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
    /// 1 when the camera is above the bounding mesh (start.rs).
    pub mesh_above: f32,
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
    start: StartPass,
    scene_pipeline: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    scene_bind_group: wgpu::BindGroup,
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
        output_format: wgpu::TextureFormat,
        output_size: (u32, u32),
        render_scale: f32,
        features: Features,
    ) -> Self {
        Self::with_start(
            device,
            output_format,
            output_size,
            render_scale,
            features,
            StartMode::from_env(),
        )
    }

    /// As `new`, with the start pass's mode given.
    pub fn with_start(
        device: &wgpu::Device,
        output_format: wgpu::TextureFormat,
        output_size: (u32, u32),
        render_scale: f32,
        features: Features,
        mode: StartMode,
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
        let constants = scene_constants(features, mode);
        let render_size = offscreen_size(output_size, render_scale);
        let start = StartPass::new(
            device,
            mode,
            render_size,
            &scene_shader,
            &uniforms,
            &constants,
        );
        let scene_layout = scene_bind_group_layout(device);
        let scene_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("scene bind group"),
            layout: &scene_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniforms.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(start.view()),
                },
            ],
        });
        let scene_pipeline = fullscreen_pipeline(
            device,
            "scene",
            &scene_shader,
            &scene_layout,
            OFFSCREEN_FORMAT,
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
            &blit_layout,
            output_format,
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

        let size = offscreen_size(output_size, render_scale);
        let offscreen = create_offscreen(device, size);
        let blit_bind_group = blit_bind_group(device, &blit_layout, &offscreen, &sampler);
        Self {
            start,
            scene_pipeline,
            uniforms,
            scene_bind_group,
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
    }

    /// Before a frame: the start pass's update (start.rs: the bounding
    /// mesh is rebuilt when the camera has moved far enough), then the
    /// scene's uniforms for `camera` at `time`.
    pub fn prepare(&mut self, queue: &wgpu::Queue, camera: &Camera, time: f32) {
        let size = self.render_size();
        self.start.update(queue, camera, size);
        let mut uniforms = SceneUniforms::new(camera, size, time);
        uniforms.mesh_above = self.start.mesh_above;
        queue.write_buffer(&self.uniforms, 0, bytemuck::bytes_of(&uniforms));
    }

    /// The start pass (start.rs).
    pub fn start(&self) -> &StartPass {
        &self.start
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
        // With a start pass, query 0 is written at its start, so the
        // "scene pass" span covers both passes.
        let has_start = self.start.mode != StartMode::None;
        if has_start {
            self.start.encode(encoder, timestamps.map(|q| (q, 0)));
        }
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
                beginning_of_pass_write_index: (index > 0 || !has_start)
                    .then_some(2 * index as u32),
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
            pass.draw(0..3, 0..1); // the full-screen triangle
        }
    }
}

/// The scene pipeline's pipeline-overridable constants.
fn scene_constants(features: Features, mode: StartMode) -> Vec<(&'static str, f64)> {
    let mut c = features.constants().to_vec();
    c.push(("START_MODE", mode.constant()));
    c
}

/// The scene shader's bindings: the uniforms and the start distances.
fn scene_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("scene bind group layout"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT | wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT | wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: false },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
        ],
    })
}

/// A pipeline that draws one full-screen triangle (no vertex buffers; the
/// vertex shader makes the corners from the vertex index) with one color
/// target and no blending; `constants` are the fragment shader's
/// pipeline-overridable constants.
fn fullscreen_pipeline(
    device: &wgpu::Device,
    name: &str,
    shader: &wgpu::ShaderModule,
    layout: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
    constants: &[(&str, f64)],
) -> wgpu::RenderPipeline {
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(name),
        bind_group_layouts: &[Some(layout)],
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
            entry_point: Some("fs_main"),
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
        assert!(f.disable("trees").is_err());
        // Every name is an override in the shader.
        for (name, _) in Features::ALL.constants() {
            assert!(
                SCENE_WGSL.contains(&format!("override {name}: bool")),
                "{name}"
            );
        }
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
    /// with a reference march whose steps are `0.05 ×` the height above
    /// the terrain (safe for slopes up to 20; the terrain's steepest is
    /// about 6), on the same geometry (`terrain_height` at `lod_octaves`).
    /// Per ray: `(march t, march steps, march octaves, reference t)`.
    fn march_test_shader() -> String {
        format!(
            "{SCENE_WGSL}\n{}",
            r#"
@group(0) @binding(2) var<storage, read_write> out: array<vec4<f32>>;
const STRIDE: u32 = 4u;

fn reference_march(ro: vec3<f32>, rd: vec3<f32>) -> f32 {
    var t = NEAR;
    if (ro.y > TERRAIN_TOP) {
        if (rd.y >= 0.0) {
            return -1.0;
        }
        t = max(t, (ro.y - TERRAIN_TOP) / -rd.y);
    }
    for (var i = 0; i < 60000; i++) {
        if (t > FAR) {
            return -1.0;
        }
        let p = ro + rd * t;
        if (p.y > TERRAIN_TOP && rd.y >= 0.0) {
            return -1.0;
        }
        let dy = p.y - terrain_height(p.xz, lod_octaves(t));
        if (dy < HIT_PER_METER * t) {
            return t;
        }
        t += max(0.05 * dy, 0.01);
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
    // The cone pre-pass's cost for this pixel's block (one ray per
    // START_BLOCK x START_BLOCK pixels): its octaves over the block's
    // pixel count.
    var start_octaves = 0.0;
    if (START_MODE == 2) {
        let center = floor(frag / f32(START_BLOCK)) * f32(START_BLOCK) + vec2<f32>(0.5 * f32(START_BLOCK));
        let _c = cone_start(ro, camera_ray(center), cone_delta());
        start_octaves = march_octaves / f32(START_BLOCK * START_BLOCK);
    }
    let t0 = start_distance(frag);
    var t = -1.0;
    march_steps = 0;
    march_octaves = 0.0;
    march_restarts = 0;
    if (t0 < FAR) {
        t = march(ro, rd, t0);
    }
    let steps = f32(march_steps);
    let octaves = march_octaves;
    let i = 2u * (id.y * cols + id.x);
    out[i] = vec4<f32>(t, steps, octaves, reference_march(ro, rd));
    out[i + 1u] = vec4<f32>(t0, f32(march_restarts), start_octaves, 0.0);
}
"#
        )
    }

    /// Runs `march_test_shader` for `camera` at 1280×720 with start mode
    /// `mode` (the start pass rendered first): per ray, every fourth pixel
    /// each way, `[march t, steps, octaves, reference t]` and `[start t,
    /// restarted, start pass octaves per pixel, 0]`.
    fn march_rays(gpu: &crate::gpu::Gpu, camera: &Camera, mode: StartMode) -> Vec<[[f32; 4]; 2]> {
        use wgpu::util::DeviceExt;
        let device = &gpu.device;
        let (w, h) = (1280u32, 720u32);
        let (cols, rows) = (w / 4, h / 4);
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("march test"),
            source: wgpu::ShaderSource::Wgsl(march_test_shader().into()),
        });
        let mut passes =
            ScenePasses::with_start(device, OFFSCREEN_FORMAT, (w, h), 1.0, Features::ALL, mode);
        passes.prepare(&gpu.queue, camera, 0.0);
        let mut uniforms_data = SceneUniforms::new(camera, (w, h), 0.0);
        uniforms_data.mesh_above = passes.start().mesh_above;
        let uniforms = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("march test uniforms"),
            contents: bytemuck::bytes_of(&uniforms_data),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let size = u64::from(cols * rows) * 32;
        let output = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("march test output"),
            size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("march test readback"),
            size,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("march test"),
            layout: None,
            module: &module,
            entry_point: Some("march_main"),
            compilation_options: wgpu::PipelineCompilationOptions {
                constants: &scene_constants(Features::ALL, mode),
                ..Default::default()
            },
            cache: None,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("march test"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniforms.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(passes.start().view()),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: output.as_entire_binding(),
                },
            ],
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        passes.start().encode(&mut encoder, None);
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.dispatch_workgroups(cols.div_ceil(8), rows.div_ceil(8), 1);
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

    /// The march against the reference march at the owner's three poses
    /// (app-mvp.md, Step notes, step 2): how often it **tunnels** (the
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
            ("start", 0.0, 0.0),
            ("ridge", 0.0, 5000.0),
            ("peaks", -5000.0, 11000.0),
        ];
        for mode in [StartMode::None, StartMode::Mesh, StartMode::Cone] {
            for (name, x, z) in poses {
                let rays = march_rays(&gpu, &Camera::at(x, z, 0.0), mode);
                let n = rays.len() as f64;
                let tol = |r: f32| 1.0 + 0.01 * r;
                let (mut tunnel, mut short, mut undecided) = (0usize, 0usize, 0usize);
                let (mut late, mut restarts) = (0usize, 0usize);
                let mut steps: Vec<f64> = Vec::new();
                let (mut octaves, mut start_octaves) = (0.0f64, 0.0f64);
                for &[[t, s, o, r], [t0, restarted, so, _]] in &rays {
                    steps.push(f64::from(s));
                    octaves += f64::from(o);
                    start_octaves += f64::from(so);
                    restarts += usize::from(restarted > 0.0);
                    // The start bound's own soundness: no start past the
                    // reference's hit (beyond its tolerance).
                    if r > 0.0 && t0 > r + tol(r) {
                        late += 1;
                    }
                    if r == -2.0 {
                        undecided += 1;
                    } else if r > 0.0 && (t < 0.0 || t > r + tol(r)) {
                        tunnel += 1;
                    } else if t > 0.0 && (r < 0.0 || t < r - tol(r)) {
                        short += 1;
                    }
                }
                let pct = |k: usize| 100.0 * k as f64 / n;
                println!(
                    "march ({mode:?}) at {name}: {} rays; steps mean {:.1}, p50 {}, p99 {}, \
                     max {}; octaves per ray mean {:.0} march + {:.0} start pass = {:.0}; \
                     tunnelled {} ({:.3}%), short {} ({:.3}%), started past the hit {}, \
                     restarted {}, reference undecided {}",
                    rays.len(),
                    steps.iter().sum::<f64>() / n,
                    crate::bench::percentile(&steps, 0.5),
                    crate::bench::percentile(&steps, 0.99),
                    crate::bench::percentile(&steps, 1.0),
                    octaves / n,
                    start_octaves / n,
                    (octaves + start_octaves) / n,
                    tunnel,
                    pct(tunnel),
                    short,
                    pct(short),
                    late,
                    restarts,
                    undecided,
                );
                // Step 2's march tunnelled 3, 11 and 5 of these 57,600 rays
                // (0.005%, 0.019%, 0.009%); step 3a's 3, 5 and 10. More than
                // 0.03% would be noticeably worse.
                assert!(
                    pct(tunnel) < 0.03,
                    "{mode:?} at {name}: {:.3}% of rays tunnelled",
                    pct(tunnel)
                );
            }
        }
    }
}
