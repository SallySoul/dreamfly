//! `--bench SECONDS`: a scripted flight, timed frame by frame
//! (app-mvp.md, Validation, "Frame rate").
//!
//! The camera starts at the start pose and flies at `SPEED` with a scripted
//! steer (`steer`) for `SECONDS` after a `WARMUP` that is not recorded. Two
//! kinds of number are recorded per frame, and the summary says which is
//! which:
//!
//! - **Frame interval** (CPU clock, in the window): the time between
//!   presents, what the user sees; with vsync, a multiple of the display's
//!   refresh period, which the run records. The goal is on this one
//!   (owner, 2026-12-13): at least 99% of intervals take at most the
//!   refreshes that fit in 33.3 ms, two at 60 Hz, four at 120 Hz
//!   (`refreshes_allowed`). PASS or FAIL is printed for this run only.
//! - **Cost per frame** (CPU clock, headless): encode, submit and wait for
//!   the GPU, one frame at a time with no pipelining and no display. A cost
//!   proxy, not a frame interval: no PASS or FAIL.
//! - **GPU time** (GPU timestamps, where the adapter has
//!   `TIMESTAMP_QUERY`): the scene pass, from its start to its end (the ray
//!   march and shading: what the march optimisations move; with the cone
//!   pre-pass, from the cone pass's start, so both passes), and the
//!   frame's GPU span, from the scene pass's start to the blit pass's end.
//!   The blit pass alone is not reported: on Apple's tile-based GPUs its
//!   start timestamp is taken when its vertex stage starts, which overlaps
//!   the scene pass, so its own start-to-end span includes the scene.
//!
//! In the window the flight runs in real time (the camera's step is the
//! frame interval, as in the app). Headless, it runs in simulated time,
//! a fixed `HEADLESS_DT` a frame, so every run renders the same frames
//! from the same poses whatever their cost: the mode for comparing two
//! builds frame by frame.
//!
//! Every recorded frame goes to a CSV (`build/bench/frametimes.csv` by
//! default); the percentiles are printed, after the time actually recorded
//! and its frame count. A run that recorded less than `COMPLETE_SHARE` of
//! the requested time (the window closed early) is **cut short**: the
//! summary says so, and in the window it is a FAIL whatever its intervals
//! (app-mvp.md, Changes, 2026-12-14).

use crate::camera::Camera;
use crate::gpu::Gpu;
use crate::scene::{Features, ScenePasses, SceneUniforms, TIMESTAMP_QUERIES};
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

