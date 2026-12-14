//! `--figures`: the report's figures, made from the application's own code
//! (design_docs/proposals/report-figures.md).
//!
//! Each figure's numbers are written as a small generated `.tex` file of
//! inline pgfplots tables, `<name>-data.tex`, which a hand-written drawing
//! file beside it, `<name>.tex`, `\input`s and draws (§1). The files live in
//! `tex/figures/<topic>/`, with a `manifest.json` saying what made each one
//! (§2). They are committed, an exception to "generated output goes to
//! `build/`" (`AGENTS.md`, "Conventions"), and `--check` keeps them honest:
//! it regenerates them into `build/` and compares (§7).
//!
//! ```text
//! dreamfly --figures [NAME…] [--out DIR] [--check DIR]
//! ```
//!
//! Made so far: `octaves` (step 1), `heightfield-march` (step 2, in
//! `figures/march.rs`), `forest` (step 3, in `figures/forest.rs`) and
//! `teaser` (step 4, in `figures/teaser.rs`: a rendered frame, made only
//! when named). The others are refused with the step that adds them.

mod forest;
mod march;
mod teaser;

use crate::gpu::Gpu;
use crate::terrain;
use std::fmt::Write as _;
use std::path::PathBuf;

/// Where `--figures` writes when no `--out` is given (repo-root `build/`):
/// never into `tex/` unless asked for.
pub const DEFAULT_OUT: &str = "build/figures";

/// The topic every figure so far belongs to: its files are in
/// `<out>/<TOPIC>/`.
const TOPIC: &str = "procedural-landscape";

/// The figures the proposal plans, and the step that adds each one not
/// made yet.
const PLANNED: &[(&str, &str)] = &[
    ("octaves", "step 1"),
    ("heightfield-march", "step 2"),
    ("forest", "step 3"),
    ("teaser", "step 4"),
    ("frametime", "step 5"),
];

/// The figures this build can make.
const MADE: &[&str] = &["octaves", "heightfield-march", "forest", "teaser"];

/// The derived ones (computed from the code; report-figures.md §1): made
/// with no `NAME`, and compared by `--check`.
const DERIVED: &[&str] = &["octaves", "heightfield-march", "forest"];

/// The rendered ones (a GPU frame, report-figures.md §2): made only when
/// named, from a clean tree, and kept in the manifest when the derived
/// ones are regenerated; `--check` reports them stale, without failing.
const RENDERED: &[&str] = &["teaser"];

/// A millimeter, in the figures' unit (meters): GPU numbers are written to
/// it and compared within it (report-figures.md §7).
const MILLIMETER: f64 = 1e-3;

/// `--figures` and its options.
#[derive(Debug, PartialEq)]
pub struct Options {
    /// The figures to make; empty means every derived one.
    pub names: Vec<String>,
    /// Where to write: `<out>/<topic>/…`.
    pub out: PathBuf,
    /// With `--check DIR`: compare what was written with `DIR/<topic>/…`.
    pub check: Option<PathBuf>,
}

impl Options {
    pub fn new() -> Self {
        Self {
            names: Vec::new(),
            out: DEFAULT_OUT.into(),
            check: None,
        }
    }

    /// `--figures [NAME…] [--out DIR] [--check DIR]`, the arguments after
    /// `--figures`.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let mut options = Self::new();
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--out" => options.out = args.next().ok_or("--out takes a directory")?.into(),
                "--check" => {
                    options.check = Some(args.next().ok_or("--check takes a directory")?.into())
                }
                flag if flag.starts_with('-') => {
                    return Err(format!("unrecognized --figures option: {flag}"));
                }
                name => {
                    match PLANNED.iter().find(|(planned, _)| *planned == name) {
                        None => {
                            let names: Vec<_> = PLANNED.iter().map(|(n, _)| *n).collect();
                            return Err(format!(
                                "no figure named {name}; the figures are {}",
                                names.join(", ")
                            ));
                        }
                        Some((_, step)) if !MADE.contains(&name) => {
                            return Err(format!(
                                "the {name} figure is not made yet \
                                 (report-figures.md, {step})"
                            ));
                        }
                        Some(_) => {}
                    }
                    if !options.names.iter().any(|n| n == name) {
                        options.names.push(name.to_string());
                    }
                }
            }
        }
        if options.check.is_some()
            && let Some(name) = options
                .names
                .iter()
                .find(|n| RENDERED.contains(&n.as_str()))
        {
            // A frame is not recomputed and compared: --check keeps its entry
            // and reports it stale instead (report-figures.md §4, §7).
            return Err(format!(
                "--check compares the derived figures; {name} is rendered: \
                 make it without --check"
            ));
        }
        if options
            .check
            .as_ref()
            .is_some_and(|c| same_dir(c, &options.out))
        {
            // Compared with itself, the check would always pass.
            return Err(format!(
                "--out and --check are both {}: the check would compare the \
                 files with themselves",
                options.out.display()
            ));
        }
        Ok(options)
    }
}

