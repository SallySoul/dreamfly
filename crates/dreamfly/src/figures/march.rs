//! The height-field march figure (report-figures.md §3.2): one ray's march,
//! sample by sample, with the terrain under it.
//!
//! `march` (scene.wgsl) keeps no record of its steps, and the figures do not
//! change it (report-figures.md, Non-goals). So a compute entry point,
//! appended to the scene shader as the tests' are, runs a **traced copy of
//! `march`'s loop** (`TRACE_WGSL`, `traced_march`) that calls the shader's
//! own `lod_octaves`, `terrain_height` and `scene_ball` and writes each step
//! to a storage buffer; the same invocation then runs `march` itself on the
//! same ray. `traced_march_agrees_with_march` requires the two to give the
//! same hit, the same `march_steps` and the same `march_octaves`, bit for
//! bit, so a change to `march` that the copy does not follow fails it.
//!
//! The shader is specialized with `FEATURE_TREES = false` and the cone
//! pre-pass off, so the march starts at `NEAR`, from the camera, and the
//! figure shows the height-field march alone.
//!
//! The ray is the one through the image's vertical center line (in the
//! heading's vertical plane: the camera does not roll at a pose) at a
//! chosen row of the 1280×720 frame, pitched down so that it hits within
//! about 500 m, where `lod_octaves` is 11 all along it; so
//! `terrain::height(·, 11)` is the surface every sample saw. The row is
//! chosen from candidate rows (`ROWS`) by the rule `Trace::qualifies`
//! checks: no rejected relaxed step, a crossing refined by the secant,
//! every sample at 11 octaves, the hit within `MAX_HIT_M`.

use super::{Compare, Generated};
use crate::camera::Camera;
use crate::compute::scene_compute;
use crate::gpu::Gpu;
use crate::scene::{Features, SCENE_WGSL};
use crate::terrain;

/// The pose whose camera the ray starts from, as `(name, x, z, heading in
/// degrees)`: a pose of this figure's own, recorded in the manifest and
/// not in the tests (owner, 2026-12-14; report-figures.md, Decisions). No
/// ray from the named poses (start, ridge, peaks, valley) ends at a
/// crossing: 0 of 1,440 (`survey_rows`).
pub const POSE: (&str, f32, f32, f32) = ("heightfield-march", -2100.0, -1400.0, 225.0);

/// The candidate rows: pixel rows (their centers, from the top of the
/// 1280×720 frame) through the image's vertical center line,
/// `first + step * i` for `i < count`. Each is traced; `ROW` is the one
/// drawn.
pub const ROWS: (f32, f32, u32) = (560.5, 1.0, 64);

/// The row drawn: one of `ROWS`, chosen by the rule in `Trace::qualifies`
/// (report-figures.md, Step notes, step 2).
pub const ROW: f32 = 600.5;

/// The hit must be within this distance: `lod_octaves` is 11 up to about
/// 610 m (a pixel spans `0.0016 t`), so one profile, `height(·, 11)`, is
/// the surface every sample saw.
pub const MAX_HIT_M: f32 = 500.0;

/// `MAX_STEPS` in scene.wgsl (`march_constants_match` checks it): a trace
/// holds at most this many samples, plus the two refinement points.
const MAX_STEPS: u32 = 300;

/// `vec4`s per traced ray: four of header, then two per record.
const HEADER: usize = 4;
const RECORDS: usize = MAX_STEPS as usize + 2;
const TRACE_LEN: usize = HEADER + 2 * RECORDS;

/// The traced copy of `march` and its entry point, appended to the scene
/// shader. `{…}` are filled in by `trace_source`.
///
/// `traced_march` is `march` (scene.wgsl) line for line, with these
/// changes only: its step and octave counts go to `trace_steps` and
/// `trace_octaves` instead of `march_steps` and `march_octaves`, it sets
/// no `march_*` variable for shading, it calls `trace_record` at each
/// sample it evaluates, and it keeps each refinement point's `t` in
/// `trace_refine_t`, which `trace_main` records once the march returns
/// (recorded inside the loop, they changed the compiler's rounding). Keep it in step with `march`:
/// `traced_march_agrees_with_march` fails when it is not.
const TRACE_WGSL: &str = r#"
@group(0) @binding(2) var<storage, read_write> out: array<vec4<f32>>;

const TRACE_HEADER: u32 = 4u;
const TRACE_LEN: u32 = {trace_len}u;
const TRACE_ROW0: f32 = {row0};
const TRACE_ROW_STEP: f32 = {row_step};
const TRACE_COUNT: u32 = {count}u;

