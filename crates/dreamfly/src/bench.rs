//! `--bench SECONDS`: a scripted flight, timed frame by frame
//! (app-mvp.md, Validation, "Frame rate").
//!
//! The camera starts at the start pose and flies at `SPEED` with a scripted
//! steer (`steer`) for `SECONDS` after a `WARMUP` that is not recorded. Two
//! kinds of number are recorded per frame, and the summary says which is
//! which:
//!
//! - **Frame interval** (CPU clock): in the window, the time between
//!   presents, what the user sees (with vsync, a multiple of the display's
//!   refresh period); headless, the time between the GPU finishing one
//!   frame and the next (no display, no vsync: the frame's cost alone).
//!   The goal is on this one: 99% of intervals under 33.3 ms.
//!
//! In the window the flight runs in real time (the camera's step is the
//! frame interval, as in the app). Headless, it runs in simulated time,
//! a fixed `HEADLESS_DT` a frame, so every run renders the same frames
//! from the same poses whatever their cost: the mode for comparing two
//! builds frame by frame.
//! - **GPU time** (GPU timestamps, where the adapter has
//!   `TIMESTAMP_QUERY`): the scene pass, from its start to its end (the ray
//!   march and shading: what the march optimisations move), and the
//!   frame's GPU span, from the scene pass's start to the blit pass's end.
//!   The blit pass alone is not reported: on Apple's tile-based GPUs its
//!   start timestamp is taken when its vertex stage starts, which overlaps
//!   the scene pass, so its own start-to-end span includes the scene.
//!
//! Every recorded frame goes to a CSV (`build/bench/frametimes.csv` by
//! default); the percentiles are printed.

use crate::camera::Camera;
use crate::gpu::Gpu;
use crate::scene::{Features, ScenePasses, TIMESTAMP_QUERIES};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// Where the CSV goes when `--csv` is not given (repo-root `build/`).
pub const DEFAULT_CSV: &str = "build/bench/frametimes.csv";

/// The shaded resolution the benchmark runs at (app-mvp.md, Goals; owner,
/// 2026-12-13): the window's logical size, and the headless target's size.
pub const RESOLUTION: (u32, u32) = (1280, 720);

/// The frame budget in milliseconds: 30 fps (app-mvp.md, Goals).
pub const BUDGET_MS: f64 = 1000.0 / 30.0;

/// Camera speed in m/s during the benchmark: the slider's top speed, so
/// the flight covers the most terrain (4.8 km in 60 s, inside the 50 km
/// precision bound).
pub const SPEED: f32 = 80.0;

/// Time flown before recording starts: the first frames pay for shader
/// compilation and warming caches, which is not the steady frame rate.
pub const WARMUP: Duration = Duration::from_secs(1);

/// The simulated step of a headless frame: the flight as it would be at
/// 30 fps.
pub const HEADLESS_DT: f32 = 1.0 / 30.0;

/// The scripted steering input at `t` seconds into the flight: a slow
/// weave, `0.3 cos(2π t / 24 s)`, which swings the heading about ±33°
/// around the start heading (+z), so the flight sees valleys and slopes
/// from several sides but heads towards the `ridge` pose's range. Ours.
pub fn steer(t: f32) -> f32 {
    0.3 * (std::f32::consts::TAU * t / 24.0).cos()
}

/// What `--bench` was asked to do.
#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    pub seconds: f32,
    /// Render offscreen, with no window and no display.
    pub headless: bool,
    /// Present with vsync (`Fifo`), as the app does; `--no-vsync` turns it
    /// off (windowed only).
    pub vsync: bool,
    pub features: Features,
    pub csv: PathBuf,
}

impl Options {
    pub fn new(seconds: f32) -> Self {
        Self {
            seconds,
            headless: false,
            vsync: true,
            features: Features::ALL,
            csv: PathBuf::from(DEFAULT_CSV),
        }
    }