/// Whether `a` and `b` name the same directory, however they are written
/// (`tex/figures`, `./tex/figures/`, an absolute path, a symlink): both
/// resolved by the file system when they exist, else made absolute with
/// their `.` components dropped.
fn same_dir(a: &std::path::Path, b: &std::path::Path) -> bool {
    let resolve = |p: &std::path::Path| {
        std::fs::canonicalize(p).unwrap_or_else(|_| {
            std::path::absolute(p)
                .unwrap_or_else(|_| p.to_path_buf())
                .components()
                .collect()
        })
    };
    resolve(a) == resolve(b)
}

/// How `--check` compares a generated file with the committed one
/// (report-figures.md §7).
#[derive(Clone, Debug, PartialEq)]
enum Compare {
    /// Data computed on the CPU: byte for byte.
    Exact,
    /// Data from the GPU (the march figure): the same text, but each number
    /// within this many units (1 mm, as the data is in meters), so that a
    /// last-bit difference in a GPU's arithmetic does not fail the check.
    Numbers(f64),
    /// Line by line, each line its own way: a file that mixes GPU numbers
    /// with text and CPU data (the march figure's), so that only the GPU
    /// numbers have a tolerance. One entry per line.
    PerLine(Vec<Compare>),
}

/// One generated file: its name in `<out>/<topic>/` and its text.
struct Generated {
    file: String,
    text: String,
    compare: Compare,
}

/// A data file's lines and how `--check` compares each.
#[derive(Default)]
pub(super) struct Lines {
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
    pub(super) fn cpu(&mut self, lines: &str) {
        self.push(lines, Compare::Exact);
    }

    /// GPU numbers: compared within a millimeter.
    pub(super) fn gpu(&mut self, lines: &str) {
        self.push(lines, Compare::Numbers(MILLIMETER));
    }
}

/// A GPU number to the millimeter: how the march and forest figures write
/// the GPU's numbers, which `--check` compares within a millimeter.
pub(super) fn mm(v: f32) -> String {
    format!("{v:.3}")
}

