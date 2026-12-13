//! The wgpu instance, adapter, device and queue, and the window's surface.
//!
//! The target is Metal on the owner's Mac (app-mvp.md, Context); other
//! backends are not tested.

use std::sync::Arc;
use winit::window::Window;

pub struct Gpu {
    pub instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
}

impl Gpu {
    /// Whether the device records GPU timestamps at pass boundaries.
    pub fn has_timestamps(&self) -> bool {
        self.device
            .features()
            .contains(wgpu::Features::TIMESTAMP_QUERY)
    }

    pub fn instance() -> wgpu::Instance {
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env())
    }

    /// Picks a high-performance adapter (one that can present to `surface`
    /// when given) and opens a device with the default limits, and with
    /// `TIMESTAMP_QUERY` (GPU time per pass, for `--bench`) when the adapter
    /// has it.
    pub async fn new(
        instance: wgpu::Instance,
        surface: Option<&wgpu::Surface<'_>>,
    ) -> Result<Self, String> {
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: surface,
                force_fallback_adapter: false,
                apply_limit_buckets: false,
            })
            .await
            .map_err(|e| format!("no suitable GPU adapter: {e}"))?;
        log::info!("adapter: {:?}", adapter.get_info());
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("dreamfly device"),
                required_features: adapter.features() & wgpu::Features::TIMESTAMP_QUERY,
                ..Default::default()
            })
            .await
            .map_err(|e| format!("could not open the GPU device: {e}"))?;
        Ok(Self {
            instance,
            adapter,
            device,
            queue,
        })
    }
}

/// The window's swap chain, `Fifo` (vsync) presentation (app-mvp.md,
/// Design, "Frame").
///
/// The surface is configured with a linear (non-sRGB) format and may also
/// be viewed as its sRGB twin: the blit pass writes linear color through
/// the sRGB view, which encodes it, and egui, which blends in gamma space
/// and asks for a linear framebuffer, draws through the plain view.
pub struct WindowSurface {
    pub surface: wgpu::Surface<'static>,
    pub config: wgpu::SurfaceConfiguration,
}

impl WindowSurface {
    pub fn create(
        instance: &wgpu::Instance,
        window: Arc<Window>,
    ) -> Result<wgpu::Surface<'static>, String> {
        instance
            .create_surface(window)
            .map_err(|e| format!("could not create the window surface: {e}"))
    }

    /// `vsync` false asks for no vsync (`AutoNoVsync`), for `--bench
    /// --no-vsync`; the app itself always uses `Fifo`.
    pub fn configure(
        gpu: &Gpu,
        surface: wgpu::Surface<'static>,
        size: (u32, u32),
        vsync: bool,
    ) -> Result<Self, String> {
        let caps = surface.get_capabilities(&gpu.adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .or_else(|| caps.formats.first().copied())
            .ok_or("the surface supports no format on this adapter")?
            .remove_srgb_suffix();
        let mut config = surface
            .get_default_config(&gpu.adapter, size.0.max(1), size.1.max(1))
            .ok_or("the surface is not supported by this adapter")?;
        config.format = format;
        config.view_formats = vec![format.add_srgb_suffix()];
        config.present_mode = if vsync {
            wgpu::PresentMode::Fifo
        } else {
            wgpu::PresentMode::AutoNoVsync
        };
        surface.configure(&gpu.device, &config);
        Ok(Self { surface, config })
    }

    pub fn resize(&mut self, device: &wgpu::Device, size: (u32, u32)) {
        if size.0 == 0 || size.1 == 0 {
            return; // minimized: keep the old configuration
        }
        self.config.width = size.0;
        self.config.height = size.1;
        self.surface.configure(device, &self.config);
    }

    pub fn reconfigure(&self, device: &wgpu::Device) {
        self.surface.configure(device, &self.config);
    }

    /// The format the blit pass writes (sRGB).
    pub fn scene_format(&self) -> wgpu::TextureFormat {
        self.config.format.add_srgb_suffix()
    }

    /// The format egui draws in (linear).
    pub fn ui_format(&self) -> wgpu::TextureFormat {
        self.config.format
    }

    pub fn size(&self) -> (u32, u32) {
        (self.config.width, self.config.height)
    }
}
