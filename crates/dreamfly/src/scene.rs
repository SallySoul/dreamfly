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
    /// Each ray starts from the previous frame's hit distance, reprojected
    /// (`reprojected_start` in scene.wgsl); off, every ray marches from
    /// the camera.
    pub reprojection: bool,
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
        reprojection: true,
    };

    /// The names `--disable` takes, in order.
    pub const NAMES: [&'static str; 4] = ["terrain", "shading", "fog", "reprojection"];

    /// Turns off the named feature; `Err` for an unknown name.
    pub fn disable(&mut self, name: &str) -> Result<(), String> {
        match name {
            "terrain" => self.terrain = false,
            "shading" => self.shading = false,
            "fog" => self.fog = false,
            "reprojection" => self.reprojection = false,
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
        let off: Vec<&str> = [self.terrain, self.shading, self.fog, self.reprojection]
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
    fn constants(&self) -> [(&'static str, f64); 4] {
        let b = |on: bool| if on { 1.0 } else { 0.0 };
        [
            ("FEATURE_TERRAIN", b(self.terrain)),
            ("FEATURE_SHADING", b(self.shading)),
            ("FEATURE_FOG", b(self.fog)),
            ("FEATURE_REPROJECTION", b(self.reprojection)),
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

/// The format of the hit-distance targets: one `f32` a pixel, meters along
/// the pixel's ray, -1 for the sky. Full precision: a 16-bit float's step
/// at 8 km is 4 m, larger than the margin the start needs near the
/// camera's look-ahead distance.
pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;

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
    /// The previous frame's camera (`ScenePasses::write_uniforms` fills
    /// these and `history`); `history` is 1.0 when the previous frame's
    /// hit distances are valid for this one.
    pub prev_cam_pos: [f32; 3],
    pub history: f32,
    pub prev_right: [f32; 3],
    /// Frames since the history began (the refresh pattern's clock).
    pub frame: f32,
    pub prev_up: [f32; 3],
    pub _p6: f32,
    pub prev_fwd: [f32; 3],
    pub _p7: f32,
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
    /// The hit-distance targets: the scene pass writes `depth[current]`
    /// and reads the other, the previous frame's; `scene_bind_groups[i]`
    /// reads `depth[1 - i]`.
    depth: [wgpu::TextureView; 2],
    scene_bind_groups: [wgpu::BindGroup; 2],
    current: usize,
    /// The last uniforms written, the next frame's previous camera; `None`
    /// before the first frame and after a resize.
    last: Option<SceneUniforms>,
    /// Frames rendered since `last` was `None`.
    frame: u32,
    reprojection: bool,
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
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let scene_pipeline = fullscreen_pipeline(
            device,
            "scene",
            &scene_shader,
            &scene_layout,
            &[OFFSCREEN_FORMAT, DEPTH_FORMAT],
            &features.constants(),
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
            &[output_format],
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
        let depth = [create_depth(device, size), create_depth(device, size)];
        let scene_bind_groups = scene_bind_groups(device, &scene_layout, &uniforms, &depth);
        Self {
            scene_pipeline,
            uniforms,
            scene_layout,
            depth,
            scene_bind_groups,
            current: 0,
            last: None,
            frame: 0,
            reprojection: features.reprojection,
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
        self.depth = [create_depth(device, size), create_depth(device, size)];
        self.scene_bind_groups =
            scene_bind_groups(device, &self.scene_layout, &self.uniforms, &self.depth);
        self.last = None;
    }

    /// Writes this frame's uniforms, with the previous frame's camera
    /// filled in from the last call, and makes the other hit-distance
    /// target this frame's: call it once a frame, before `encode`.
    pub fn write_uniforms(&mut self, queue: &wgpu::Queue, uniforms: &SceneUniforms) {
        let mut u = *uniforms;
        if let Some(last) = self.last.filter(|_| self.reprojection) {
            u.prev_cam_pos = last.cam_pos;
            u.prev_right = last.cam_right;
            u.prev_up = last.cam_up;
            u.prev_fwd = last.cam_fwd;
            u.history = 1.0;
            self.frame += 1;
        } else {
            u.history = 0.0;
            self.frame = 0;
        }
        u.frame = (self.frame % 1_000_000) as f32;
        self.last = Some(u);
        self.current = 1 - self.current;
        queue.write_buffer(&self.uniforms, 0, bytemuck::bytes_of(&u));
    }

    /// This frame's hit-distance target (`DEPTH_FORMAT`), for the
    /// reprojection test.
    #[cfg(test)]
    pub fn depth_view(&self) -> &wgpu::TextureView {
        &self.depth[self.current]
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
        let color = |view| {
            Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                // Every pixel is written by the full-screen triangle.
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })
        };
        let scene_targets = [color(&self.offscreen), color(&self.depth[self.current])];
        let blit_targets = [color(output)];
        for (index, (label, targets, pipeline, bind_group)) in [
            (
                "scene pass",
                &scene_targets[..],
                &self.scene_pipeline,
                &self.scene_bind_groups[self.current],
            ),
            (
                "blit pass",
                &blit_targets[..],
                &self.blit_pipeline,
                &self.blit_bind_group,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let timestamp_writes = timestamps.map(|query_set| wgpu::RenderPassTimestampWrites {
                query_set,
                beginning_of_pass_write_index: Some(2 * index as u32),
                end_of_pass_write_index: Some(2 * index as u32 + 1),
            });
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(label),
                color_attachments: targets,
                timestamp_writes,
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, bind_group, &[]);
            pass.draw(0..3, 0..1); // the full-screen triangle
        }
    }
}

/// A pipeline that draws one full-screen triangle (no vertex buffers; the
/// vertex shader makes the corners from the vertex index) into color
/// targets of `formats`, without blending; `constants` are the fragment
/// shader's pipeline-overridable constants.
fn fullscreen_pipeline(
    device: &wgpu::Device,
    name: &str,
    shader: &wgpu::ShaderModule,
    layout: &wgpu::BindGroupLayout,
    formats: &[wgpu::TextureFormat],
    constants: &[(&str, f64)],
) -> wgpu::RenderPipeline {
    let targets: Vec<Option<wgpu::ColorTargetState>> = formats
        .iter()
        .map(|&format| {
            Some(wgpu::ColorTargetState {
                format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })
        })
        .collect();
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
            targets: &targets,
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

/// A hit-distance target (`DEPTH_FORMAT`) of `size`.
fn create_depth(device: &wgpu::Device, size: (u32, u32)) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("scene hit distance"),
            size: wgpu::Extent3d {
                width: size.0,
                height: size.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

/// The scene pass's two bind groups: `[i]` has the uniforms and reads
/// `depth[1 - i]`, the target the frame before `i`'s wrote.
fn scene_bind_groups(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    uniforms: &wgpu::Buffer,
    depth: &[wgpu::TextureView; 2],
) -> [wgpu::BindGroup; 2] {
    [0, 1].map(|i| {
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
                    resource: wgpu::BindingResource::TextureView(&depth[1 - i]),
                },
            ],
        })
    })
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
        // WGSL: vec2 + 2 × f32 = 16 bytes, then five vec3s padded to 16,
        // then prev_cam_pos with history in its padding, and three more.
        assert_eq!(std::mem::size_of::<SceneUniforms>(), 160);
        assert_eq!(std::mem::offset_of!(SceneUniforms, cam_pos), 16);
        assert_eq!(std::mem::offset_of!(SceneUniforms, sun_dir), 80);
        assert_eq!(std::mem::offset_of!(SceneUniforms, prev_cam_pos), 96);
        assert_eq!(std::mem::offset_of!(SceneUniforms, history), 108);
        assert_eq!(std::mem::offset_of!(SceneUniforms, prev_fwd), 144);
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
    let t = march(ro, rd, NEAR);
    let steps = f32(march_steps);
    let octaves = march_octaves;
    out[id.y * cols + id.x] = vec4<f32>(t, steps, octaves, reference_march(ro, rd));
}
"#
        )
    }

    /// Runs `march_test_shader` for `camera` at 1280×720: one `[march t,
    /// steps, octaves, reference t]` per ray, every fourth pixel each way.
    fn march_rays(gpu: &crate::gpu::Gpu, camera: &Camera) -> Vec<[f32; 4]> {
        use wgpu::util::DeviceExt;
        let device = &gpu.device;
        let (w, h) = (1280u32, 720u32);
        let (cols, rows) = (w / 4, h / 4);
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("march test"),
            source: wgpu::ShaderSource::Wgsl(march_test_shader().into()),
        });
        let uniforms = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("march test uniforms"),
            contents: bytemuck::bytes_of(&SceneUniforms::new(camera, (w, h), 0.0)),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let size = u64::from(cols * rows) * 16;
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
            compilation_options: Default::default(),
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
                    binding: 2,
                    resource: output.as_entire_binding(),
                },
            ],
        });
        let mut encoder = device.create_command_encoder(&Default::default());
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
        for (name, x, z) in poses {
            let rays = march_rays(&gpu, &Camera::at(x, z, 0.0));
            let n = rays.len() as f64;
            let tol = |r: f32| 1.0 + 0.01 * r;
            let (mut tunnel, mut short, mut undecided) = (0usize, 0usize, 0usize);
            let mut steps: Vec<f64> = Vec::new();
            let mut octaves = 0.0f64;
            for &[t, s, o, r] in &rays {
                steps.push(f64::from(s));
                octaves += f64::from(o);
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
                "march at {name}: {} rays; steps mean {:.1}, p50 {}, p99 {}, max {}; \
                 octaves per ray mean {:.0}; tunnelled {} ({:.3}%), short {} ({:.3}%), \
                 reference undecided {}",
                rays.len(),
                steps.iter().sum::<f64>() / n,
                crate::bench::percentile(&steps, 0.5),
                crate::bench::percentile(&steps, 0.99),
                crate::bench::percentile(&steps, 1.0),
                octaves / n,
                tunnel,
                pct(tunnel),
                short,
                pct(short),
                undecided,
            );
            // Step 2's march tunnelled 3, 11 and 5 of these 57,600 rays
            // (0.005%, 0.019%, 0.009%); step 3a's 3, 5 and 10. More than
            // 0.03% would be noticeably worse.
            assert!(
                pct(tunnel) < 0.03,
                "{name}: {:.3}% of rays tunnelled",
                pct(tunnel)
            );
        }
    }

    /// The reprojection test's compute shader: the march test's shader,
    /// plus an entry point that marches every `STRIDE`-th pixel's ray of
    /// the second frame three ways: from `reprojected_start` (reading the
    /// first frame's hit distances), from the camera, and by the reference
    /// march. Per ray, two `vec4`s: `(reprojected t, its steps, its
    /// fallbacks, its start)` and `(plain t, plain steps, reference t, 0)`.
    fn reprojection_test_shader() -> String {
        format!(
            "{}\n{}",
            march_test_shader(),
            r#"
@compute @workgroup_size(8, 8)
fn reproject_main(@builtin(global_invocation_id) id: vec3<u32>) {
    let cols = u32(u.resolution.x) / STRIDE;
    let rows = u32(u.resolution.y) / STRIDE;
    if (id.x >= cols || id.y >= rows) {
        return;
    }
    let frag = vec2<f32>(id.xy * STRIDE) + vec2<f32>(0.5);
    let ro = u.cam_pos;
    let rd = camera_ray(frag);
    let start = reprojected_start(ro, rd, frag);
    let t = march(ro, rd, start);
    let a = vec4<f32>(t, f32(march_steps), f32(march_fallbacks), start);
    let t0 = march(ro, rd, NEAR);
    let b = vec4<f32>(t0, f32(march_steps), reference_march(ro, rd), 0.0);
    let i = id.y * cols + id.x;
    out[2u * i] = a;
    out[2u * i + 1u] = b;
}
"#
        )
    }

    /// Renders `path` with the scene passes, frame after frame (each
    /// reprojecting the last), then runs `reprojection_test_shader` for `second` with
    /// `REPROJECT_BACKOFF = backoff`: one `[a, b]` per ray (the shader's
    /// two `vec4`s), every fourth pixel each way, at 1280×720.
    fn reprojection_rays(
        gpu: &crate::gpu::Gpu,
        path: &[Camera],
        second: &Camera,
        backoff: f64,
    ) -> Vec<[[f32; 4]; 2]> {
        use wgpu::util::DeviceExt;
        let device = &gpu.device;
        let (w, h) = (1280u32, 720u32);
        let (cols, rows) = (w / 4, h / 4);
        // The first frame, rendered as the app renders it.
        let mut passes = ScenePasses::new(device, OFFSCREEN_FORMAT, (w, h), 1.0, Features::ALL);
        let target = create_offscreen(device, (w, h));
        for camera in path {
            passes.write_uniforms(&gpu.queue, &SceneUniforms::new(camera, (w, h), 0.0));
            let mut encoder = device.create_command_encoder(&Default::default());
            passes.encode(&mut encoder, &target, None);
            gpu.queue.submit([encoder.finish()]);
        }
        let first = path.last().expect("at least one frame");
        // The second frame's uniforms, with the first's camera as the
        // previous one (what write_uniforms does).
        let a = SceneUniforms::new(first, (w, h), 0.0);
        let mut b = SceneUniforms::new(second, (w, h), 0.0);
        b.prev_cam_pos = a.cam_pos;
        b.prev_right = a.cam_right;
        b.prev_up = a.cam_up;
        b.prev_fwd = a.cam_fwd;
        b.history = 1.0;
        b.frame = path.len() as f32;
        let uniforms = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("reprojection test uniforms"),
            contents: bytemuck::bytes_of(&b),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("reprojection test"),
            source: wgpu::ShaderSource::Wgsl(reprojection_test_shader().into()),
        });
        let size = u64::from(cols * rows) * 32;
        let output = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("reprojection test output"),
            size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("reprojection test readback"),
            size,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let refresh: f64 = std::env::var("DREAMFLY_REFRESH")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(8.0);
        let env = |name: &str, default: f64| {
            std::env::var(name)
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(default)
        };
        let constants = [
            ("REPROJECT_BACKOFF", backoff),
            ("REPROJECT_REFRESH", refresh),
            ("REPROJECT_CHECKS", env("DREAMFLY_CHECKS", 10.0)),
            ("REPROJECT_CHECK_STEP", env("DREAMFLY_CHECK_STEP", 0.5)),
        ];
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("reprojection test"),
            layout: None,
            module: &module,
            entry_point: Some("reproject_main"),
            compilation_options: wgpu::PipelineCompilationOptions {
                constants: &constants,
                ..Default::default()
            },
            cache: None,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("reprojection test"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniforms.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(passes.depth_view()),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: output.as_entire_binding(),
                },
            ],
        });
        let mut encoder = device.create_command_encoder(&Default::default());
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
        let flat: &[[f32; 4]] = bytemuck::cast_slice(&mapped);
        flat.as_chunks::<2>().0.to_vec()
    }

    /// The reprojected start against the reference march, at the three
    /// poses, for a frame of the benchmark's flight (1/30 s at 80 m/s),
    /// the same while turning at the highest yaw rate, and a hitch of
    /// 0.1 s while turning: how often a ray **tunnels** with the
    /// reprojected start (as the march test counts it) beyond what the
    /// march from the camera already does, its steps against the march
    /// from the camera, and how often the start was below the terrain
    /// (the fallback); and the same after 1 s of rendered flight, so
    /// pinholes that persist from frame to frame count. Prints the numbers
    /// the reprojection proposal quotes, and pins the tunnelling under
    /// 0.04% (the march from the camera stays under the march test's
    /// 0.03%; reprojection's worst case, a 0.1 s hitch at the ridge pose,
    /// is 0.035%: the proposal's Validation, a bound for the owner).
    ///
    /// For tuning, environment variables (read by this test only):
    /// `DREAMFLY_BACKOFFS=0.9,0.8` sweeps `REPROJECT_BACKOFF`;
    /// `DREAMFLY_REFRESH`, `DREAMFLY_CHECKS` and `DREAMFLY_CHECK_STEP` set
    /// the measured frame's overrides (the frames before it use the
    /// shader's); `DREAMFLY_SWEEP` reports without failing;
    /// `DREAMFLY_DUMP` prints each tunnelled ray.
    #[test]
    fn the_reprojected_start_does_not_tunnel_more() {
        let gpu = pollster::block_on(crate::gpu::Gpu::new(crate::gpu::Gpu::instance(), None))
            .expect("this test needs a GPU (the owner's Mac has one)");
        let poses = [
            ("start", 0.0, 0.0),
            ("ridge", 0.0, 5000.0),
            ("peaks", -5000.0, 11000.0),
        ];
        let backoffs: Vec<f64> = std::env::var("DREAMFLY_BACKOFFS")
            .ok()
            .map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect())
            .unwrap_or_else(|| vec![0.9]);
        // (name, frames rendered before, dt, steer): steer 1.0 is the
        // highest yaw rate. The 30-frame flights show whether pinholes
        // (rays that tunnelled) persist from frame to frame.
        let motions = [
            ("straight 1/30 s", 1, 1.0 / 30.0, 0.0),
            ("turning 1/30 s", 1, 1.0 / 30.0, 1.0),
            ("turning 0.1 s", 1, 0.1, 1.0),
            ("straight, after 1 s", 30, 1.0 / 30.0, 0.0),
            ("turning, after 1 s", 30, 1.0 / 30.0, 1.0),
        ];
        for backoff in backoffs {
            for (name, x, z) in poses {
                for (motion, frames, dt, steer) in motions {
                    let mut camera = Camera::at(x, z, 0.0);
                    camera.yaw_rate = -crate::camera::MAX_YAW_RATE * steer;
                    let mut path = vec![camera];
                    for _ in 1..frames {
                        camera.advance(crate::bench::SPEED, dt, steer);
                        path.push(camera);
                    }
                    camera.advance(crate::bench::SPEED, dt, steer);
                    let rays = reprojection_rays(&gpu, &path, &camera, backoff);
                    let n = rays.len() as f64;
                    let tol = |r: f32| 1.0 + 0.01 * r;
                    let tunnels = |t: f32, r: f32| r > 0.0 && (t < 0.0 || t > r + tol(r));
                    let (mut tunnel, mut tunnel_plain, mut fallbacks, mut started) =
                        (0usize, 0usize, 0usize, 0usize);
                    let (mut steps, mut steps_plain) = (Vec::new(), Vec::new());
                    for &[[t, s, f, start], [t0, s0, r, _]] in &rays {
                        steps.push(f64::from(s));
                        steps_plain.push(f64::from(s0));
                        tunnel += usize::from(tunnels(t, r));
                        if tunnels(t, r) && std::env::var("DREAMFLY_DUMP").is_ok() {
                            println!(
                                "  tunnel: start {start:.1} t {t:.1} ref {r:.1} plain {t0:.1} fallback {f}"
                            );
                        }
                        tunnel_plain += usize::from(tunnels(t0, r));
                        fallbacks += usize::from(f > 0.0);
                        started += usize::from(start > NEAR_FOR_TEST && f == 0.0);
                    }
                    let mean = |v: &[f64]| v.iter().sum::<f64>() / n;
                    let pct = |k: usize| 100.0 * k as f64 / n;
                    println!(
                        "reprojection, backoff {backoff}, {name}, {motion}: steps mean {:.1} \
                         (from the camera {:.1}; {:.0}%), p99 {} ({}); started late {:.1}%, \
                         fell back {:.2}%; tunnelled {} ({:.3}%; from the camera {})",
                        mean(&steps),
                        mean(&steps_plain),
                        100.0 * mean(&steps) / mean(&steps_plain),
                        crate::bench::percentile(&steps, 0.99),
                        crate::bench::percentile(&steps_plain, 0.99),
                        pct(started),
                        pct(fallbacks),
                        tunnel,
                        pct(tunnel),
                        tunnel_plain,
                    );
                    assert!(
                        pct(tunnel) < 0.04 || std::env::var("DREAMFLY_SWEEP").is_ok(),
                        "{name}, {motion}, backoff {backoff}: {:.3}% of rays tunnelled",
                        pct(tunnel)
                    );
                }
            }
        }
    }

    /// scene.wgsl's NEAR, the start of a ray with no reprojected start.
    const NEAR_FOR_TEST: f32 = 0.5;
}
