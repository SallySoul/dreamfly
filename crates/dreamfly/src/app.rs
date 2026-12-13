//! The winit event loop, input and frame timing.
//!
//! Each frame records, in one command encoder, the scene pass, the blit
//! pass and the egui pass, then presents (app-mvp.md, Design, "Frame").

use crate::camera::Camera;
use crate::gpu::{Gpu, WindowSurface};
use crate::scene::{ScenePasses, SceneUniforms};
use crate::ui::{self, Settings};
use std::collections::VecDeque;
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

/// The window's initial size in logical pixels: the benchmark's size
/// (app-mvp.md, Goals).
const WINDOW_SIZE: (u32, u32) = (1280, 720);

/// The longest step the camera takes in one frame. A stall (a window
/// drag, App Nap) would otherwise move it one huge step; after one, the
/// flight resumes as if the stall were this long.
const MAX_DT: Duration = Duration::from_millis(100);

/// The simulation step for a frame that started at `now`, the previous one
/// having started at `last`: their interval, at most `MAX_DT`.
fn step_dt(last: Option<Instant>, now: Instant) -> Duration {
    last.map_or(Duration::ZERO, |last| {
        now.saturating_duration_since(last).min(MAX_DT)
    })
}

/// The steering input from the cursor's position: -1 at the window's left
/// edge, 0 at its center, 1 at its right edge; 0 when the cursor is not in
/// the window (app-mvp.md, Design, "Camera").
fn steering(cursor: Option<(f64, f64)>, width: u32) -> f32 {
    match cursor {
        Some((x, _)) if width > 0 => {
            let half = f64::from(width) / 2.0;
            ((x - half) / half).clamp(-1.0, 1.0) as f32
        }
        _ => 0.0,
    }
}

/// Frame intervals over a trailing window of time, for the panel's mean.
#[derive(Default)]
pub struct FrameStats {
    samples: VecDeque<(Instant, Duration)>,
}

impl FrameStats {
    /// The span the mean covers.
    const WINDOW: Duration = Duration::from_secs(1);

    /// Records the interval `dt` that ended at `now`, and forgets
    /// intervals that ended more than a second before it.
    pub fn push(&mut self, now: Instant, dt: Duration) {
        self.samples.push_back((now, dt));
        while let Some(&(t, _)) = self.samples.front() {
            if now.duration_since(t) > Self::WINDOW {
                self.samples.pop_front();
            } else {
                break;
            }
        }
    }

    /// Mean frame interval in milliseconds, if any was recorded.
    pub fn mean_ms(&self) -> Option<f32> {
        if self.samples.is_empty() {
            return None;
        }
        let total: Duration = self.samples.iter().map(|&(_, dt)| dt).sum();
        Some(total.as_secs_f32() * 1000.0 / self.samples.len() as f32)
    }
}