/// Makes the figures `options` names, writes them under `options.out`, and
/// with `--check` compares them with the committed ones.
pub fn run(options: Options) -> Result<(), String> {
    let names: Vec<&str> = if options.names.is_empty() {
        DERIVED.to_vec()
    } else {
        options.names.iter().map(String::as_str).collect()
    };
    let mut files = Vec::new();
    let mut gpu = None;
    let mut png = None;
    // The rendered entries of the manifest: made now, or kept from the
    // committed manifest (`--check`'s directory, else `--out`'s), so that a
    // frame's commit, date and adapter survive a regeneration of the
    // derived figures.
    let previous = options.check.as_ref().unwrap_or(&options.out);
    let previous =
        std::fs::read_to_string(previous.join(TOPIC).join("manifest.json")).unwrap_or_default();
    let mut rendered: Vec<(&str, String)> = RENDERED
        .iter()
        .filter_map(|name| kept_entry(&previous, name).map(|e| (*name, e)))
        .collect();
    for name in &names {
        match *name {
            "octaves" => files.push(Octaves::compute().data_file()),
            "heightfield-march" => {
                if gpu.is_none() {
                    gpu = Some(pollster::block_on(Gpu::new(Gpu::instance(), None))?);
                }
                let gpu = gpu.as_ref().expect("opened above");
                files.push(march::HeightfieldMarch::compute(gpu)?.data_file());
            }
            "forest" => {
                if gpu.is_none() {
                    gpu = Some(pollster::block_on(Gpu::new(Gpu::instance(), None))?);
                }
                let gpu = gpu.as_ref().expect("opened above");
                files.push(forest::Forest::compute(gpu)?.data_file());
            }
            "teaser" => {
                if gpu.is_none() {
                    gpu = Some(pollster::block_on(Gpu::new(Gpu::instance(), None))?);
                }
                let gpu = gpu.as_ref().expect("opened above");
                let made = teaser::Teaser::render(gpu)?;
                rendered.retain(|(n, _)| *n != "teaser");
                rendered.push(("teaser", made.entry));
                png = Some(made.png);
            }
            other => unreachable!("{other} is refused by Options::parse"),
        }
    }
    // The manifest has every derived figure's entry whichever were asked
    // for: they are fixed descriptions of the inputs, cheap to write.
    files.push(Generated {
        file: "manifest.json".into(),
        text: manifest(&rendered),
        compare: Compare::Exact,
    });

    let dir = options.out.join(TOPIC);
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("could not create {}: {e}", dir.display()))?;
    for f in &files {
        let path = dir.join(&f.file);
        std::fs::write(&path, &f.text)
            .map_err(|e| format!("could not write {}: {e}", path.display()))?;
        println!("wrote {}", path.display());
    }
    if let Some(png) = png {
        let path = dir.join(teaser::FILE);
        std::fs::write(&path, png)
            .map_err(|e| format!("could not write {}: {e}", path.display()))?;
        println!("wrote {}", path.display());
    }

    let Some(check) = options.check else {
        return Ok(());
    };
    let committed = check.join(TOPIC);
    let mut stale = Vec::new();
    for f in &files {
        let path = committed.join(&f.file);
        let old = std::fs::read_to_string(&path).unwrap_or_default();
        if let Err(why) = same(&f.text, &old, &f.compare) {
            stale.push(format!("{}: {why}", path.display()));
        }
    }
    // The rendered figures: there, naming the commit the manifest does, and
    // stale (a warning) when their inputs changed since.
    for (name, entry) in &rendered {
        match check_rendered(&committed, name, entry) {
            Ok(warnings) => {
                for w in warnings {
                    eprintln!("warning: {w}");
                }
            }
            Err(why) => stale.push(why),
        }
    }
    if stale.is_empty() {
        println!(
            "figures: {} file(s) in {} match the code",
            files.len(),
            committed.display()
        );
        Ok(())
    } else {
        Err(format!(
            "these figure files no longer match the code or the manifest:\n  {}\n\
             regenerate them with `cargo run --release -- --figures --out {}` \
             and read the figures again",
            stale.join("\n  "),
            check.display()
        ))
    }
}

/// Whether `new` and `old` agree under `compare`; if not, where they first
/// differ.
fn same(new: &str, old: &str, compare: &Compare) -> Result<(), String> {
    if old.is_empty() {
        return Err("missing or empty".into());
    }
    agree(new, old, compare)
}

/// `same`, for text that may be empty (one line of a `PerLine` file).
fn agree(new: &str, old: &str, compare: &Compare) -> Result<(), String> {
    match compare {
        Compare::PerLine(modes) => {
            let (a, b): (Vec<_>, Vec<_>) = (new.lines().collect(), old.lines().collect());
            if a.len() != b.len() || new.ends_with('\n') != old.ends_with('\n') {
                return Err(format!("{} lines, not {}", a.len(), b.len()));
            }
            assert_eq!(modes.len(), a.len(), "one comparison per line");
            for (i, ((x, y), mode)) in a.iter().zip(&b).zip(modes).enumerate() {
                agree(x, y, mode).map_err(|why| match mode {
                    Compare::Exact => format!("line {} differs", i + 1),
                    _ => format!("line {}: {why}", i + 1),
                })?;
            }
            Ok(())
        }
        Compare::Exact if new == old => Ok(()),
        Compare::Exact => {
            let line = new
                .lines()
                .zip(old.lines())
                .position(|(a, b)| a != b)
                .unwrap_or(new.lines().count().min(old.lines().count()));
            Err(format!("differs from line {}", line + 1))
        }
        Compare::Numbers(tolerance) => {
            let a: Vec<_> = new.split_whitespace().collect();
            let b: Vec<_> = old.split_whitespace().collect();
            if a.len() != b.len() {
                return Err(format!("{} words, not {}", a.len(), b.len()));
            }
            // Numbers written to the millimeter and a millimeter apart may
            // parse a hair more than `tolerance` apart.
            let tolerance = tolerance * (1.0 + 1e-6);
            for (x, y) in a.iter().zip(&b) {
                if x == y {
                    continue;
                }
                // A word may hold a number inside other text, as
                // `\def\dfMarchHitS{411.403}` does: the text around the
                // numbers must match, and the numbers within tolerance.
                let (p, q) = (pieces(x), pieces(y));
                let close = p.len() == q.len()
                    && p.iter().zip(&q).all(|pair| match pair {
                        (Piece::Number(u), Piece::Number(v)) => (u - v).abs() <= tolerance,
                        (Piece::Text(u), Piece::Text(v)) => u == v,
                        _ => false,
                    });
                if !close {
                    return Err(format!("{y} is now {x}"));
                }
            }
            Ok(())
        }
    }
}