// What a record is (its third component, b.z).
const KIND_SAFE: f32 = 0.0;      // a sample reached by a safe step (or the first)
const KIND_RELAXED: f32 = 1.0;   // reached by a relaxed step, the overlap check passed
const KIND_REJECTED: f32 = 2.0;  // reached by a relaxed step, the overlap check failed
const KIND_RESTART: f32 = 3.0;   // a late start that failed (never, from NEAR)
const KIND_REFINE: f32 = 4.0;    // a false-position point of the crossing

var<private> trace_base: u32;
var<private> trace_n: u32;
var<private> trace_steps: i32;
var<private> trace_octaves: f32;
// The refinement points, kept here and written once the march returns
// (trace_main): written to the buffer inside the refinement loop, they
// changed how the GPU's compiler rounded the loop's arithmetic, and the
// copy's hit then differed from march's by a few ulps on about a quarter
// of the rays that cross (report-figures.md, Step notes, step 2).
var<private> trace_refine_t: array<f32, 2>;
var<private> trace_refine_n: u32;

// One record: (t, p) and (dy, ball, kind, octaves). For a refinement
// point, dy is its height above the terrain and ball is 0.
fn trace_record(t: f32, p: vec3<f32>, dy: f32, ball: f32, kind: f32, oct: f32) {
    let i = trace_base + TRACE_HEADER + 2u * trace_n;
    out[i] = vec4<f32>(t, p);
    out[i + 1u] = vec4<f32>(dy, ball, kind, oct);
    trace_n += 1u;
}

// march (scene.wgsl), traced.
fn traced_march(ro: vec3<f32>, rd: vec3<f32>, t_start: f32) -> f32 {
    var t = max(NEAR, t_start);
    let begun_late = t > NEAR;
    if (ro.y > TERRAIN_TOP) {
        if (rd.y >= 0.0) {
            return -1.0;
        }
        t = max(t, (ro.y - TERRAIN_TOP) / -rd.y);
    }
    var t_prev = t;
    var dy_prev = 0.0;
    var ball_prev = 0.0;
    var relaxed = false;
    var step = 0.0;
    trace_steps = 0;
    trace_octaves = 0.0;
    trace_refine_n = 0u;
    var first = true;
    for (var i = 0; i < MAX_STEPS; i++) {
        if (t > FAR) {
            return -1.0;
        }
        let p = ro + rd * t;
        if (p.y > TERRAIN_TOP && rd.y >= 0.0) {
            return -1.0;
        }
        let oct = lod_octaves(t);
        trace_steps += 1;
        trace_octaves += ceil(oct);
        let h = terrain_height(p.xz, oct);
        let dy = p.y - h;
        let ball = scene_ball(p, dy, h, t);
        if (first && begun_late && (dy < 0.0 || ball < 0.0)) {
            trace_record(t, p, dy, ball, KIND_RESTART, oct);
            first = false;
            t = NEAR;
            continue;
        }
        first = false;
        if (relaxed && ball_prev + abs(ball) < step) {
            trace_record(t, p, dy, ball, KIND_REJECTED, oct);
            relaxed = false;
            t = t_prev + ball_prev;
            continue;
        }
        trace_record(t, p, dy, ball, select(KIND_SAFE, KIND_RELAXED, relaxed), oct);
        if (dy < 0.0) {
            var a = t_prev;
            var fa = dy_prev;
            var b = t;
            var fb = dy;
            for (var k = 0; k < 2; k++) {
                let m = a + (b - a) * fa / (fa - fb);
                let q = ro + rd * m;
                let fm = q.y - terrain_height(q.xz, lod_octaves(m));
                trace_refine_t[k] = m;
                trace_refine_n = u32(k) + 1u;
                if (fm < 0.0) {
                    b = m;
                    fb = fm;
                } else {
                    a = m;
                    fa = fm;
                }
            }
            return a + (b - a) * fa / (fa - fb);
        }
        if (ball_tree && ball < HIT_PER_METER * t) {
            return t;
        }
        if (dy < HIT_PER_METER * t) {
            if (dy_prev > dy) {
                return t + min(dy * (t - t_prev) / (dy_prev - dy), t - t_prev);
            }
            return t;
        }
        t_prev = t;
        dy_prev = dy;
        ball_prev = ball;
        relaxed = true;
        step = RELAX * ball;
        t += step;
    }
    return select(-1.0, t, dy_prev < 0.02 * t);
}

