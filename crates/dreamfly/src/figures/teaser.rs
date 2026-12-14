//! The teaser figure, and the long form's frame (report-figures.md §3.4,
//! §4): a frame rendered by the application, as `--screenshot` renders it.
//!
//! It is the one `rendered` figure: a GPU frame, not a function of the code
//! that `--check` can recompute and compare (a GPU's rounding moves pixels).
//! So instead it records what made it: the commit (from a clean tree: the
//! tool refuses otherwise), the pose and the camera position, the size,
//! render scale, features and time, and the GPU adapter, in `manifest.json`
//! (with the date) and in the PNG's own text chunks. `--check` keeps the
//! committed entry, checks that the PNG is there and names the same commit,
//! and warns, without failing, when a file the frame depends on (`INPUTS`)
//! changed since that commit (Decisions, Q6).

use crate::camera::Camera;
use crate::gpu::Gpu;
use crate::scene::Features;
use crate::screenshot;
use std::path::Path;
use std::process::Command;

/// The PNG's name in `<out>/<topic>/`.
pub(super) const FILE: &str = "teaser.png";

/// The pose: `valley`, `X,Z,HEADING` in meters and degrees (Decisions, Q3;
/// the shadow test's pose).
const POSE_NAME: &str = "valley";
const POSE: (f32, f32, f32) = (1200.0, -900.0, 200.0);

/// The time the frame is rendered at, as `--screenshot` does.
const TIME: f32 = 0.0;

/// The render scale `screenshot::render` uses (it passes 1 to the scene
/// passes): every pixel shaded.
const RENDER_SCALE: f32 = 1.0;

/// The files the frame depends on, from the repository's root (§4): a
/// change to one after the recorded commit makes the PNG stale.
pub(super) const INPUTS: [&str; 5] = [
    "crates/dreamfly/shaders/",
    "crates/dreamfly/src/scene.rs",
    "crates/dreamfly/src/terrain.rs",
    "crates/dreamfly/src/camera.rs",
    "crates/dreamfly/src/screenshot.rs",
];

/// What `--figures teaser` made: the PNG's bytes and its manifest entry.
pub(super) struct Teaser {
    pub png: Vec<u8>,
    pub entry: String,
}

/// The provenance, as the PNG's text chunks and the manifest state it.
struct Provenance {
    commit: String,
    camera: [f32; 3],
    adapter: String,
    date: String,
}

impl Provenance {
    fn size(&self) -> String {
        format!("{}x{}", screenshot::SIZE.0, screenshot::SIZE.1)
    }

    fn pose(&self) -> String {
        format!("{},{},{}", POSE.0, POSE.1, POSE.2)
    }

    fn features() -> String {
        // Features::ALL, by name: every one on.
        let all = Features::ALL;
        let on = [
            all.terrain,
            all.shading,
            all.fog,
            all.cone,
            all.trees,
            all.shadows,
            all.sky,
        ];
        assert!(
            on.iter().all(|&f| f),
            "the teaser is rendered with every feature"
        );
        format!("all: {}", Features::NAMES.join(", "))
    }

    /// The PNG's tEXt chunks, keyword and text. No date: a rerun at the
    /// same commit must give the same bytes (§4).
    fn chunks(&self) -> Vec<(&'static str, String)> {
        let [x, y, z] = self.camera;
        vec![
            ("Software", "dreamfly --figures teaser".into()),
            ("Source", "design_docs/proposals/report-figures.md".into()),
            ("Commit", self.commit.clone()),
            ("Pose", format!("{POSE_NAME} {}", self.pose())),
            ("Camera", format!("{x},{y},{z}")),
            ("Size", self.size()),
            ("Render scale", RENDER_SCALE.to_string()),
            ("Features", Self::features()),
            ("Time", TIME.to_string()),
            ("Adapter", self.adapter.clone()),
        ]
    }