/// A word of a data file, split into numbers and the text between them.
#[derive(Debug, PartialEq)]
enum Piece<'a> {
    Text(&'a str),
    Number(f64),
}

/// Splits `word` into its numbers (an optional `-`, digits, and a `.` with
/// more digits) and the text around them.
fn pieces(word: &str) -> Vec<Piece<'_>> {
    let bytes = word.as_bytes();
    let mut out = Vec::new();
    let (mut i, mut text) = (0, 0);
    while i < bytes.len() {
        let start = i;
        let mut j = i + usize::from(bytes[i] == b'-');
        let digits = j;
        while j < bytes.len() && (bytes[j].is_ascii_digit() || bytes[j] == b'.') {
            j += 1;
        }
        match word[start..j].parse::<f64>() {
            Ok(v) if j > digits => {
                if text < start {
                    out.push(Piece::Text(&word[text..start]));
                }
                out.push(Piece::Number(v));
                i = j;
                text = j;
            }
            _ => i += 1,
        }
    }
    if text < bytes.len() {
        out.push(Piece::Text(&word[text..]));
    }
    out
}

/// A rendered figure in the committed directory `committed`: its file must
/// be there and name, in its text chunks, the commit its manifest entry
/// records (else an error); the warnings say whether it is stale, that is
/// whether a file it depends on changed since that commit (report-figures.md
/// §4; Decisions, Q6: a warning, not a failure).
fn check_rendered(
    committed: &std::path::Path,
    name: &str,
    entry: &str,
) -> Result<Vec<String>, String> {
    assert_eq!(name, "teaser", "the one rendered figure so far");
    let path = committed.join(teaser::FILE);
    let commit = teaser::recorded_commit(entry)
        .ok_or_else(|| format!("manifest.json: the {name} entry records no commit"))?;
    let chunks = teaser::text_chunks(&path)?;
    let png_commit = chunks.iter().find(|(k, _)| k == "Commit").map(|(_, t)| t);
    if png_commit.map(String::as_str) != Some(commit) {
        return Err(format!(
            "{}: its Commit text chunk is {png_commit:?}, the manifest's {commit}",
            path.display()
        ));
    }
    Ok(match teaser::changed_since(commit) {
        Ok(changed) if changed.is_empty() => {
            println!("figures: {name} is rendered at {commit}; its inputs have not changed since");
            Vec::new()
        }
        Ok(changed) => vec![format!(
            "{} is stale: rendered at {commit}, and its inputs changed since:\n    {}\n  \
             remake it from a clean tree with `cargo run --release -- --figures {name} \
             --out tex/figures` and read it again (report-figures.md §4)",
            path.display(),
            changed.join("\n    ")
        )],
        Err(why) => vec![format!(
            "{}: cannot tell whether it is stale: {why}",
            path.display()
        )],
    })
}

/// The entry for `name` in a manifest written by `manifest`, as it stands
/// there: from its line `    "name": {` to the next line that is `    }`
/// or `    },` (the manifest's fixed form; `teaser.rs` tests it), without
/// the comma. `None` if it has none.
fn kept_entry(manifest: &str, name: &str) -> Option<String> {
    let first = format!("    \"{name}\": {{\n");
    let start = manifest.find(&first)?;
    let rest = &manifest[start..];
    let end = rest
        .find("\n    }\n")
        .into_iter()
        .chain(rest.find("\n    },\n"))
        .min()?;
    Some(rest[..end + "\n    }".len()].to_string())
}