    fn mode(&self) -> String {
        match (self.headless, self.vsync) {
            (true, _) => "headless (offscreen, no display; simulated time, 1/30 s a frame)".into(),
            (false, true) => "windowed, vsync on".into(),
            (false, false) => "windowed, vsync off".into(),
        }
    }
}

/// One recorded frame.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    /// When the frame ended, in seconds since recording started.
    pub time_s: f64,
    /// The frame interval in milliseconds (CPU clock; see the module).
    pub interval_ms: f64,
    /// GPU time of the scene pass, and from its start to the blit pass's
    /// end, in milliseconds, when timestamps are available.
    pub gpu_scene_ms: Option<f64>,
    pub gpu_frame_ms: Option<f64>,
    pub pos: [f32; 3],
    pub heading: f32,
}

/// The flight, the clock and the recorded frames.
pub struct Recorder {
    pub options: Options,
    pub camera: Camera,
    start: Instant,
    last_frame: Option<Instant>,
    last_end: Option<Instant>,
    pub frames: Vec<Frame>,
    /// Headless: the fixed simulated step, and the simulated time.
    fixed_dt: Option<f32>,
    sim_time: f32,
    /// The size the scene was shaded at.
    pub render_size: (u32, u32),
    pub timestamps: bool,
}

impl Recorder {
    pub fn new(options: Options, render_size: (u32, u32), timestamps: bool) -> Self {
        let fixed_dt = options.headless.then_some(HEADLESS_DT);
        Self {
            options,
            camera: Camera::default(),
            start: Instant::now(),
            last_frame: None,
            last_end: None,
            frames: Vec::new(),
            fixed_dt,
            sim_time: 0.0,
            render_size,
            timestamps,
        }
    }

    /// Steps the camera to `now`, the start of a frame, along the script:
    /// the same flight model as the app (`Camera::advance`, its step the
    /// frame interval clamped to 0.1 s), at `SPEED`, steered by `steer`.
    /// Headless, the step is `HEADLESS_DT` (simulated time).
    pub fn advance(&mut self, now: Instant) {
        let dt = match (self.fixed_dt, self.last_frame) {
            (Some(fixed), Some(_)) => fixed,
            (None, Some(last)) => now.duration_since(last).as_secs_f32().min(0.1),
            (_, None) => 0.0,
        };
        self.last_frame = Some(now);
        self.sim_time += dt;
        self.camera.advance(SPEED, dt, steer(self.elapsed(now)));
    }

    /// Seconds since the flight started: real time in the window,
    /// simulated time headless.
    pub fn elapsed(&self, now: Instant) -> f32 {
        match self.fixed_dt {
            Some(_) => self.sim_time,
            None => now.duration_since(self.start).as_secs_f32(),
        }
    }

    /// Records the frame that ended at `end` (presented, or finished on the
    /// GPU); returns its index, or `None` during the warm-up.
    pub fn end_frame(&mut self, end: Instant) -> Option<usize> {
        let last = self.last_end.replace(end);
        let since = f64::from(self.elapsed(end)) - WARMUP.as_secs_f64();
        if since < 0.0 {
            return None;
        }
        let last = last?;
        self.frames.push(Frame {
            time_s: since,
            interval_ms: end.duration_since(last).as_secs_f64() * 1000.0,
            gpu_scene_ms: None,
            gpu_frame_ms: None,
            pos: self.camera.pos,
            heading: self.camera.heading,
        });
        Some(self.frames.len() - 1)
    }

    /// Whether the recorded flight is over.
    pub fn done(&self, now: Instant) -> bool {
        self.elapsed(now) >= (WARMUP + Duration::from_secs_f32(self.options.seconds)).as_secs_f32()
    }

    pub fn set_gpu(&mut self, index: usize, scene_ms: f64, frame_ms: f64) {
        if let Some(frame) = self.frames.get_mut(index) {
            frame.gpu_scene_ms = Some(scene_ms);
            frame.gpu_frame_ms = Some(frame_ms);
        }
    }