    /// The manifest's entry, in the manifest's fixed form (`figures.rs`
    /// reads it back by its first and last lines: `kept_entry`).
    fn entry(&self) -> String {
        let [x, y, z] = self.camera;
        let inputs: Vec<String> = INPUTS.iter().map(|p| format!("\"{p}\"")).collect();
        format!(
            r#"    "teaser": {{
      "kind": "rendered",
      "command": "cargo run --release -- --figures teaser",
      "file": "{FILE}",
      "render": "screenshot::render, the code path of --screenshot; no panel",
      "pose": {{ "name": "{POSE_NAME}", "x": {px}, "z": {pz}, "heading_deg": {ph} }},
      "camera_m": [{x}, {y}, {z}],
      "size": [{w}, {h}],
      "render_scale": {RENDER_SCALE},
      "features": "{features}",
      "time_s": {TIME},
      "commit": "{commit}",
      "date": "{date}",
      "adapter": "{adapter}",
      "inputs": [{inputs}],
      "stale_when": "a file in inputs changed since commit: --check warns (Decisions, Q6)"
    }}"#,
            px = POSE.0,
            pz = POSE.1,
            ph = POSE.2,
            w = screenshot::SIZE.0,
            h = screenshot::SIZE.1,
            features = Self::features(),
            commit = self.commit,
            date = self.date,
            adapter = self.adapter.replace('"', "'"),
            inputs = inputs.join(", "),
        )
    }
}

impl Teaser {
    /// Renders the pose with `screenshot::render`, after checking that the
    /// tree the binary was built from is clean (§2).
    pub fn render(gpu: &Gpu) -> Result<Self, String> {
        let commit = clean_commit()?;
        let camera = Camera::at(POSE.0, POSE.1, POSE.2.to_radians());
        let info = gpu.adapter.get_info();
        let provenance = Provenance {
            commit,
            camera: camera.pos,
            adapter: format!("{} ({:?})", info.name, info.backend),
            date: today(),
        };
        let pixels = screenshot::render(gpu, &camera, TIME)?;
        let png = encode(&pixels, &provenance.chunks())?;
        let [x, y, z] = camera.pos;
        println!(
            "teaser: pose {POSE_NAME} {}, camera at {x:.0}, {y:.0}, {z:.0} m, commit {}, {}",
            provenance.pose(),
            provenance.commit,
            provenance.adapter
        );
        Ok(Self {
            png,
            entry: provenance.entry(),
        })
    }
}

/// The frame as a PNG, as `screenshot::write_png` writes it (RGBA8, sRGB),
/// with the provenance as tEXt chunks.
fn encode(rgba: &[u8], chunks: &[(&str, String)]) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    let (width, height) = screenshot::SIZE;
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    for (keyword, text) in chunks {
        encoder
            .add_text_chunk(keyword.to_string(), text.clone())
            .map_err(|e| format!("PNG text {keyword}: {e}"))?;
    }
    let mut writer = encoder
        .write_header()
        .map_err(|e| format!("PNG header: {e}"))?;
    writer
        .write_image_data(rgba)
        .map_err(|e| format!("PNG data: {e}"))?;
    writer.finish().map_err(|e| format!("PNG: {e}"))?;
    Ok(bytes)
}

/// A PNG's tEXt chunks, keyword and text.
pub(super) fn text_chunks(path: &Path) -> Result<Vec<(String, String)>, String> {
    let bytes =
        std::fs::read(path).map_err(|e| format!("could not read {}: {e}", path.display()))?;
    let reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .map_err(|e| format!("{}: not a PNG: {e}", path.display()))?;
    Ok(reader
        .info()
        .uncompressed_latin1_text
        .iter()
        .map(|c| (c.keyword.clone(), c.text.clone()))
        .collect())
}

