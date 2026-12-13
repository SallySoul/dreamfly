//! The scene and blit passes: the scene uniforms, the offscreen target the
//! scene shader draws into, and the upscale onto the output
//! (app-mvp.md, Design, "Frame", passes 1 and 2; the egui pass is
//! `ui.rs`).

use crate::camera::Camera;
use bytemuck::{Pod, Zeroable};

/// The offscreen target's size as a fraction of the output's, per axis.
/// A constant in the MVP; step 3 chooses it to meet the frame budget
/// (app-mvp.md, Performance). 1.0 until then.
pub const RENDER_SCALE: f32 = 1.0;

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
pub fn offscreen_size(size: (u32, u32)) -> (u32, u32) {
    let scale = |n: u32| ((n as f32 * RENDER_SCALE).round() as u32).max(1);
    (scale(size.0), scale(size.1))
}

/// The scene pass into an offscreen texture, then the blit pass onto an
/// output view of `output_format` (the window's surface, or the
/// screenshot's texture).
pub struct ScenePasses {
    scene_pipeline: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    scene_bind_group: wgpu::BindGroup,
    blit_pipeline: wgpu::RenderPipeline,
    blit_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    offscreen: wgpu::TextureView,
    offscreen_size: (u32, u32),
    blit_bind_group: wgpu::BindGroup,
}

impl ScenePasses {
    pub fn new(
        device: &wgpu::Device,
        output_format: wgpu::TextureFormat,
        output_size: (u32, u32),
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
        let scene_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("scene bind group"),
            layout: &scene_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        let scene_pipeline = fullscreen_pipeline(
            device,
            "scene",
            &scene_shader,
            &scene_layout,
            OFFSCREEN_FORMAT,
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
        let blit_pipeline =
            fullscreen_pipeline(device, "blit", &blit_shader, &blit_layout, output_format);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("blit sampler (bilinear)"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let size = offscreen_size(output_size);
        let offscreen = create_offscreen(device, size);
        let blit_bind_group = blit_bind_group(device, &blit_layout, &offscreen, &sampler);
        Self {
            scene_pipeline,
            uniforms,
            scene_bind_group,
            blit_pipeline,
            blit_layout,
            sampler,
            offscreen,
            offscreen_size: size,
            blit_bind_group,
        }
    }

    /// The size the scene renders at; `SceneUniforms::resolution` is this.
    pub fn render_size(&self) -> (u32, u32) {
        self.offscreen_size
    }

    /// Re-creates the offscreen target when the output's size changes.
    pub fn resize(&mut self, device: &wgpu::Device, output_size: (u32, u32)) {
        let size = offscreen_size(output_size);
        if size == self.offscreen_size {
            return;
        }
        self.offscreen = create_offscreen(device, size);
        self.offscreen_size = size;
        self.blit_bind_group =
            blit_bind_group(device, &self.blit_layout, &self.offscreen, &self.sampler);
    }

    pub fn write_uniforms(&self, queue: &wgpu::Queue, uniforms: &SceneUniforms) {
        queue.write_buffer(&self.uniforms, 0, bytemuck::bytes_of(uniforms));
    }

    /// Records the scene pass and the blit pass onto `output`.
    pub fn encode(&self, encoder: &mut wgpu::CommandEncoder, output: &wgpu::TextureView) {
        for (label, target, pipeline, bind_group) in [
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
        ] {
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
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, bind_group, &[]);
            pass.draw(0..3, 0..1); // the full-screen triangle
        }
    }
}

/// A pipeline that draws one full-screen triangle (no vertex buffers; the
/// vertex shader makes the corners from the vertex index) with one color
/// target and no blending.
fn fullscreen_pipeline(
    device: &wgpu::Device,
    name: &str,
    shader: &wgpu::ShaderModule,
    layout: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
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
            compilation_options: Default::default(),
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
        assert_eq!(offscreen_size((0, 0)), (1, 1));
        assert_eq!(
            offscreen_size((1280, 720)),
            (
                (1280.0 * RENDER_SCALE).round() as u32,
                (720.0 * RENDER_SCALE).round() as u32
            )
        );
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
}