/// `manifest.json`: per generated file, what made it (report-figures.md
/// §2). Written whole, in a fixed order, so it compares byte for byte.
/// Derived figures record no commit: the check proves they match every
/// commit at which it passes. The rendered entries come last, as made or
/// kept (`run`).
fn manifest(rendered: &[(&str, String)]) -> String {
    let rendered: String = rendered.iter().map(|(_, e)| format!(",\n{e}")).collect();
    let o = Octaves::layout();
    format!(
        r#"{{
  "topic": "{TOPIC}",
  "proposal": "design_docs/proposals/report-figures.md",
  "figures": {{
    "octaves": {{
      "kind": "derived",
      "command": "cargo run --release -- --figures octaves",
      "data": "octaves-data.tex",
      "drawing": "octaves.tex",
      "function": "terrain::profile_height(x, z, octaves, damped)",
      "line": {{
        "from": [{x0}, {z0}],
        "to": [{x0}, {z1}],
        "why": "the start pose 0,0,0 along its heading (+z): the valley the flight begins in and the peaks ahead",
        "step_m": {step}
      }},
      "octaves": [{octaves}],
      "damped": [true, false],
      "simplification": {{
        "method": "Douglas-Peucker on the vertical distance, which is at least the perpendicular one",
        "tolerance_pt": {tol_pt},
        "panel_height_pt": {panel},
        "y_range_m": [{ymin}, {ymax}],
        "tolerance_m": {tol_m}
      }}
    }},
{march},
{forest}{rendered}
  }}
}}
"#,
        x0 = LINE_X,
        z0 = 0,
        z1 = LINE_LENGTH,
        step = 1,
        octaves = OCTAVES.map(|n| n.to_string()).join(", "),
        tol_pt = TOLERANCE_PT,
        panel = PANEL_HEIGHT_PT,
        ymin = o.ymin,
        ymax = o.ymax,
        tol_m = o.tolerance_m(),
        march = march::manifest_entry(),
        forest = forest::manifest_entry(),
    )
}

// --- The octaves figure (report-figures.md §3.1) ---------------------------

/// The profile line: `x = LINE_X`, `z` from 0 to `LINE_LENGTH` meters,
/// sampled every meter. It starts at the start pose (`0,0,0`) and runs
/// along its heading, `+z`: over the valley the flight begins in and up the
/// peaks ahead, the start screenshot's view.
const LINE_X: f32 = 0.0;
const LINE_LENGTH: u32 = 4000;

/// The octave counts of the four panels: 1, 2, 4, and all the shader uses
/// near the camera.
const OCTAVES: [u32; 4] = [1, 2, 4, terrain::MAX_OCTAVES];

/// Each panel's plot height in TeX points, as the drawing sets it
/// (`\dfOctavesPanelHeight`, written into the data file so the two cannot
/// differ): about 1 cm, so the four panels with the x axis fill the 5 cm
/// the placeholder planned.
const PANEL_HEIGHT_PT: f64 = 28.0;

/// The drawn line is within this many points of the function at the
/// printed size (report-figures.md §3.1).
const TOLERANCE_PT: f64 = 0.05;

/// One profile's vertices as `(s, h)`: the distance along the line and the
/// height, both in meters; `h` is `profile_height` at that point, exactly.
type Vertices = Vec<(u32, f32)>;

/// The figure's data: for each octave count, the damped and the undamped
/// profile, each simplified to its vertices.
pub struct Octaves {
    layout: Layout,
    /// `(octaves, damped, vertices)`.
    curves: Vec<(u32, bool, Vertices)>,
}

/// The shared vertical range of the panels and the tolerance it gives.
struct Layout {
    ymin: f64,
    ymax: f64,
}

impl Layout {
    /// 0.05 pt at the printed size, in meters of height: the vertical scale
    /// is the panel's height over the y range. The vertical distance is
    /// independent of the figure's width, so the bound holds in the
    /// report's column and in the long form's wider article build alike.
    fn tolerance_m(&self) -> f64 {
        TOLERANCE_PT * (self.ymax - self.ymin) / PANEL_HEIGHT_PT
    }
}

impl Octaves {
    /// The 1 m samples of one profile: `h` at `s = 0, 1, …, LINE_LENGTH`.
    fn samples(octaves: u32, damped: bool) -> Vec<f32> {
        (0..=LINE_LENGTH)
            .map(|s| terrain::profile_height(LINE_X, s as f32, octaves, damped))
            .collect()
    }

    /// The y range, fixed so the manifest can state it without sampling:
    /// every profile's lowest and highest point, rounded out to 100 m
    /// (`octaves_layout_covers_every_profile` checks it).
    fn layout() -> Layout {
        Layout {
            ymin: 200.0,
            ymax: 2100.0,
        }
    }

    pub fn compute() -> Self {
        let layout = Self::layout();
        let tolerance = layout.tolerance_m();
        let mut curves = Vec::new();
        for &octaves in &OCTAVES {
            for damped in [true, false] {
                let h = Self::samples(octaves, damped);
                let keep = simplify(&h, tolerance);
                let vertices = keep.into_iter().map(|i| (i as u32, h[i])).collect();
                curves.push((octaves, damped, vertices));
            }
        }
        Self { layout, curves }
    }

