//! Compute passes over the scene shader: the way to evaluate the shader's
//! own WGSL functions from Rust. The scene shader (`scene::SCENE_WGSL`) is
//! compiled with an extra compute entry point appended to it, never one in
//! `scene.wgsl` itself, so the render path is not touched. The GPU tests
//! (the march, the forest, the shadows) and `--figures` (report-figures.md,
//! "The figures subcommand"; the march figure's traced copy of `march`) use
//! it.

use crate::camera::Camera;
use crate::scene::{Features, OFFSCREEN_FORMAT, ScenePasses, SceneUniforms};
use crate::terrain;

/// Runs the compute entry point `entry` of `source` (the scene shader
/// plus a test's or a figure's own code) for `camera` at 1280×720 with `features`,
/// after the cone pre-pass when it is on: group 0 holds the uniforms
/// (binding 0), the cone texture (1) and an output of `len` `vec4`s
/// (2); group 1 the lattice. Returns the output.
pub fn scene_compute(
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
        label: Some("compute uniforms"),
        contents: bytemuck::bytes_of(&uniforms_data),
        usage: wgpu::BufferUsages::UNIFORM,
    });
    let size = u64::from(len) * 16;
    let output = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("compute output"),
        size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("compute readback"),
        size,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let (pipeline, layout0, lattice) = terrain::terrain_compute_pipeline(
        gpu,
        &module,
        entry,
        &[
            terrain::buffer_binding(wgpu::BufferBindingType::Uniform),
            wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: false },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            terrain::buffer_binding(wgpu::BufferBindingType::Storage { read_only: false }),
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