    /// Writes the CSV and prints the summary.
    pub fn finish(&self) -> Result<(), String> {
        write_csv(&self.options.csv, &self.frames)?;
        println!("{}", self.summary());
        println!("wrote {}", self.options.csv.display());
        Ok(())
    }

    /// The printed summary: what was run, then the percentiles.
    pub fn summary(&self) -> String {
        let o = &self.options;
        let mut out = format!(
            "dreamfly --bench: {} s, {} frames recorded after a {} s warm-up; {}; \
             scene shaded at {}x{}; disabled features: {}\n",
            o.seconds,
            self.frames.len(),
            WARMUP.as_secs_f32(),
            o.mode(),
            self.render_size.0,
            self.render_size.1,
            o.features.disabled_list(),
        );
        if self.render_size != RESOLUTION {
            out += &format!(
                "warning: the scene was not shaded at {}x{} (the window did not get its size)\n",
                RESOLUTION.0, RESOLUTION.1
            );
        }
        let intervals: Vec<f64> = self.frames.iter().map(|f| f.interval_ms).collect();
        let label = if o.headless {
            "frame interval (CPU clock, GPU finish to finish)"
        } else {
            "frame interval (CPU clock, present to present)"
        };
        out += &stats_line(label, &intervals);
        let under = intervals.iter().filter(|&&ms| ms < BUDGET_MS).count();
        let share = if intervals.is_empty() {
            0.0
        } else {
            100.0 * under as f64 / intervals.len() as f64
        };
        let pass = !intervals.is_empty() && percentile(&intervals, 0.99) < BUDGET_MS;
        out += &format!(
            "  {share:.1}% of intervals under {BUDGET_MS:.1} ms: {}\n",
            if pass {
                "PASS (99th percentile under budget)"
            } else {
                "FAIL (99th percentile over budget)"
            }
        );
        if self.timestamps {
            let scene: Vec<f64> = self.frames.iter().filter_map(|f| f.gpu_scene_ms).collect();
            let frame: Vec<f64> = self.frames.iter().filter_map(|f| f.gpu_frame_ms).collect();
            out += &stats_line("GPU time, scene pass (timestamps)", &scene);
            out += &stats_line("GPU time, scene start to blit end (timestamps)", &frame);
        } else {
            out += "GPU time: not measured (the adapter has no TIMESTAMP_QUERY)\n";
        }
        out.trim_end().to_string()
    }
}

/// `label: n, mean, p50, p90, p99, max`, in milliseconds.
fn stats_line(label: &str, values: &[f64]) -> String {
    if values.is_empty() {
        return format!("{label}: no samples\n");
    }
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    format!(
        "{label}: n {}, mean {mean:.2} ms, p50 {:.2}, p90 {:.2}, p99 {:.2}, max {:.2} ms\n",
        values.len(),
        percentile(values, 0.5),
        percentile(values, 0.9),
        percentile(values, 0.99),
        percentile(values, 1.0),
    )
}

/// The `q` quantile of `values` (nearest rank: the smallest value with at
/// least a fraction `q` of the values at or below it).
pub fn percentile(values: &[f64], q: f64) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let rank = ((q * sorted.len() as f64).ceil() as usize).clamp(1, sorted.len());
    sorted[rank - 1]
}

fn write_csv(path: &Path, frames: &[Frame]) -> Result<(), String> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("could not create {}: {e}", dir.display()))?;
    }
    let mut text = String::from(
        "frame,time_s,interval_ms,gpu_scene_ms,gpu_frame_ms,cam_x,cam_y,cam_z,heading_deg\n",
    );
    let opt = |v: Option<f64>| v.map_or(String::new(), |v| format!("{v:.4}"));
    for (i, f) in frames.iter().enumerate() {
        text += &format!(
            "{i},{:.4},{:.4},{},{},{:.2},{:.2},{:.2},{:.2}\n",
            f.time_s,
            f.interval_ms,
            opt(f.gpu_scene_ms),
            opt(f.gpu_frame_ms),
            f.pos[0],
            f.pos[1],
            f.pos[2],
            f.heading.to_degrees()
        );
    }
    std::fs::File::create(path)
        .and_then(|mut file| file.write_all(text.as_bytes()))
        .map_err(|e| format!("could not write {}: {e}", path.display()))
}