// One invocation per candidate row: the traced copy, then march itself, on
// the ray through (the image's center column, the row).
@compute @workgroup_size(1)
fn trace_main(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= TRACE_COUNT) {
        return;
    }
    let row = TRACE_ROW0 + TRACE_ROW_STEP * f32(id.x);
    let ro = u.cam_pos;
    let rd = camera_ray(vec2<f32>(0.5 * u.resolution.x, row));
    trace_base = id.x * TRACE_LEN;
    trace_n = 0u;
    let traced = traced_march(ro, rd, NEAR);
    // The refinement points: their t as the copy computed them; the point
    // and its height above the terrain recomputed here with march's own
    // operations (ro + rd * m, terrain_height at lod_octaves(m)).
    for (var k = 0u; k < trace_refine_n; k++) {
        let m = trace_refine_t[k];
        let q = ro + rd * m;
        let om = lod_octaves(m);
        trace_record(m, q, q.y - terrain_height(q.xz, om), 0.0, KIND_REFINE, om);
    }
    let marched = march(ro, rd, NEAR);
    out[trace_base] = vec4<f32>(rd, f32(trace_n));
    out[trace_base + 1u] = vec4<f32>(traced, f32(trace_steps), trace_octaves, 0.0);
    out[trace_base + 2u] = vec4<f32>(marched, f32(march_steps), march_octaves, 0.0);
    out[trace_base + 3u] = vec4<f32>(ro, row);
}
"#;

/// The traced shader: the scene shader with `TRACE_WGSL` appended, for the
/// candidate rows `rows`.
fn trace_source(rows: (f32, f32, u32)) -> String {
    let (row0, row_step, count) = rows;
    let code = TRACE_WGSL
        .replace("{trace_len}", &TRACE_LEN.to_string())
        .replace("{row0}", &format!("{row0:?}"))
        .replace("{row_step}", &format!("{row_step:?}"))
        .replace("{count}", &count.to_string());
    format!("{SCENE_WGSL}\n{code}")
}

/// The ray's pitch below the horizon in degrees, for the camera at `POSE`
/// and the image row `row`, computed on the CPU (in `f64`, from the
/// camera's basis, as `camera_ray` does): for the manifest, which needs no
/// GPU.
fn pitch_down_deg(row: f32) -> f64 {
    let (_, x, z, heading) = POSE;
    let camera = Camera::at(x, z, heading.to_radians());
    let b = camera.basis();
    let ndc_y = (720.0 - 2.0 * f64::from(row)) / 720.0;
    let t = (0.5 * f64::from(camera.fov_y)).tan();
    let rd: Vec<f64> = (0..3)
        .map(|i| ndc_y * t * f64::from(b.up[i]) + f64::from(b.fwd[i]))
        .collect();
    let len = rd.iter().map(|v| v * v).sum::<f64>().sqrt();
    -(rd[1] / len).asin().to_degrees()
}

/// The figure's entry in `manifest.json` (report-figures.md §2): the
/// pose, the candidate rows, the one chosen and the rule it was chosen
/// by. Fixed, so `--figures octaves` alone needs no GPU to write it.
pub fn manifest_entry() -> String {
    let (name, x, z, heading) = POSE;
    let (first, step, count) = ROWS;
    let last = first + step * (count - 1) as f32;
    format!(
        r#"    "heightfield-march": {{
      "kind": "derived",
      "command": "cargo run --release -- --figures heightfield-march",
      "data": "heightfield-march-data.tex",
      "drawing": "heightfield-march.tex",
      "functions": "scene.wgsl march, traced (figures/march.rs, checked against march bit for bit), with lod_octaves, terrain_height and scene_ball; terrain::height(x, z, 11) for the profile",
      "features": "FEATURE_TREES and FEATURE_CONE off: the height-field march alone, from NEAR",
      "pose": {{ "name": "{name}", "x": {x}, "z": {z}, "heading_deg": {heading} }},
      "ray": "through the image's center column (the heading's vertical plane) at a pixel row of 1280x720, fov 60 degrees",
      "candidate_rows": {{ "first": {first}, "last": {last}, "step": {step} }},
      "row": {ROW},
      "pitch_down_deg": {pitch:.2},
      "rule": "hit within {MAX_HIT_M} m, lod_octaves 11 at every point, no rejected relaxed step, and a crossing refined by the secant; the row chosen among the candidates that meet it is the one in design_docs/proposals/report-figures.md, Step notes, step 2",
      "profile": {{ "step_m": {PROFILE_STEP_M}, "simplification": "Douglas-Peucker on the vertical distance", "tolerance_m": {PROFILE_TOLERANCE_M} }},
      "gpu_numbers": "written to the millimeter; --check compares them within 1 mm"
    }}"#,
        pitch = pitch_down_deg(ROW),
    )
}

/// What a traced point is (`KIND_*` in `TRACE_WGSL`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Safe,
    Relaxed,
    Rejected,
    Restart,
    Refine,
}