    /// The pgfplots table's macro name for one curve, e.g.
    /// `\dfOctavesDampedOne`.
    fn table_name(octaves: u32, damped: bool) -> String {
        let count = match octaves {
            1 => "One",
            2 => "Two",
            4 => "Four",
            11 => "Eleven",
            n => unreachable!("no table name for {n} octaves"),
        };
        let kind = if damped { "Damped" } else { "Undamped" };
        format!("\\dfOctaves{kind}{count}")
    }

    /// `octaves-data.tex`. Heights are written in the shortest form that
    /// reads back as the same `f32` (Rust's `Display`), so every plotted
    /// vertex is an exact value of the function.
    fn data_file(&self) -> Generated {
        let mut t = String::new();
        t.push_str(
            "% Generated by `cargo run --release -- --figures octaves`; do not edit.\n\
             % Inputs and provenance: manifest.json.\n",
        );
        let _ = writeln!(
            t,
            "% The terrain's height h in meters along the line x = {LINE_X}, z = s for\n\
             % s from 0 to {LINE_LENGTH} m (the start pose along +z), after 1, 2, 4 and\n\
             % {} octaves, with the slope damping and without; sampled every 1 m and\n\
             % simplified (Douglas-Peucker) to within {TOLERANCE_PT} pt at the printed size.",
            terrain::MAX_OCTAVES
        );
        let _ = writeln!(t, "\\def\\dfOctavesYmin{{{}}}", self.layout.ymin);
        let _ = writeln!(t, "\\def\\dfOctavesYmax{{{}}}", self.layout.ymax);
        let _ = writeln!(t, "\\def\\dfOctavesPanelHeight{{{PANEL_HEIGHT_PT}pt}}");
        for (octaves, damped, vertices) in &self.curves {
            t.push_str("\\pgfplotstableread{\ns h\n");
            for (s, h) in vertices {
                let _ = writeln!(t, "{s} {h}");
            }
            // `%`: no command name ends the line (chktex warning 1).
            let _ = writeln!(t, "}}{}%", Self::table_name(*octaves, *damped));
        }
        Generated {
            file: "octaves-data.tex".into(),
            text: t,
            compare: Compare::Exact,
        }
    }
}

/// Douglas–Peucker simplification of the polyline `(i, h[i])`, measuring
/// each sample's vertical distance from the chord (at least its
/// perpendicular distance, so the result is within `tolerance` either
/// way): the indices of the vertices kept, first and last included, in
/// order. Every sample is then within `tolerance` of the line through the
/// kept vertices.
///
/// Source: https://doi.org/10.3138/FM57-6770-U75U-7727
/// (Douglas and Peucker, "Algorithms for the reduction of the number of
/// points required to represent a digitized line or its caricature", The
/// Canadian Cartographer 10(2), 1973. No `dreamfly.bib` key yet.)
fn simplify(h: &[f32], tolerance: f64) -> Vec<usize> {
    let mut keep = vec![false; h.len()];
    if h.is_empty() {
        return Vec::new();
    }
    let last = h.len() - 1;
    keep[0] = true;
    keep[last] = true;
    let mut spans = vec![(0, last)];
    while let Some((a, b)) = spans.pop() {
        if b <= a + 1 {
            continue;
        }
        let (worst, distance) = ((a + 1)..b)
            .map(|i| (i, chord_distance(h, a, b, i)))
            .fold((a, -1.0), |w, c| if c.1 > w.1 { c } else { w });
        if distance > tolerance {
            keep[worst] = true;
            spans.push((a, worst));
            spans.push((worst, b));
        }
    }
    (0..h.len()).filter(|&i| keep[i]).collect()
}