/// GPU timestamps of each frame's passes, read back without stalling: each
/// frame resolves its queries into one of a few readback buffers and maps
/// it; a frame that finds no free buffer goes untimed.
pub struct GpuTimer {
    query_set: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    slots: Vec<Slot>,
    /// Nanoseconds per timestamp tick.
    period: f64,
    tx: mpsc::Sender<usize>,
    rx: mpsc::Receiver<usize>,
}

struct Slot {
    buffer: wgpu::Buffer,
    busy: bool,
    /// The recorded frame the slot's timestamps belong to (`None`: a
    /// warm-up frame, read and dropped).
    frame: Option<usize>,
}

const SLOTS: usize = 6;
const QUERY_BYTES: u64 = TIMESTAMP_QUERIES as u64 * 8;

impl GpuTimer {
    /// `None` when the device has no `TIMESTAMP_QUERY`.
    pub fn new(gpu: &Gpu) -> Option<Self> {
        if !gpu.has_timestamps() {
            return None;
        }
        let device = &gpu.device;
        let query_set = device.create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("pass timestamps"),
            ty: wgpu::QueryType::Timestamp,
            count: TIMESTAMP_QUERIES,
        });
        let resolve = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("timestamp resolve"),
            size: QUERY_BYTES,
            usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let slots = (0..SLOTS)
            .map(|_| Slot {
                buffer: device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("timestamp readback"),
                    size: QUERY_BYTES,
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                }),
                busy: false,
                frame: None,
            })
            .collect();
        let (tx, rx) = mpsc::channel();
        Some(Self {
            query_set,
            resolve,
            slots,
            period: f64::from(gpu.queue.get_timestamp_period()),
            tx,
            rx,
        })
    }

    /// A free readback slot for this frame, if any; the frame's passes
    /// write `query_set()` and `resolve` copies it into the slot.
    pub fn claim(&mut self) -> Option<usize> {
        let i = self.slots.iter().position(|s| !s.busy)?;
        self.slots[i].busy = true;
        Some(i)
    }

    pub fn query_set(&self) -> &wgpu::QuerySet {
        &self.query_set
    }

    /// Records, after the frame's passes, the copy of its timestamps into
    /// slot `slot`.
    pub fn resolve(&self, encoder: &mut wgpu::CommandEncoder, slot: usize) {
        encoder.resolve_query_set(&self.query_set, 0..TIMESTAMP_QUERIES, &self.resolve, 0);
        encoder.copy_buffer_to_buffer(&self.resolve, 0, &self.slots[slot].buffer, 0, QUERY_BYTES);
    }

    /// After the frame was submitted: maps slot `slot`, whose timestamps
    /// belong to recorded frame `frame` (`None` to drop them).
    pub fn submitted(&mut self, slot: usize, frame: Option<usize>) {
        self.slots[slot].frame = frame;
        let tx = self.tx.clone();
        self.slots[slot]
            .buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                if result.is_ok() {
                    let _ = tx.send(slot);
                }
            });
    }

    /// The timestamps that have arrived, as `(frame, scene pass ms, scene
    /// start to blit end ms)`;
    /// `wait` blocks until every mapped slot has arrived.
    pub fn collect(&mut self, device: &wgpu::Device, wait: bool) -> Vec<(usize, f64, f64)> {
        let poll = if wait && self.slots.iter().any(|s| s.busy) {
            wgpu::PollType::wait_indefinitely()
        } else {
            wgpu::PollType::Poll
        };
        let _ = device.poll(poll);
        let mut out = Vec::new();
        while let Ok(i) = self.rx.try_recv() {
            let slot = &mut self.slots[i];
            let ticks: Vec<u64> = match slot.buffer.slice(..).get_mapped_range() {
                Ok(mapped) => bytemuck::cast_slice(&mapped).to_vec(),
                Err(_) => Vec::new(),
            };
            slot.buffer.unmap();
            slot.busy = false;
            if let (Some(frame), &[s0, s1, b0, b1]) = (slot.frame.take(), ticks.as_slice()) {
                let ms = |a: u64, b: u64| b.saturating_sub(a) as f64 * self.period * 1e-6;
                let _ = b0; // overlaps the scene pass (module comment)
                out.push((frame, ms(s0, s1), ms(s0, b1)));
            }
        }
        out
    }
}