/// One point the march evaluated.
#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub t: f32,
    /// The point `ro + rd * t` as the GPU computed it. The figure draws
    /// from `t` (`plane`); the tests check the point against the CPU's
    /// terrain and ground track.
    #[cfg_attr(not(test), allow(dead_code))]
    pub p: [f32; 3],
    /// The height above the terrain (`terrain_height` at `oct`).
    pub dy: f32,
    /// The safe ball, `0.35 dy` (`scene_ball` without trees); 0 for a
    /// refinement point.
    pub ball: f32,
    pub kind: Kind,
    /// `lod_octaves(t)`.
    pub oct: f32,
}

/// One candidate ray's march, traced, and `march`'s own result on it.
#[derive(Clone, Debug)]
pub struct Trace {
    pub row: f32,
    pub ro: [f32; 3],
    pub rd: [f32; 3],
    pub samples: Vec<Sample>,
    /// The traced copy's hit, step count and octave count.
    pub traced: (f32, f32, f32),
    /// `march`'s: its return value, `march_steps`, `march_octaves`.
    pub marched: (f32, f32, f32),
}

impl Trace {
    pub fn rejected(&self) -> usize {
        self.samples
            .iter()
            .filter(|s| s.kind == Kind::Rejected)
            .count()
    }

    pub fn refined(&self) -> bool {
        self.samples.iter().any(|s| s.kind == Kind::Refine)
    }

    /// The pitch below the horizon, in degrees.
    pub fn pitch_down_deg(&self) -> f64 {
        -f64::from(self.rd[1]).asin().to_degrees()
    }

    /// Whether the trace and `march` agree bit for bit.
    pub fn agrees(&self) -> bool {
        let (a, b) = (self.traced, self.marched);
        a.0.to_bits() == b.0.to_bits()
            && a.1.to_bits() == b.1.to_bits()
            && a.2.to_bits() == b.2.to_bits()
    }

    /// The figure's rule for a ray (report-figures.md §3.2): it hits within
    /// `MAX_HIT_M`, every point it evaluates is at the full 11 octaves, no
    /// relaxed step was rejected (the vocabulary has no mark for one), and
    /// it ends at a crossing refined by the secant. `Err` says which fails.
    pub fn qualifies(&self) -> Result<(), String> {
        let t = self.traced.0;
        if !(t > 0.0 && t <= MAX_HIT_M) {
            return Err(format!("hit at {t} m, not within {MAX_HIT_M} m"));
        }
        let full = terrain::MAX_OCTAVES as f32;
        if let Some(s) = self.samples.iter().find(|s| s.oct != full) {
            return Err(format!("{} octaves at t = {}", s.oct, s.t));
        }
        if self.rejected() > 0 {
            return Err(format!("{} rejected relaxed step(s)", self.rejected()));
        }
        if !self.refined() {
            return Err("no crossing: it stopped within the hit tolerance".into());
        }
        Ok(())
    }
}

/// Traces every candidate row of `ROWS` from `POSE`'s camera, on the GPU.
pub fn trace_candidates(gpu: &Gpu) -> Vec<Trace> {
    let (_, x, z, heading) = POSE;
    trace_rows(gpu, (x, z, heading), ROWS)
}

/// Traces the rows `rows` from the camera at the pose `(x, z, heading in
/// degrees)`.
fn trace_rows(gpu: &Gpu, (x, z, heading): (f32, f32, f32), rows: (f32, f32, u32)) -> Vec<Trace> {
    let camera = Camera::at(x, z, heading.to_radians());
    let features = Features {
        cone: false,
        trees: false,
        ..Features::ALL
    };
    let count = rows.2;
    let out = scene_compute(
        gpu,
        &trace_source(rows),
        "trace_main",
        &camera,
        features,
        count * TRACE_LEN as u32,
        (count, 1),
    );
    out.chunks(TRACE_LEN).map(parse_trace).collect()
}

fn parse_trace(v: &[[f32; 4]]) -> Trace {
    let [rx, ry, rz, n] = v[0];
    let [ox, oy, oz, row] = v[3];
    let samples = (0..n as usize)
        .map(|i| {
            let [t, px, py, pz] = v[HEADER + 2 * i];
            let [dy, ball, kind, oct] = v[HEADER + 2 * i + 1];
            let kind = match kind as u32 {
                0 => Kind::Safe,
                1 => Kind::Relaxed,
                2 => Kind::Rejected,
                3 => Kind::Restart,
                4 => Kind::Refine,
                k => panic!("no record kind {k}"),
            };
            Sample {
                t,
                p: [px, py, pz],
                dy,
                ball,
                kind,
                oct,
            }
        })
        .collect();
    Trace {
        row,
        ro: [ox, oy, oz],
        rd: [rx, ry, rz],
        samples,
        traced: (v[1][0], v[1][1], v[1][2]),
        marched: (v[2][0], v[2][1], v[2][2]),
    }
}