/// `|h[i] - chord(i)|`, the chord being the straight line from `(a, h[a])`
/// to `(b, h[b])`; in `f64`, as a reader measures the printed line.
fn chord_distance(h: &[f32], a: usize, b: usize, i: usize) -> f64 {
    let t = (i - a) as f64 / (b - a) as f64;
    let chord = h[a] as f64 + t * (h[b] as f64 - h[a] as f64);
    (h[i] as f64 - chord).abs()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parses_options() {
        assert_eq!(Options::parse(&[]), Ok(Options::new()));
        let mut expected = Options::new();
        expected.names = vec!["octaves".into()];
        expected.out = "tex/figures".into();
        expected.check = Some("x".into());
        assert_eq!(
            Options::parse(&args(&["octaves", "--out", "tex/figures", "--check", "x"])),
            Ok(expected)
        );
        assert!(Options::parse(&args(&["clouds"])).is_err());
        let later = Options::parse(&args(&["frametime"])).unwrap_err();
        assert!(later.contains("step 5"), "{later}");
        assert!(Options::parse(&args(&["teaser"])).is_ok());
        // A frame is not compared; --check reports it stale instead.
        let rendered = Options::parse(&args(&["teaser", "--check", "tex/figures"]));
        assert!(rendered.unwrap_err().contains("rendered"));
        assert!(Options::parse(&args(&["--out"])).is_err());
        assert!(Options::parse(&args(&["--fast"])).is_err());
        // Compared with itself, the check would always pass.
        let same_dir = Options::parse(&args(&["--out", "tex/figures", "--check", "tex/figures"]));
        assert!(same_dir.unwrap_err().contains("both"));
        let cwd = std::env::current_dir().unwrap();
        let absolute = cwd.join("tex/figures").display().to_string();
        for (out, check) in [
            ("./tex/figures", "tex/figures"),
            ("tex/figures/", absolute.as_str()),
            ("no-such-dir/./x", "no-such-dir/x"),
        ] {
            let parsed = Options::parse(&args(&["--out", out, "--check", check]));
            assert!(parsed.is_err(), "{out} and {check}");
        }
        assert!(
            Options::parse(&args(&["--out", "build/figures", "--check", "tex/figures"])).is_ok()
        );
    }

    /// The damped curves' vertices are `terrain::height` itself, bit for
    /// bit, and `profile_height(…, true)` is `height` at every 1 m sample
    /// of every damped profile.
    #[test]
    fn octaves_damped_profiles_are_the_height_function() {
        let figure = Octaves::compute();
        for (octaves, damped, vertices) in &figure.curves {
            for &(s, h) in vertices {
                let expected = terrain::profile_height(LINE_X, s as f32, *octaves, *damped);
                assert_eq!(h.to_bits(), expected.to_bits(), "{octaves} at {s}");
                if *damped {
                    let height = terrain::height(LINE_X, s as f32, *octaves);
                    assert_eq!(h.to_bits(), height.to_bits(), "{octaves} at {s}");
                }
            }
        }
        for octaves in OCTAVES {
            for (s, h) in Octaves::samples(octaves, true).into_iter().enumerate() {
                let height = terrain::height(LINE_X, s as f32, octaves);
                assert_eq!(h.to_bits(), height.to_bits(), "{octaves} at {s}");
            }
        }
    }

    /// And the written file reads back as those vertices, bit for bit.
    #[test]
    fn octaves_data_file_holds_the_vertices() {
        let figure = Octaves::compute();
        let text = figure.data_file().text;
        assert!(text.starts_with(
            "% Generated by `cargo run --release -- --figures octaves`; do not edit.\n\
             % Inputs and provenance: manifest.json.\n"
        ));
        for (octaves, damped, vertices) in &figure.curves {
            let name = Octaves::table_name(*octaves, *damped);
            let end = text
                .find(&format!("}}{name}%\n"))
                .expect("the table is there");
            let start = text[..end].rfind("\ns h\n").expect("its header") + 5;
            let read: Vec<(u32, f32)> = text[start..end]
                .lines()
                .map(|l| {
                    let (s, h) = l.split_once(' ').unwrap();
                    (s.parse().unwrap(), h.parse().unwrap())
                })
                .collect();
            assert_eq!(&read, vertices);
        }
    }

    /// The simplified polylines are within their tolerance of the 1 m
    /// samples, they are much shorter, and they start and end on the line's
    /// ends.
    #[test]
    fn octaves_simplified_within_tolerance() {
        let figure = Octaves::compute();
        let tolerance = figure.layout.tolerance_m();
        for (octaves, damped, vertices) in &figure.curves {
            let h = Octaves::samples(*octaves, *damped);
            assert_eq!(vertices.first().unwrap().0, 0);
            assert_eq!(vertices.last().unwrap().0, LINE_LENGTH);
            let mut worst = 0.0f64;
            for w in vertices.windows(2) {
                let ((a, ha), (b, hb)) = (w[0], w[1]);
                for s in a..=b {
                    let t = (s - a) as f64 / (b - a) as f64;
                    let line = ha as f64 + t * (hb as f64 - ha as f64);
                    worst = worst.max((h[s as usize] as f64 - line).abs());
                }
            }
            assert!(worst <= tolerance, "{octaves} {damped}: {worst} m");
            assert!(
                vertices.len() < 1000,
                "{octaves} {damped}: {}",
                vertices.len()
            );
            println!(
                "octaves {octaves:2} damped {damped:5}: {:4} vertices, worst {worst:.2} m \
                 (tolerance {tolerance:.2} m)",
                vertices.len()
            );
        }
    }

    /// The fixed y range holds every profile, with less than 100 m to spare
    /// at each end (it is the profiles' range rounded out to 100 m).
    #[test]
    fn octaves_layout_covers_every_profile() {
        let layout = Octaves::layout();
        let (mut lo, mut hi) = (f64::MAX, f64::MIN);
        for octaves in OCTAVES {
            for damped in [true, false] {
                for h in Octaves::samples(octaves, damped) {
                    lo = lo.min(h as f64);
                    hi = hi.max(h as f64);
                }
            }
        }
        assert_eq!(layout.ymin, (lo / 100.0).floor() * 100.0, "lowest {lo}");
        assert_eq!(layout.ymax, (hi / 100.0).ceil() * 100.0, "highest {hi}");
    }

    /// A rendered entry is kept, as it stands, when the manifest is written
    /// again without it being remade.
    #[test]
    fn manifest_keeps_a_rendered_entry() {
        let derived = manifest(&[]);
        assert_eq!(kept_entry(&derived, "teaser"), None);
        let entry =
            "    \"teaser\": {\n      \"kind\": \"rendered\",\n      \"commit\": \"abc\"\n    }";
        let with = manifest(&[("teaser", entry.to_string())]);
        assert_eq!(kept_entry(&with, "teaser").as_deref(), Some(entry));
        // Written again from what was kept, it is the same file.
        let kept = kept_entry(&with, "teaser").unwrap();
        assert_eq!(manifest(&[("teaser", kept)]), with);
        // And the derived entries read back too, as written.
        assert!(kept_entry(&with, "forest").unwrap().ends_with("\n    }"));
        assert!(with.ends_with("    }\n  }\n}\n"));
    }

    #[test]
    fn simplify_keeps_corners_and_drops_lines() {
        let h: Vec<f32> = (0..=20)
            .map(|i| if i <= 10 { i as f32 } else { 20.0 - i as f32 })
            .collect();
        assert_eq!(simplify(&h, 0.01), vec![0, 10, 20]);
        assert_eq!(simplify(&[1.0, 2.0], 0.01), vec![0, 1]);
    }

    #[test]
    fn compares_exactly_or_within_a_millimeter() {
        assert!(same("a 1.000\n", "a 1.000\n", &Compare::Exact).is_ok());
        assert!(same("a 1.000\n", "a 1.001\n", &Compare::Exact).is_err());
        assert!(same("a\n", "", &Compare::Exact).is_err());
        let mm = Compare::Numbers(1e-3);
        assert!(same("t 1.0005 2", "t 1.000 2", &mm).is_ok());
        assert!(same("t 1.002 2", "t 1.000 2", &mm).is_err());
        // A millimeter apart, as two roundings to the millimeter can be.
        assert!(same("t 812.414 2", "t 812.413 2", &mm).is_ok());
        // Numbers inside a word, as in a \def, compare as numbers.
        assert!(same("\\def\\x{-51.088}", "\\def\\x{-51.087}", &mm).is_ok());
        assert!(same("\\def\\x{-51.089}", "\\def\\x{-51.087}", &mm).is_err());
        assert!(same("\\def\\y{-51.087}", "\\def\\x{-51.087}", &mm).is_err());
        assert_eq!(
            pieces("\\def\\x{-5.5}"),
            vec![
                Piece::Text("\\def\\x{"),
                Piece::Number(-5.5),
                Piece::Text("}")
            ]
        );
        assert!(same("u 1.000 2", "t 1.000 2", &mm).is_err());
        assert!(same("t 1.000", "t 1.000 2", &mm).is_err());
        // Line by line: the text and CPU lines exactly, the GPU line
        // within a millimeter.
        let lines = Compare::PerLine(vec![Compare::Exact, mm.clone(), Compare::Exact]);
        let old = "% a comment\n1.000 2.000\n3.5 812.4130\n";
        assert!(same("% a comment\n1.001 2.000\n3.5 812.4130\n", old, &lines).is_ok());
        assert!(same("% a comment\n1.000 2.000\n3.5 812.4139\n", old, &lines).is_err());
        assert!(same("% a  comment\n1.000 2.000\n3.5 812.4130\n", old, &lines).is_err());
        assert!(same("% a comment\n1.000 2.000\n", old, &lines).is_err());
    }
}