/// `--bench --headless`: the scripted flight rendered offscreen at
/// `RESOLUTION`, one frame at a time, each waited for.
pub fn run_headless(options: Options) -> Result<(), String> {
    const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
    if std::env::var("DREAMFLY_START").as_deref() == Ok("ab") {
        return run_start_ab(options);
    }
    let gpu = pollster::block_on(Gpu::new(Gpu::instance(), None))?;
    let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("bench target"),
        size: wgpu::Extent3d {
            width: RESOLUTION.0,
            height: RESOLUTION.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut passes = ScenePasses::new(&gpu.device, FORMAT, RESOLUTION, 1.0, options.features);
    let mut timer = GpuTimer::new(&gpu);
    let mut recorder = Recorder::new(options, passes.render_size(), timer.is_some());
    loop {
        let now = Instant::now();
        if recorder.done(now) {
            break;
        }
        recorder.advance(now);
        let time = recorder.elapsed(now);
        passes.prepare(&gpu.queue, &recorder.camera, time);
        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("bench frame"),
            });
        let slot = timer.as_mut().and_then(GpuTimer::claim);
        let query_set = timer.as_ref().zip(slot).map(|(t, _)| t.query_set());
        passes.encode(&mut encoder, &view, query_set);
        if let (Some(timer), Some(slot)) = (&timer, slot) {
            timer.resolve(&mut encoder, slot);
        }
        gpu.queue.submit([encoder.finish()]);
        gpu.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|e| format!("waiting for the GPU failed: {e}"))?;
        let index = recorder.end_frame(Instant::now());
        if let Some(timer) = timer.as_mut() {
            if let Some(slot) = slot {
                timer.submitted(slot, index);
            }
            for (frame, scene, total) in timer.collect(&gpu.device, true) {
                recorder.set_gpu(frame, scene, total);
            }
        }
    }
    let rebuilds = passes.start().rebuild_ms();
    if !rebuilds.is_empty() {
        println!(
            "bounding mesh: {} rebuilds on the CPU, {}",
            rebuilds.len(),
            stats_line("ms", rebuilds)
        );
    }
    println!("start mode: {:?}", passes.start().mode);
    recorder.finish()
}