/// The figure's data: the chosen ray's trace and the terrain under it.
pub struct HeightfieldMarch {
    pub trace: Trace,
    /// The terrain's profile along the ray's ground track, `(s, h)`: the
    /// horizontal distance from the camera and `terrain::height(·, 11)`,
    /// simplified (`PROFILE_TOLERANCE_M`).
    pub profile: Vec<(f32, f32)>,
    /// The drawn range: `s` from 0 to `s_max`, `y` from `y_min` to `y_max`.
    pub s_max: f32,
    pub y_min: f32,
    pub y_max: f32,
    /// The magnified inset's window around the crossing: `(s_min, s_max,
    /// y_min, y_max)`.
    pub zoom: (f32, f32, f32, f32),
}

/// The profile is sampled every `PROFILE_STEP_M` and simplified to within
/// `PROFILE_TOLERANCE_M`, 5 cm: at the figure's 1:1 scale, about half a
/// point per meter in a sigconf column, the drawn line is within about
/// 0.025 pt of the samples (0.036 pt in the long form's wider build).
const PROFILE_STEP_M: f64 = 0.25;
const PROFILE_TOLERANCE_M: f64 = 0.05;

impl HeightfieldMarch {
    /// Traces the candidates, takes `ROW`, checks it, and samples the
    /// terrain under it.
    pub fn compute(gpu: &Gpu) -> Result<Self, String> {
        let traces = trace_candidates(gpu);
        for t in &traces {
            println!(
                "heightfield-march: row {:5.1} pitch {:5.2} deg down: hit {:8.3} m, \
                 {:3} points, {} rejected, crossing {}, agrees {}: {}",
                t.row,
                t.pitch_down_deg(),
                t.traced.0,
                t.samples.len(),
                t.rejected(),
                t.refined(),
                t.agrees(),
                match t.qualifies() {
                    Ok(()) => "qualifies".to_string(),
                    Err(why) => why,
                }
            );
        }
        let trace = traces
            .into_iter()
            .find(|t| t.row == ROW)
            .ok_or_else(|| format!("row {ROW} is not one of the candidates"))?;
        if !trace.agrees() {
            return Err(format!(
                "the traced march no longer agrees with march on row {ROW}: \
                 traced {:?}, march {:?}; keep traced_march in step with march",
                trace.traced, trace.marched
            ));
        }
        trace.qualifies().map_err(|why| {
            format!(
                "row {ROW} no longer meets the figure's rule ({why}); \
                 choose another row from the candidates above (march.rs, ROW)"
            )
        })?;
        Ok(Self::from_trace(trace))
    }

    fn from_trace(trace: Trace) -> Self {
        let hit = trace.traced.0;
        let s_hit = hit * horizontal(trace.rd);
        // A margin past the hit, rounded out to 10 m.
        let s_max = ((s_hit * 1.08) / 10.0).ceil() * 10.0;
        let n = (f64::from(s_max) / PROFILE_STEP_M).round() as usize;
        let h: Vec<f32> = (0..=n)
            .map(|i| {
                let (x, z) = ground_track(i as f64 * PROFILE_STEP_M);
                terrain::height(x, z, terrain::MAX_OCTAVES)
            })
            .collect();
        let keep = super::simplify(&h, PROFILE_TOLERANCE_M);
        let profile: Vec<(f32, f32)> = keep
            .into_iter()
            .map(|i| ((i as f64 * PROFILE_STEP_M) as f32, h[i]))
            .collect();
        let lowest = profile.iter().map(|p| p.1).fold(f32::MAX, f32::min);
        let y_min = ((lowest - 5.0) / 10.0).floor() * 10.0;
        // Room for the camera and every sample's ball above it.
        let top = trace
            .samples
            .iter()
            .map(|s| plane(&trace, s.t).1 + s.ball.max(0.0))
            .fold(trace.ro[1], f32::max);
        let y_max = ((top + 5.0) / 10.0).ceil() * 10.0;
        // The inset: the secant's ends and the two samples it joins, with
        // 2 m to spare, rounded out to meters.
        let (above, below) = crossing(&trace);
        let mut pts = Vec::new();
        for smp in [above, below] {
            let (s, y) = plane(&trace, smp.t);
            pts.push((s, y));
            pts.push((s, y - smp.dy));
        }
        let fold = |f: fn(f32, f32) -> f32, init: f32, get: fn(&(f32, f32)) -> f32| {
            pts.iter().map(get).fold(init, f)
        };
        let zoom = (
            (fold(f32::min, f32::MAX, |p| p.0) - 2.0).floor(),
            (fold(f32::max, f32::MIN, |p| p.0) + 2.0).ceil(),
            (fold(f32::min, f32::MAX, |p| p.1) - 2.0).floor(),
            (fold(f32::max, f32::MIN, |p| p.1) + 2.0).ceil(),
        );
        Self {
            trace,
            profile,
            s_max,
            y_min,
            y_max,
            zoom,
        }
    }

