//! `--screenshot`: renders the scene at a pose (the camera's start pose by
//! default, or `--pose X,Z,HEADING`) into an offscreen 1280×720 texture, with no window and no egui panel, and
//! writes it as a PNG (app-mvp.md, Validation, "The look").

use crate::camera::Camera;
use crate::gpu::Gpu;
use crate::scene::{Features, ScenePasses, SceneUniforms};
use std::path::Path;

/// The screenshot size, the same as the benchmark's window (app-mvp.md,
/// Goals).
pub const SIZE: (u32, u32) = (1280, 720);

/// sRGB, so the PNG's bytes are what a window would show.
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

/// Renders `camera`'s view and writes it to `path` as a PNG.
pub fn capture(path: &Path, camera: &Camera) -> Result<(), String> {
    let gpu = pollster::block_on(Gpu::new(Gpu::instance(), None))?;
    let pixels = render_flight(&gpu, std::slice::from_ref(camera), Features::ALL)?;
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("could not create {}: {e}", dir.display()))?;
    }
    write_png(path, SIZE, &pixels)
}

/// Renders `cameras`' frames in order, each reprojecting the one before
/// (when `features` has reprojection), and reads the last back as tightly
/// packed RGBA8 rows. One camera is a screenshot without history.
pub fn render_flight(gpu: &Gpu, cameras: &[Camera], features: Features) -> Result<Vec<u8>, String> {
    let (width, height) = SIZE;
    let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("screenshot target"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut passes = ScenePasses::new(&gpu.device, FORMAT, SIZE, 1.0, features);
    let (last, before) = cameras.split_last().ok_or("no camera to render")?;
    for camera in before {
        passes.write_uniforms(
            &gpu.queue,
            &SceneUniforms::new(camera, passes.render_size(), 0.0),
        );
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        passes.encode(&mut encoder, &view, None);
        gpu.queue.submit([encoder.finish()]);
    }
    passes.write_uniforms(
        &gpu.queue,
        &SceneUniforms::new(last, passes.render_size(), 0.0),
    );

    // Rows in a texture-to-buffer copy are padded to 256 bytes.
    let row = width * 4;
    let padded_row =
        row.div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("screenshot readback"),
        size: u64::from(padded_row) * u64::from(height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = gpu
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("screenshot"),
        });
    passes.encode(&mut encoder, &view, None);
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &target,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded_row),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    gpu.queue.submit([encoder.finish()]);

    let slice = buffer.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    gpu.device
        .poll(wgpu::PollType::wait_indefinitely())
        .map_err(|e| format!("waiting for the GPU failed: {e}"))?;
    rx.recv()
        .map_err(|e| format!("the readback never finished: {e}"))?
        .map_err(|e| format!("could not map the readback buffer: {e}"))?;

    let mapped = slice
        .get_mapped_range()
        .map_err(|e| format!("could not read the readback buffer: {e}"))?;
    let mut pixels = Vec::with_capacity((row * height) as usize);
    for y in 0..height as usize {
        let start = y * padded_row as usize;
        pixels.extend_from_slice(&mapped[start..start + row as usize]);
    }
    drop(mapped);
    buffer.unmap();
    Ok(pixels)
}

pub fn write_png(path: &Path, size: (u32, u32), rgba: &[u8]) -> Result<(), String> {
    let file = std::fs::File::create(path)
        .map_err(|e| format!("could not create {}: {e}", path.display()))?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), size.0, size.1);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    let mut writer = encoder
        .write_header()
        .map_err(|e| format!("PNG header: {e}"))?;
    writer
        .write_image_data(rgba)
        .map_err(|e| format!("PNG data: {e}"))?;
    writer.finish().map_err(|e| format!("PNG: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Not run by `cargo test` (`--ignored` runs it): what reprojection
    /// changes in the look. Flies the benchmark's script for 3 s from each
    /// of the three poses (`HEADLESS_DT` a frame), renders the last frame
    /// with reprojection and without (the same pose), and writes both and
    /// their difference (white where a channel differs by more than 8 of
    /// 255) to `build/shots/reprojection/`, printing the share of pixels
    /// that differ.
    #[test]
    #[ignore]
    fn reprojection_artifacts() {
        let gpu = pollster::block_on(Gpu::new(Gpu::instance(), None)).expect("a GPU");
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../build/shots/reprojection");
        std::fs::create_dir_all(&dir).unwrap();
        let mut off = Features::ALL;
        off.reprojection = false;
        for (name, x, z) in [
            ("start", 0.0, 0.0),
            ("ridge", 0.0, 5000.0),
            ("peaks", -5000.0, 11000.0),
        ] {
            let mut camera = Camera::at(x, z, 0.0);
            let dt = crate::bench::HEADLESS_DT;
            let mut flight = Vec::new();
            for i in 0..90 {
                camera.advance(crate::bench::SPEED, dt, crate::bench::steer(i as f32 * dt));
                flight.push(camera);
            }
            let with = render_flight(&gpu, &flight, Features::ALL).unwrap();
            let without = render_flight(&gpu, &flight[flight.len() - 1..], off).unwrap();
            let mut diff = vec![0u8; with.len()];
            let mut differ = 0usize;
            for (i, (a, b)) in with.chunks(4).zip(without.chunks(4)).enumerate() {
                let d = (0..3).any(|c| a[c].abs_diff(b[c]) > 8);
                differ += usize::from(d);
                let v = if d { 255 } else { 0 };
                diff[4 * i..4 * i + 4].copy_from_slice(&[v, v, v, 255]);
            }
            for (suffix, pixels) in [("with", &with), ("without", &without), ("diff", &diff)] {
                write_png(&dir.join(format!("{name}-{suffix}.png")), SIZE, pixels).unwrap();
            }
            println!(
                "{name}: {differ} pixels ({:.3}%) differ by more than 8/255",
                100.0 * differ as f64 / (SIZE.0 * SIZE.1) as f64
            );
        }
    }
}