/// Opens the window and runs until it is closed.
pub fn run() -> Result<(), String> {
    let event_loop =
        EventLoop::new().map_err(|e| format!("could not start the event loop: {e}"))?;
    let mut app = App::default();
    event_loop
        .run_app(&mut app)
        .map_err(|e| format!("event loop: {e}"))?;
    match app.error {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

#[derive(Default)]
struct App {
    running: Option<Running>,
    error: Option<String>,
}

/// Everything that exists while the window is open.
struct Running {
    window: Arc<Window>,
    gpu: Gpu,
    surface: WindowSurface,
    passes: ScenePasses,
    egui_ctx: egui::Context,
    egui_state: egui_winit::State,
    egui_renderer: egui_wgpu::Renderer,
    settings: Settings,
    camera: Camera,
    start: Instant,
    /// When the previous frame started (the camera's step).
    last_frame: Option<Instant>,
    /// When the previous frame was presented (the panel's frame time).
    last_present: Option<Instant>,
    stats: FrameStats,
    /// The cursor's position in physical pixels, while it is in the window.
    cursor: Option<(f64, f64)>,
    /// The surface reported Suboptimal: reconfigure it before acquiring
    /// the next texture (not while one is held, which wgpu refuses).
    needs_reconfigure: bool,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.running.is_some() {
            return;
        }
        match Running::new(event_loop) {
            Ok(running) => self.running = Some(running),
            Err(e) => {
                self.error = Some(e);
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(running) = self.running.as_mut() else {
            return;
        };
        // egui sees every event first (pointer over the panel, typing).
        let _ = running.egui_state.on_window_event(&running.window, &event);
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                running
                    .surface
                    .resize(&running.gpu.device, (size.width, size.height));
                running
                    .passes
                    .resize(&running.gpu.device, running.surface.size());
            }
            WindowEvent::CursorMoved { position, .. } => {
                running.cursor = Some((position.x, position.y));
            }
            WindowEvent::CursorLeft { .. } => running.cursor = None,
            WindowEvent::RedrawRequested => running.frame(),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        // Draw continuously; `Fifo` presentation paces the loop to vsync.
        if let Some(running) = &self.running {
            running.window.request_redraw();
        }
    }
}

impl Running {
    fn new(event_loop: &ActiveEventLoop) -> Result<Self, String> {
        let attributes = Window::default_attributes()
            .with_title("dreamfly")
            .with_inner_size(LogicalSize::new(WINDOW_SIZE.0, WINDOW_SIZE.1));
        let window = Arc::new(
            event_loop
                .create_window(attributes)
                .map_err(|e| format!("could not open the window: {e}"))?,
        );
        let instance = Gpu::instance();
        let surface = WindowSurface::create(&instance, window.clone())?;
        let gpu = pollster::block_on(Gpu::new(instance, Some(&surface)))?;
        let size = window.inner_size();
        let surface = WindowSurface::configure(&gpu, surface, (size.width, size.height))?;
        let passes = ScenePasses::new(&gpu.device, surface.scene_format(), surface.size());

        let egui_ctx = egui::Context::default();
        let egui_state = egui_winit::State::new(
            egui_ctx.clone(),
            egui::ViewportId::ROOT,
            &window,
            Some(window.scale_factor() as f32),
            window.theme(),
            Some(gpu.device.limits().max_texture_dimension_2d as usize),
        );
        let egui_renderer =
            egui_wgpu::Renderer::new(&gpu.device, surface.ui_format(), Default::default());

        Ok(Self {
            window,
            gpu,
            surface,
            passes,
            egui_ctx,
            egui_state,
            egui_renderer,
            settings: Settings::default(),
            camera: Camera::default(),
            start: Instant::now(),
            last_frame: None,
            last_present: None,
            stats: FrameStats::default(),
            cursor: None,
            needs_reconfigure: false,
        })
    }

    fn frame(&mut self) {
        let now = Instant::now();
        let dt = step_dt(self.last_frame, now);
        self.last_frame = Some(now);

        if std::mem::take(&mut self.needs_reconfigure) {
            self.surface.reconfigure(&self.gpu.device);
        }

        let surface_texture = match self.surface.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) => t,
            wgpu::CurrentSurfaceTexture::Suboptimal(t) => {
                // Present this one; reconfigure before the next.
                self.needs_reconfigure = true;
                t
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.reconfigure(&self.gpu.device);
                return;
            }
            wgpu::CurrentSurfaceTexture::Lost => {
                // Re-create the surface; keep the old one if that fails.
                let size = self.surface.size();
                let surface = WindowSurface::create(&self.gpu.instance, self.window.clone())
                    .and_then(|s| WindowSurface::configure(&self.gpu, s, size));
                match surface {
                    Ok(surface) => self.surface = surface,
                    Err(e) => log::error!("surface lost and not re-created: {e}"),
                }
                return;
            }
            wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Validation => return,
        };
        let scene_view = surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor {
                format: Some(self.surface.scene_format()),
                ..Default::default()
            });
        let ui_view = surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor {
                format: Some(self.surface.ui_format()),
                ..Default::default()
            });

        // The panel first, so a speed change applies to this frame.
        let raw_input = self.egui_state.take_egui_input(&self.window);
        let settings = &mut self.settings;
        let mean_ms = self.stats.mean_ms();
        let output = self
            .egui_ctx
            .run_ui(raw_input, |ui| ui::panel(ui.ctx(), settings, mean_ms));
        self.egui_state
            .handle_platform_output(&self.window, output.platform_output);
        let primitives = self
            .egui_ctx
            .tessellate(output.shapes, output.pixels_per_point);

        // The mouse steers unless egui wants it (over the panel, or
        // dragging the slider).
        let steer = if self.egui_ctx.egui_wants_pointer_input() {
            0.0
        } else {
            steering(self.cursor, self.window.inner_size().width)
        };
        self.camera
            .advance(self.settings.camera_speed, dt.as_secs_f32(), steer);
        let time = now.duration_since(self.start).as_secs_f32();
        self.passes.write_uniforms(
            &self.gpu.queue,
            &SceneUniforms::new(&self.camera, self.passes.render_size(), time),
        );

        let device = &self.gpu.device;
        let queue = &self.gpu.queue;
        for (id, deltas) in &output.textures_delta.set {
            for delta in deltas {
                self.egui_renderer.update_texture(device, queue, *id, delta);
            }
        }
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("frame"),
        });
        self.passes.encode(&mut encoder, &scene_view);

        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [self.surface.config.width, self.surface.config.height],
            pixels_per_point: output.pixels_per_point,
        };
        let callback_buffers =
            self.egui_renderer
                .update_buffers(device, queue, &mut encoder, &primitives, &screen);
        {
            let mut pass = encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("egui pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &ui_view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Load,
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    ..Default::default()
                })
                .forget_lifetime();
            self.egui_renderer.render(&mut pass, &primitives, &screen);
        }
        queue.submit(callback_buffers.into_iter().chain([encoder.finish()]));
        self.window.pre_present_notify();
        queue.present(surface_texture);
        // Frame time is the interval between presents (app-mvp.md,
        // Performance); with `Fifo` it is a multiple of the vsync period.
        let presented = Instant::now();
        if let Some(last) = self.last_present {
            self.stats.push(presented, presented - last);
        }
        self.last_present = Some(presented);

        for id in &output.textures_delta.free {
            self.egui_renderer.free_texture(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_dt_is_clamped() {
        let t0 = Instant::now();
        assert_eq!(step_dt(None, t0), Duration::ZERO);
        assert_eq!(
            step_dt(Some(t0), t0 + Duration::from_millis(16)),
            Duration::from_millis(16)
        );
        assert_eq!(step_dt(Some(t0), t0 + Duration::from_secs(5)), MAX_DT);
    }

    #[test]
    fn steering_follows_the_cursor() {
        assert_eq!(steering(None, 1000), 0.0);
        assert_eq!(steering(Some((500.0, 10.0)), 1000), 0.0);
        assert_eq!(steering(Some((0.0, 10.0)), 1000), -1.0);
        assert_eq!(steering(Some((1000.0, 10.0)), 1000), 1.0);
        assert_eq!(steering(Some((250.0, 10.0)), 1000), -0.5);
        assert_eq!(steering(Some((-40.0, 10.0)), 1000), -1.0);
        assert_eq!(steering(Some((10.0, 10.0)), 0), 0.0);
    }

    #[test]
    fn frame_stats_average_the_last_second() {
        let mut stats = FrameStats::default();
        assert_eq!(stats.mean_ms(), None);
        let t0 = Instant::now();
        stats.push(t0, Duration::from_millis(40));
        stats.push(t0 + Duration::from_millis(500), Duration::from_millis(20));
        assert!((stats.mean_ms().unwrap() - 30.0).abs() < 1e-3);
        // 1.2 s after the first sample, it has left the window.
        stats.push(t0 + Duration::from_millis(1200), Duration::from_millis(10));
        assert!((stats.mean_ms().unwrap() - 15.0).abs() < 1e-3);
    }
}