    /// `heightfield-march-data.tex`. GPU numbers are written to the
    /// millimeter and compared within it; every other line (the comments,
    /// the table headers, the terrain profile and the values computed on
    /// the CPU) is compared exactly (report-figures.md §7).
    pub fn data_file(&self) -> Generated {
        let tr = &self.trace;
        let mut out = Lines::default();
        out.cpu(
            "% Generated by `cargo run --release -- --figures heightfield-march`; do not edit.\n\
             % Inputs and provenance: manifest.json.",
        );
        let (name, x, z, heading) = POSE;
        out.cpu(&format!(
            "% One ray's march (scene.wgsl, march; traced, and checked against march bit\n\
             % for bit), in the ray's vertical plane: s is the horizontal distance from\n\
             % the camera and y the height, both in meters, at 1:1. The camera of the\n\
             % {name} pose {x},{z},{heading}; the ray through the image's center column at\n\
             % row {ROW} of 1280x720, {pitch:.2} degrees below the horizon; no trees, no\n\
             % cone pre-pass. GPU numbers are written to the millimeter.",
            pitch = pitch_down_deg(ROW),
        ));
        // The drawn range and the inset's window: whole meters, rounded
        // out from the GPU's samples (y_min from the CPU's profile).
        out.gpu(&format!("\\def\\dfMarchXmax{{{}}}", self.s_max));
        out.cpu(&format!("\\def\\dfMarchYmin{{{}}}", self.y_min));
        out.gpu(&format!("\\def\\dfMarchYmax{{{}}}", self.y_max));
        let (zs0, zs1, zy0, zy1) = self.zoom;
        out.gpu(&format!("\\def\\dfMarchZoomXmin{{{zs0}}}"));
        out.gpu(&format!("\\def\\dfMarchZoomXmax{{{zs1}}}"));
        out.gpu(&format!("\\def\\dfMarchZoomYmin{{{zy0}}}"));
        out.gpu(&format!("\\def\\dfMarchZoomYmax{{{zy1}}}"));
        // The camera's height: the CPU's flight model (`Camera::at`).
        out.cpu(&format!("\\def\\dfMarchCameraY{{{}}}", mm(camera().pos[1])));
        let (hs, hy) = plane(tr, tr.traced.0);
        out.gpu(&format!("\\def\\dfMarchHitS{{{}}}", mm(hs)));
        out.gpu(&format!("\\def\\dfMarchHitY{{{}}}", mm(hy)));
        let (bs, by) = plane(tr, crossing(tr).1.t);
        out.gpu(&format!("\\def\\dfMarchBelowS{{{}}}", mm(bs)));
        out.gpu(&format!("\\def\\dfMarchBelowY{{{}}}", mm(by)));
        // The terrain: CPU, `terrain::height`, every vertex an exact value.
        out.cpu(
            "% The terrain under the ray: terrain::height(x, z, 11) along its ground track.\n\
             \\pgfplotstableread{\n\
             s h",
        );
        for (s, h) in &self.profile {
            out.cpu(&format!("{s} {h}"));
        }
        out.cpu("}\\dfMarchTerrain%");
        // The samples: s, y, dy, the safe ball r = 0.35 dy, relaxed or not.
        out.cpu(
            "% The march's samples, in order: s, y, the height dy above the terrain, the\n\
             % safe ball r = 0.35 dy, and relaxed: 1 if a relaxed step (1.5 r) reached it.\n\
             \\pgfplotstableread{\n\
             s y dy r relaxed",
        );
        for smp in tr.samples.iter().filter(|s| s.kind != Kind::Refine) {
            let (s, y) = plane(tr, smp.t);
            out.gpu(&format!(
                "{} {} {} {} {}",
                mm(s),
                mm(y),
                mm(smp.dy),
                mm(smp.ball),
                u8::from(smp.kind == Kind::Relaxed)
            ));
        }
        out.cpu("}\\dfMarchSamples%");
        // The crossing: the terrain under the last sample above and the
        // first below (the secant's ends), and the two false-position
        // points.
        let (above, below) = crossing(tr);
        out.cpu(
            "% The secant: the terrain under the last sample above and under the first\n\
             % below (s, h = y - dy), whose chord meets the ray at the first refinement.\n\
             \\pgfplotstableread{\n\
             s h",
        );
        for smp in [above, below] {
            let (s, y) = plane(tr, smp.t);
            out.gpu(&format!("{} {}", mm(s), mm(y - smp.dy)));
        }
        out.cpu("}\\dfMarchSecant%");
        out.cpu(
            "% The two refinement points (false position): s, y, dy.\n\
             \\pgfplotstableread{\n\
             s y dy",
        );
        for smp in tr.samples.iter().filter(|s| s.kind == Kind::Refine) {
            let (s, y) = plane(tr, smp.t);
            out.gpu(&format!("{} {} {}", mm(s), mm(y), mm(smp.dy)));
        }
        out.cpu("}\\dfMarchRefine%");
        Generated {
            file: "heightfield-march-data.tex".into(),
            text: out.text,
            compare: Compare::PerLine(out.modes),
        }
    }
}