/// The share of the requested time a run must record to count as whole
/// (or all but one `HEADLESS_DT` frame, whichever is less strict, for very
/// short runs). A run that goes the distance records at least the
/// requested time exactly: `done` and the frame's `time_s` read the same
/// `f32` elapsed time, and the run stops at the first frame that ends
/// past it. So any shortfall means it was cut short, and there is no
/// rounding to absorb; the slack is a margin, chosen so that only a
/// material shortfall fails. At 60 s it is 0.6 s.
pub const COMPLETE_SHARE: f64 = 0.99;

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
    /// The display's refresh rate in Hz, when the window knows it.
    pub refresh_hz: Option<f64>,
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
            refresh_hz: None,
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

    /// The time recorded, in seconds: from the end of the warm-up to the
    /// end of the last recorded frame (0 with no frame).
    pub fn recorded_s(&self) -> f64 {
        self.frames.last().map_or(0.0, |f| f.time_s)
    }

    /// Whether the run recorded the time it was asked for
    /// (`COMPLETE_SHARE`, within a frame for very short runs).
    pub fn complete(&self) -> bool {
        let requested = f64::from(self.options.seconds);
        let slack = (requested * (1.0 - COMPLETE_SHARE)).max(f64::from(HEADLESS_DT));
        !self.frames.is_empty() && self.recorded_s() >= requested - slack
    }

    /// The printed summary: what was run, then the percentiles.
    pub fn summary(&self) -> String {
        let o = &self.options;
        let complete = self.complete();
        let mut out = format!(
            "dreamfly --bench: {:.2} s recorded ({} frames) of {} s requested, after a {} s warm-up; {}; \
             scene shaded at {}x{}; disabled features: {}\n",
            self.recorded_s(),
            self.frames.len(),
            o.seconds,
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
        if !complete {
            out += &format!(
                "warning: cut short: recorded {:.2} s of the {} s requested (a whole run records \
                 at least {:.0}%); the numbers below cover only that\n",
                self.recorded_s(),
                o.seconds,
                COMPLETE_SHARE * 100.0,
            );
        }
        let intervals: Vec<f64> = self.frames.iter().map(|f| f.interval_ms).collect();
        if o.headless {
            out += &stats_line(
                "cost per frame (CPU clock: encode, submit, wait for the GPU; \
                 no pipelining, not a frame interval)",
                &intervals,
            );
        } else {
            out += &stats_line("frame interval (CPU clock, present to present)", &intervals);
            let (hz, known) = match self.refresh_hz {
                Some(hz) if hz > 0.0 => (hz, true),
                _ => (60.0, false),
            };
            let period = 1000.0 / hz;
            let allowed = refreshes_allowed(period);
            let ok = intervals
                .iter()
                .filter(|&&ms| refreshes(ms, period) <= allowed)
                .count();
            let share = if intervals.is_empty() {
                0.0
            } else {
                100.0 * ok as f64 / intervals.len() as f64
            };
            let pass = complete && share >= 99.0;
            out += &format!(
                "  display refresh {hz:.0} Hz{}: {share:.1}% of intervals take at most {allowed} \
                 refreshes ({:.1} ms): {}\n",
                if known {
                    ""
                } else {
                    " (unknown: 60 Hz assumed)"
                },
                allowed as f64 * period,
                if pass {
                    "PASS (at least 99%)"
                } else if !complete {
                    "FAIL (cut short)"
                } else {
                    "FAIL (under 99%)"
                }
            );
        }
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

/// How many refresh periods of `period_ms` an interval of `interval_ms`
/// spans: the nearest whole number, so a vsynced frame's jitter (an
/// interval of 33.4 ms at 60 Hz is two refreshes) does not count it as
/// one more.
pub fn refreshes(interval_ms: f64, period_ms: f64) -> u32 {
    (interval_ms / period_ms).round().max(0.0) as u32
}

/// The refreshes a frame may take and still meet the 30 fps goal: those
/// that fit in `BUDGET_MS`, two at 60 Hz, four at 120 Hz (owner,
/// 2026-12-13; app-mvp.md, Validation, "Frame rate").
pub fn refreshes_allowed(period_ms: f64) -> u32 {
    ((BUDGET_MS / period_ms) + 1e-6).floor().max(1.0) as u32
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
    let passes = ScenePasses::new(
        &gpu.device,
        &gpu.queue,
        FORMAT,
        RESOLUTION,
        1.0,
        options.features,
    );
    let mut timer = GpuTimer::new(&gpu);
    let mut recorder = Recorder::new(options, passes.render_size(), timer.is_some());
    loop {
        let now = Instant::now();
        if recorder.done(now) {
            break;
        }
        recorder.advance(now);
        let time = recorder.elapsed(now);
        passes.write_uniforms(
            &gpu.queue,
            &SceneUniforms::new(&recorder.camera, passes.render_size(), time),
        );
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
    recorder.finish()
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
    fn two_refreshes_at_60_hz_meet_the_goal() {
        let p60 = 1000.0 / 60.0;
        let p120 = 1000.0 / 120.0;
        assert_eq!(refreshes_allowed(p60), 2);
        assert_eq!(refreshes_allowed(p120), 4);
        assert_eq!(refreshes(16.9, p60), 1);
        assert_eq!(refreshes(33.4, p60), 2); // jitter past 33.3 ms
        assert_eq!(refreshes(49.0, p60), 3);
        assert_eq!(refreshes(34.0, p120), 4);
    }

    #[test]
    fn the_scripted_flight_stays_inside_the_precision_bound() {
        // 60 s at SPEED, plus the warm-up, from the origin.
        assert!(SPEED * (60.0 + WARMUP.as_secs_f32()) < 50_000.0);
        assert!((-1.0..=1.0).contains(&steer(0.0)));
        assert!((steer(12.0) + 0.3).abs() < 1e-6);
    }

    /// A recorder of `seconds` requested whose frames, all one 60 Hz
    /// refresh long, stop at `recorded` seconds.
    fn recorded_run(headless: bool, seconds: f32, recorded: f64) -> Recorder {
        let mut options = Options::new(seconds);
        options.headless = headless;
        let mut r = Recorder::new(options, RESOLUTION, false);
        r.refresh_hz = Some(60.0);
        let n = (recorded * 60.0).round() as usize;
        r.frames = (1..=n)
            .map(|i| Frame {
                time_s: i as f64 / 60.0,
                interval_ms: 1000.0 / 60.0,
                gpu_scene_ms: None,
                gpu_frame_ms: None,
                pos: [0.0; 3],
                heading: 0.0,
            })
            .collect();
        r
    }

    #[test]
    fn a_cut_short_run_does_not_pass() {
        // The owner's windowed run: 1,066 frames of a 60 s run, every one
        // well inside the budget.
        let r = recorded_run(false, 60.0, 1066.0 / 60.0);
        assert_eq!(r.frames.len(), 1066);
        assert!(!r.complete());
        let s = r.summary();
        assert!(!s.contains("PASS"), "{s}");
        assert!(s.contains("FAIL (cut short)"), "{s}");
        assert!(
            s.contains("17.77 s recorded (1066 frames) of 60 s requested"),
            "{s}"
        );
        assert!(s.contains("warning: cut short"), "{s}");
    }

    #[test]
    fn a_whole_run_passes_and_reports_what_it_recorded() {
        let r = recorded_run(false, 60.0, 60.0);
        assert!(r.complete());
        let s = r.summary();
        assert!(s.contains("PASS (at least 99%)"), "{s}");
        assert!(
            s.contains("60.00 s recorded (3600 frames) of 60 s requested"),
            "{s}"
        );
        assert!(!s.contains("cut short"), "{s}");
        // A frame short of a very short run is still whole.
        assert!(recorded_run(false, 1.0, 59.0 / 60.0).complete());
        assert!(!recorded_run(false, 60.0, 0.0).complete());
    }

    #[test]
    fn headless_says_cut_short_but_no_pass_or_fail() {
        for recorded in [5.0, 2.0] {
            let s = recorded_run(true, 5.0, recorded).summary();
            assert!(!s.contains("PASS") && !s.contains("FAIL"), "{s}");
            assert_eq!(s.contains("cut short"), recorded < 5.0, "{s}");
        }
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