/// Runs `git` with `args` from the current directory; its output, trimmed.
fn git(args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .args(args)
        .output()
        .map_err(|e| format!("could not run git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim_end().to_string())
}

/// `HEAD`'s commit, if `crates/` and `Cargo.lock` have no change from it,
/// tracked or not (`git status --porcelain -- crates Cargo.lock` empty, §2);
/// else the refusal. `:(top)` makes the paths the repository root's,
/// wherever the binary is run from.
fn clean_commit() -> Result<String, String> {
    let status = git(&[
        "status",
        "--porcelain",
        "--",
        ":(top)crates",
        ":(top)Cargo.lock",
    ])?;
    if !status.is_empty() {
        return Err(format!(
            "the teaser is rendered from a clean tree, so that its commit says \
             what made it (report-figures.md §2); commit or set aside these \
             first:\n{status}"
        ));
    }
    git(&["rev-parse", "HEAD"])
}

/// The files of `INPUTS` that differ from `commit` in the working tree
/// (committed since, or not committed), and those added and not tracked.
/// An error if `commit` is not in this repository.
pub(super) fn changed_since(commit: &str) -> Result<Vec<String>, String> {
    git(&["cat-file", "-e", &format!("{commit}^{{commit}}")])
        .map_err(|_| format!("commit {commit} is not in this repository"))?;
    let paths: Vec<String> = INPUTS.iter().map(|p| format!(":(top){p}")).collect();
    let mut args = vec!["diff", "--name-only", commit, "--"];
    args.extend(paths.iter().map(String::as_str));
    let mut changed: Vec<String> = git(&args)?.lines().map(str::to_string).collect();
    let mut untracked = vec![
        "ls-files",
        "--others",
        "--exclude-standard",
        "--full-name",
        "--",
    ];
    untracked.extend(paths.iter().map(String::as_str));
    changed.extend(git(&untracked)?.lines().map(str::to_string));
    changed.retain(|l| !l.is_empty());
    Ok(changed)
}

/// The commit an entry of the manifest records (`"commit": "…"`).
pub(super) fn recorded_commit(entry: &str) -> Option<&str> {
    let start = entry.find("\"commit\": \"")? + "\"commit\": \"".len();
    let len = entry[start..].find('"')?;
    Some(&entry[start..start + len])
}

/// Today's date in UTC, `YYYY-MM-DD`.
fn today() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let (y, m, d) = civil_from_days((secs / 86_400) as i64);
    format!("{y:04}-{m:02}-{d:02}")
}

/// The proleptic Gregorian date `days` after 1970-01-01.
///
/// Source: https://howardhinnant.github.io/date_algorithms.html#civil_from_days
/// (Howard Hinnant, "chrono-Compatible Low-Level Date Algorithms". No
/// `dreamfly.bib` key: a tool's date, not a technique the report credits.)
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_gregorian() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(-1), (1969, 12, 31));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
        assert_eq!(civil_from_days(20_801), (2026, 12, 14));
    }

    fn provenance() -> Provenance {
        Provenance {
            commit: "0123abc".into(),
            camera: [1200.0, 708.25, -900.0],
            adapter: "Apple M1 Max (Metal)".into(),
            date: "2026-12-14".into(),
        }
    }

    /// The entry names its commit where `recorded_commit` looks, and has the
    /// first and last lines `figures::kept_entry` reads it back by.
    #[test]
    fn the_entry_records_its_commit() {
        let entry = provenance().entry();
        assert_eq!(recorded_commit(&entry), Some("0123abc"));
        assert!(entry.starts_with("    \"teaser\": {\n"));
        assert!(entry.ends_with("\n    }"));
        assert!(entry.contains("\"date\": \"2026-12-14\""));
        assert!(entry.contains("\"camera_m\": [1200, 708.25, -900]"));
    }

    /// The PNG carries its provenance, and nothing that changes between two
    /// runs at one commit (no date).
    #[test]
    fn the_png_carries_its_provenance() {
        let (w, h) = screenshot::SIZE;
        let pixels = vec![0u8; (w * h * 4) as usize];
        let p = provenance();
        let bytes = encode(&pixels, &p.chunks()).unwrap();
        assert_eq!(bytes, encode(&pixels, &p.chunks()).unwrap());
        let dir = std::env::temp_dir().join(format!("dreamfly-teaser-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("t.png");
        std::fs::write(&path, &bytes).unwrap();
        let chunks = text_chunks(&path).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        let get = |k: &str| {
            chunks
                .iter()
                .find(|(kw, _)| kw == k)
                .map(|(_, t)| t.as_str())
        };
        assert_eq!(get("Commit"), Some("0123abc"));
        assert_eq!(get("Pose"), Some("valley 1200,-900,200"));
        assert_eq!(get("Camera"), Some("1200,708.25,-900"));
        assert_eq!(get("Size"), Some("1280x720"));
        assert_eq!(get("Render scale"), Some("1"));
        assert_eq!(get("Time"), Some("0"));
        assert_eq!(get("Adapter"), Some("Apple M1 Max (Metal)"));
        assert!(get("Features").unwrap().starts_with("all: terrain"));
        assert!(chunks.iter().all(|(_, t)| !t.contains("2026")));
    }
}