/// A data file's lines and how `--check` compares each.
#[derive(Default)]
struct Lines {
    text: String,
    modes: Vec<Compare>,
}

impl Lines {
    fn push(&mut self, lines: &str, mode: Compare) {
        for line in lines.split('\n') {
            self.text.push_str(line);
            self.text.push('\n');
            self.modes.push(mode.clone());
        }
    }

    /// Computed on the CPU, or fixed text: compared exactly.
    fn cpu(&mut self, lines: &str) {
        self.push(lines, Compare::Exact);
    }

    /// GPU numbers: compared within a millimeter.
    fn gpu(&mut self, lines: &str) {
        self.push(lines, Compare::Numbers(super::MILLIMETER));
    }
}

/// The camera at `POSE`, as the CPU's flight model places it (the GPU's
/// `u.cam_pos` is this position, exactly).
fn camera() -> Camera {
    let (_, x, z, heading) = POSE;
    Camera::at(x, z, heading.to_radians())
}

/// The crossing: the last sample above the terrain and the first below.
fn crossing(tr: &Trace) -> (&Sample, &Sample) {
    let samples: Vec<&Sample> = tr
        .samples
        .iter()
        .filter(|s| s.kind != Kind::Refine)
        .collect();
    (samples[samples.len() - 2], samples[samples.len() - 1])
}

/// `|rd.xz|`: the horizontal distance per meter along the ray.
fn horizontal(rd: [f32; 3]) -> f32 {
    (rd[0] * rd[0] + rd[2] * rd[2]).sqrt()
}

/// The point at `t` in the ray's vertical plane: `(s, y)`, the horizontal
/// distance from the camera and the height (in `f64`, then `f32`).
fn plane(tr: &Trace, t: f32) -> (f32, f32) {
    let (t, h) = (f64::from(t), f64::from(horizontal(tr.rd)));
    let y = f64::from(tr.ro[1]) + f64::from(tr.rd[1]) * t;
    ((t * h) as f32, y as f32)
}

/// The ground track at horizontal distance `s` from the camera: `(x, z)`,
/// along the pose's heading, `(sin, cos)`. Computed on the CPU alone, from
/// the pose, so the terrain profile is exact and compared byte for byte:
/// the ray through the center column lies in the heading's vertical plane
/// (the camera does not roll at a pose), so its ground track is this line
/// (`samples_sit_on_the_drawn_terrain` checks it against the GPU's points).
fn ground_track(s: f64) -> (f32, f32) {
    let (_, _, _, heading) = POSE;
    let pos = camera().pos;
    let (sh, ch) = f64::from(heading).to_radians().sin_cos();
    let x = f64::from(pos[0]) + s * sh;
    let z = f64::from(pos[2]) + s * ch;
    (x as f32, z as f32)
}