/// `DREAMFLY_START=ab --bench SECONDS --headless` (prototype,
/// march-start-bounds.md): the scripted flight rendered by the three start
/// modes, with and without the terrain march, **in rotation every frame**
/// in one process, each pass waited for and timed alone. On a GPU shared
/// with other processes, separate runs drift by more than the effects;
/// rotating within a frame gives every mode the same load on average.
fn run_start_ab(options: Options) -> Result<(), String> {
    use crate::start::StartMode;
    const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
    let gpu = pollster::block_on(Gpu::new(Gpu::instance(), None))?;
    let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("bench target"),
        size: wgpu::Extent3d {
            width: RESOLUTION.0,
            height: RESOLUTION.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut no_terrain = Features::ALL;
    no_terrain.terrain = false;
    let configs = [
        ("none", StartMode::None, Features::ALL),
        ("mesh", StartMode::Mesh, Features::ALL),
        ("cone", StartMode::Cone, Features::ALL),
        ("none, no terrain", StartMode::None, no_terrain),
        ("mesh, no terrain", StartMode::Mesh, no_terrain),
        ("cone, no terrain", StartMode::Cone, no_terrain),
    ];
    let mut runs: Vec<(ScenePasses, GpuTimer, Vec<f64>)> = configs
        .iter()
        .map(|&(_, mode, features)| {
            let passes =
                ScenePasses::with_start(&gpu.device, FORMAT, RESOLUTION, 1.0, features, mode);
            let timer = GpuTimer::new(&gpu).expect("timestamps");
            (passes, timer, Vec::new())
        })
        .collect();
    let mut recorder = Recorder::new(options, RESOLUTION, true);
    let mut frame = 0usize;
    loop {
        let now = Instant::now();
        if recorder.done(now) {
            break;
        }
        recorder.advance(now);
        let time = recorder.elapsed(now);
        let record = recorder.end_frame(Instant::now()).is_some();
        let n = runs.len();
        for k in 0..n {
            let (passes, timer, times) = &mut runs[(k + frame) % n];
            passes.prepare(&gpu.queue, &recorder.camera, time);
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            let slot = timer.claim().expect("a free slot");
            passes.encode(&mut encoder, &view, Some(timer.query_set()));
            timer.resolve(&mut encoder, slot);
            gpu.queue.submit([encoder.finish()]);
            timer.submitted(slot, Some(0));
            for (_, scene, _) in timer.collect(&gpu.device, true) {
                if record {
                    times.push(scene);
                }
            }
        }
        frame += 1;
    }
    println!(
        "start modes in rotation, {} frames each (scene-pass span, start pass included):",
        runs[0].2.len()
    );
    for ((name, _, _), (_, _, times)) in configs.iter().zip(&runs) {
        println!("  {}", stats_line(name, times));
    }
    for (i, name) in [(1, "mesh"), (2, "cone")] {
        let mut ratios: Vec<f64> = runs[i]
            .2
            .iter()
            .zip(&runs[0].2)
            .map(|(a, b)| a / b)
            .collect();
        ratios.sort_by(f64::total_cmp);
        println!(
            "  {name} / none, per frame: p10 {:.3}, median {:.3}, p90 {:.3}",
            percentile(&ratios, 0.1),
            percentile(&ratios, 0.5),
            percentile(&ratios, 0.9)
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentiles_are_nearest_rank() {
        let v: Vec<f64> = (1..=100).map(f64::from).collect();
        assert_eq!(percentile(&v, 0.5), 50.0);
        assert_eq!(percentile(&v, 0.99), 99.0);
        assert_eq!(percentile(&v, 1.0), 100.0);
        assert_eq!(percentile(&v, 0.0), 1.0);
        assert_eq!(percentile(&[7.0], 0.99), 7.0);
    }

    #[test]
    fn the_scripted_flight_stays_inside_the_precision_bound() {
        // 60 s at SPEED, plus the warm-up, from the origin.
        assert!(SPEED * (60.0 + WARMUP.as_secs_f32()) < 50_000.0);
        assert!((-1.0..=1.0).contains(&steer(0.0)));
        assert!((steer(12.0) + 0.3).abs() < 1e-6);
    }

    #[test]
    fn the_csv_has_one_row_per_frame() {
        let dir = std::env::temp_dir().join(format!("dreamfly-bench-{}", std::process::id()));
        let path = dir.join("frametimes.csv");
        let frame = Frame {
            time_s: 0.5,
            interval_ms: 16.7,
            gpu_scene_ms: Some(12.0),
            gpu_frame_ms: None,
            pos: [1.0, 2.0, 3.0],
            heading: 0.0,
        };
        write_csv(&path, &[frame, frame]).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].starts_with("frame,time_s,interval_ms,gpu_scene_ms"));
        assert_eq!(lines[1], "0,0.5000,16.7000,12.0000,,1.00,2.00,3.00,0.00");
    }
}