/// A GPU number to the millimeter.
fn mm(v: f32) -> String {
    format!("{v:.3}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gpu() -> Gpu {
        pollster::block_on(Gpu::new(Gpu::instance(), None))
            .expect("this test needs a GPU (the owner's Mac has one)")
    }

    /// The survey behind `POSE` (report-figures.md, Step notes, step 2):
    /// every row of the lower half of the frame, through its center column,
    /// at the four named poses and at a grid of 12 × 12 positions 700 m
    /// apart × 8 headings; how many rays cross, how many meet the rule,
    /// and how many disagree with `march`. Run by hand (a minute or so):
    /// `cargo test --release survey_rows -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn survey_rows() {
        let gpu = gpu();
        let named = [
            ("start", 0.0, 0.0, 0.0f32),
            ("ridge", 0.0, -2000.0, 136.0),
            ("peaks", 3500.0, -5750.0, 131.0),
            ("valley", 1200.0, -900.0, 200.0),
        ];
        let grid = (-6..6).flat_map(|gx| {
            (-6..6).flat_map(move |gz| {
                (0..8).map(move |hd| {
                    (
                        "grid",
                        gx as f32 * 700.0,
                        gz as f32 * 700.0,
                        hd as f32 * 45.0,
                    )
                })
            })
        });
        for (set, poses) in [
            ("named poses", named.to_vec()),
            ("grid", grid.collect::<Vec<_>>()),
        ] {
            let (mut rays, mut crossing, mut near, mut rule, mut disagree) = (0, 0, 0, 0, 0);
            for (name, x, z, heading) in poses {
                for t in trace_rows(&gpu, (x, z, heading), (360.5, 1.0, 360)) {
                    rays += 1;
                    disagree += usize::from(!t.agrees());
                    if t.refined() {
                        crossing += 1;
                        near += usize::from(t.traced.0 <= MAX_HIT_M);
                    }
                    if t.qualifies().is_ok() {
                        rule += 1;
                        println!(
                            "{name} {x},{z},{heading} row {}: pitch {:.2}, hit {:.1} m, {} points",
                            t.row,
                            t.pitch_down_deg(),
                            t.traced.0,
                            t.samples.len()
                        );
                    }
                }
            }
            println!(
                "{set}: {rays} rays; {crossing} cross ({near} within {MAX_HIT_M} m); \
                 {rule} meet the rule; {disagree} disagree with march"
            );
        }
    }

    #[test]
    fn march_constants_match() {
        assert!(SCENE_WGSL.contains(&format!("const MAX_STEPS: i32 = {MAX_STEPS};")));
        let (first, step, count) = ROWS;
        assert!(
            (0..count).any(|i| first + step * i as f32 == ROW),
            "ROW is a candidate"
        );
        // The traced copy names the shader's own functions.
        for f in [
            "lod_octaves(t)",
            "terrain_height(p.xz, oct)",
            "scene_ball(p, dy, h, t)",
        ] {
            assert!(TRACE_WGSL.contains(f), "{f}");
        }
    }

    /// The traced copy of `march` and `march` itself, on the figure's ray:
    /// the same hit, `march_steps` and `march_octaves`, bit for bit; every
    /// point at 11 octaves; and the figure's rule holds.
    #[test]
    fn traced_march_agrees_with_march() {
        let gpu = gpu();
        let traces = trace_candidates(&gpu);
        let trace = traces.iter().find(|t| t.row == ROW).expect("ROW traced");
        assert!(
            trace.agrees(),
            "traced {:?}, march {:?}",
            trace.traced,
            trace.marched
        );
        let full = terrain::MAX_OCTAVES as f32;
        assert!(trace.samples.iter().all(|s| s.oct == full));
        assert_eq!(trace.qualifies(), Ok(()));
        // The trace's own counts are its records': one step per evaluated
        // sample (refinements are not steps), and each at 11 octaves.
        let steps = trace
            .samples
            .iter()
            .filter(|s| s.kind != Kind::Refine)
            .count();
        assert_eq!(trace.traced.1, steps as f32);
        assert_eq!(trace.traced.2, steps as f32 * full);
        // Every candidate agrees too, whatever its rule.
        for t in &traces {
            assert!(
                t.agrees(),
                "row {}: {:?} vs {:?}",
                t.row,
                t.traced,
                t.marched
            );
        }
    }

    /// The samples' heights above the terrain are `terrain::height`'s, to
    /// within the shader's agreement with it (a centimeter here), so the
    /// one profile drawn is the surface the samples saw; and each safe ball
    /// is 0.35 of its height.
    #[test]
    fn samples_sit_on_the_drawn_terrain() {
        let figure = HeightfieldMarch::compute(&gpu()).unwrap();
        let tr = &figure.trace;
        for s in &tr.samples {
            let h = terrain::height(s.p[0], s.p[2], terrain::MAX_OCTAVES);
            assert!(((s.p[1] - s.dy) - h).abs() < 0.01, "{s:?}: {h}");
            if s.kind != Kind::Refine {
                assert_eq!(s.ball, 0.35 * s.dy, "{s:?}");
            }
        }
        // The ground track is the samples' (x, z).
        for s in &tr.samples {
            let (sp, _) = plane(tr, s.t);
            let (x, z) = ground_track(f64::from(sp));
            assert!((x - s.p[0]).abs() < 0.01 && (z - s.p[2]).abs() < 0.01);
        }
    }
}
