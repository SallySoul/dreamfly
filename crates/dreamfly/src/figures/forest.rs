//! The forest figure (report-figures.md §3.3): an elevation of one row of
//! tree cells, with one sample point's distance bound, and a plan inset of
//! the 2×2 cells that point reads.
//!
//! Every number comes from the shader's own forest, evaluated on the GPU by
//! a compute entry point appended to the scene shader (`FOREST_WGSL`, run
//! by `compute::scene_compute`, as `the_forest_layout_holds` does; never
//! code in `scene.wgsl`'s fragment path):
//!
//! - for each cell of the row, its tree from `tree_cell` and `tree_at`
//!   (foot, height, tint), evaluated at its own foot, and the terrain there
//!   from `terrain_height`;
//! - the terrain under the row's center line, from `terrain_height`;
//! - at the sample point, `forest_sdf`'s distance and nearest tree,
//!   `tree_skip`, and the four trees of the 2×2 cells `forest_sdf` reads,
//!   from `tree_at` called as `forest_sdf` calls it.
//!
//! **The row** (`ROW`) is in the forest valley at the start pose: eight
//! cells along `+x` where the forest is at full density (the forest line's
//! term and the clearing term both 1 at every foot), so `tree_at` gives each
//! tree the same height wherever it is evaluated, and the drawn trees are
//! the ones `forest_sdf` sees at the sample point; the flattest such row
//! within a few hundred meters of the start (`survey_forest`).
//!
//! **The sample point** (`SAMPLE`) is placed in the vertical plane of its
//! nearest tree's axis, parallel to the elevation (`z` equal to the foot's,
//! exactly), so that in the drawing the cone's true section is the drawn
//! triangle and the circle of radius `forest_sdf`'s distance is tangent to
//! it (report-figures.md §3.3). In that plane it is placed where the
//! terrain is at the foot's height: the shader measures a point's height in
//! the terrain's frame (its height above the terrain under it stands for
//! its height above the foot; long form §4), so only where the two
//! terrain heights agree is the circle drawn around the point's true
//! altitude tangent to the triangle drawn on the foot. The terrain there
//! rises 0.24 m per meter along the row, so this matters:
//! `drawn_circle_is_tangent_to_its_tree` checks the tangency within 1 cm.

use super::{Compare, Generated, Lines, mm};
use crate::camera::Camera;
use crate::compute::scene_compute;
use crate::gpu::Gpu;
use crate::scene::{Features, SCENE_WGSL};

/// The row: `CELLS` cells along `+x`, from cell `(i, j)` (cells are
/// `TREE_CELL` = 10 m squares; cell `(i, j)` spans `x` from `10 i` to
/// `10 (i + 1)` and `z` from `10 j` to `10 (j + 1)`). Its center line is
/// `z = 10 (j + 0.5)` = -95 m, 95 m behind the start pose.
pub const ROW: (i32, i32) = (0, -10);
pub const CELLS: i32 = 8;

/// The sample point: beside the tree of cell `(i, j)`, offset from its
/// foot by `u` meters along the row (in the vertical plane of its axis),
/// at `dy` meters above the terrain. `u` is where the terrain along that
/// line returns to the foot's height (`survey_forest` prints it); `dy`
/// puts the point in the canopy band, nearest to that tree's side.
pub const SAMPLE: ((i32, i32), f32, f32) = ((6, -10), -4.80, 12.0);

/// The terrain under the row's center line is sampled every this many
/// meters (the 11th octave's cells are 3.9 m), and written whole.
const PROFILE_STEP_M: f32 = 0.25;

/// scene.wgsl's `TREE_CELL`, `TREE_RADIUS` and `TREE_MAX_HEIGHT`
/// (`forest_constants_match` checks them).
pub const TREE_CELL: f32 = 10.0;
pub const TREE_RADIUS: f32 = 0.22;
pub const TREE_MAX_HEIGHT: f32 = 24.0;

/// The height of the elevation's room above the canopy that the plan
/// inset takes, in meters at the elevation's scale (`\dfForestPlanSize`:
/// the drawing sizes the inset by it).
const PLAN_ROOM: f32 = 22.0;

/// The plan inset shows the 2×2 cells with this much around them.
const PLAN_MARGIN: f32 = 4.0;

/// The profile's sample count: `CELLS * TREE_CELL / PROFILE_STEP_M + 1`.
const PROFILE_LEN: u32 = 321;

/// `vec4`s of output: two per tree, two per profile sample, then the
/// sample point's eight.
const SAMPLE_LEN: u32 = 8;
const OUT_LEN: u32 = 2 * (CELLS as u32 + PROFILE_LEN) + SAMPLE_LEN;

/// The forest entry point, appended to the scene shader. `{…}` are filled
/// in by `source`. One invocation per tree of the row, per profile sample,
/// and one for the sample point.
const FOREST_WGSL: &str = r#"
@group(0) @binding(2) var<storage, read_write> out: array<vec4<f32>>;

const FIG_ROW: vec2<i32> = vec2<i32>({row_i}, {row_j});
const FIG_CELLS: u32 = {cells}u;
const FIG_PROFILE: u32 = {profile}u;
const FIG_STEP: f32 = {step};
const FIG_SAMPLE_CELL: vec2<i32> = vec2<i32>({sample_i}, {sample_j});
const FIG_SAMPLE_U: f32 = {sample_u};
const FIG_SAMPLE_DY: f32 = {sample_dy};

// A tree as it stands: tree_at evaluated at its own foot (the forest
// line's term and the clearing noise there; near the camera, no fade).
// The foot does not depend on those arguments, so a first call finds it.
// tree: the foot (xy), height (z) and tint (w); ground: the terrain, the
// forest line's term and the clearing term at the foot, and the clearing
// noise.
struct Standing {
    tree: vec4<f32>,
    ground: vec4<f32>,
}
fn standing(c: vec2<i32>) -> Standing {
    let foot = tree_at(c, 1.0, vec3<f32>(0.0), vec2<f32>(0.0), 1.0).xy;
    let h = terrain_height(foot, TERRAIN_MAX_OCTAVES);
    let line = forest_line(foot, h);
    let w = clearing_noise(foot);
    let tree = tree_at(c, line, w, foot, 1.0);
    return Standing(tree, vec4<f32>(h, line, clearing_of(w.x), w.x));
}

@compute @workgroup_size(64)
fn forest_main(@builtin(global_invocation_id) id: vec3<u32>) {
    let k = id.x;
    if (k < FIG_CELLS) {
        let s = standing(FIG_ROW + vec2<i32>(i32(k), 0));
        out[2u * k] = s.tree;
        out[2u * k + 1u] = s.ground;
        return;
    }
    if (k < FIG_CELLS + FIG_PROFILE) {
        // The terrain under the row's center line.
        let i = k - FIG_CELLS;
        let xz = vec2<f32>(
            f32(FIG_ROW.x) * TREE_CELL + FIG_STEP * f32(i),
            (f32(FIG_ROW.y) + 0.5) * TREE_CELL,
        );
        out[2u * k] = vec4<f32>(xz, terrain_height(xz, TERRAIN_MAX_OCTAVES), 0.0);
        out[2u * k + 1u] = vec4<f32>(0.0);
        return;
    }
    if (k > FIG_CELLS + FIG_PROFILE) {
        return;
    }
    // The sample point: in the vertical plane of its tree's axis, along
    // the row from the foot, FIG_SAMPLE_DY above the terrain; forest_sdf
    // as scene_ball calls it near the camera (no fade).
    let b = 2u * k;
    let tree = standing(FIG_SAMPLE_CELL).tree;
    let xz = tree.xy + vec2<f32>(FIG_SAMPLE_U, 0.0);
    let h = terrain_height(xz, TERRAIN_MAX_OCTAVES);
    let line = forest_line(xz, h);
    let best = forest_sdf(xz, FIG_SAMPLE_DY, line, 1.0);
    // The 2x2 cells forest_sdf reads, and their trees as it computes them.
    let base = vec2<i32>(floor(xz / TREE_CELL - 0.5));
    let w = clearing_noise(xz);
    out[b] = vec4<f32>(xz, FIG_SAMPLE_DY, h);
    out[b + 1u] = vec4<f32>(best.d, best.height, best.tint, tree_skip(FIG_SAMPLE_DY));
    out[b + 2u] = vec4<f32>(best.foot, line, clearing_of(w.x));
    out[b + 3u] = vec4<f32>(vec2<f32>(base), 0.0, 0.0);
    for (var j = 0; j < 2; j++) {
        for (var i = 0; i < 2; i++) {
            out[b + 4u + u32(2 * j + i)] = tree_at(base + vec2<i32>(i, j), line, w, xz, 1.0);
        }
    }
}
"#;

/// The forest shader: the scene shader with `FOREST_WGSL` appended.
fn source() -> String {
    let ((si, sj), u, dy) = SAMPLE;
    let code = FOREST_WGSL
        .replace("{row_i}", &ROW.0.to_string())
        .replace("{row_j}", &ROW.1.to_string())
        .replace("{cells}", &CELLS.to_string())
        .replace("{profile}", &PROFILE_LEN.to_string())
        .replace("{step}", &format!("{PROFILE_STEP_M:?}"))
        .replace("{sample_i}", &si.to_string())
        .replace("{sample_j}", &sj.to_string())
        .replace("{sample_u}", &format!("{u:?}"))
        .replace("{sample_dy}", &format!("{dy:?}"));
    format!("{SCENE_WGSL}\n{code}")
}

/// One tree as `tree_at` gives it, and the ground at its foot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tree {
    pub cell: (i32, i32),
    /// The foot `(x, z)`.
    pub foot: [f32; 2],
    pub height: f32,
    pub tint: f32,
    /// `terrain_height` at the foot (11 octaves).
    pub ground: f32,
    /// The forest line's term and the clearing term at the foot.
    pub line: f32,
    pub clearing: f32,
}

/// The sample point and what `forest_sdf` gives there.
#[derive(Clone, Copy, Debug)]
pub struct Sample {
    /// `(x, z)`, and its height above the terrain, `dy`.
    pub xz: [f32; 2],
    pub dy: f32,
    /// `terrain_height` there.
    pub ground: f32,
    /// `forest_sdf`'s distance, and its nearest tree's height and foot.
    pub d: f32,
    pub height: f32,
    pub foot: [f32; 2],
    /// `tree_skip(dy)`: the distance holds up to it.
    pub skip: f32,
    /// The forest line's term and the clearing term at the point.
    pub line: f32,
    pub clearing: f32,
    /// The first of the 2×2 cells `forest_sdf` reads, and their trees
    /// (`(height, foot)` in the order it reads them: `i` inner, `j`
    /// outer).
    pub base: (i32, i32),
    pub read: [(f32, [f32; 2]); 4],
}

/// The figure's data.
pub struct Forest {
    pub trees: Vec<Tree>,
    /// The terrain under the row's center line, `(x, h)`.
    pub profile: Vec<(f32, f32)>,
    pub sample: Sample,
}

/// The drawn vertical range of the elevation.
pub struct Range {
    pub y_min: f32,
    pub y_max: f32,
}

impl Forest {
    /// Evaluates the forest on the GPU and checks what the figure rests on.
    pub fn compute(gpu: &Gpu) -> Result<Self, String> {
        let figure = Self::evaluate(gpu);
        figure.check()?;
        Ok(figure)
    }

    /// Runs `FOREST_WGSL` and reads its output.
    fn evaluate(gpu: &Gpu) -> Self {
        let out = scene_compute(
            gpu,
            &source(),
            "forest_main",
            // Unused: the entry point reads no uniform that depends on the
            // camera.
            &Camera::at(0.0, 0.0, 0.0),
            Features::ALL,
            OUT_LEN,
            ((CELLS as u32 + PROFILE_LEN + 1).div_ceil(64), 1),
        );
        let trees = (0..CELLS)
            .map(|k| {
                let [fx, fz, height, tint] = out[2 * k as usize];
                let [ground, line, clearing, _] = out[2 * k as usize + 1];
                Tree {
                    cell: (ROW.0 + k, ROW.1),
                    foot: [fx, fz],
                    height,
                    tint,
                    ground,
                    line,
                    clearing,
                }
            })
            .collect();
        let profile = (0..PROFILE_LEN as usize)
            .map(|i| {
                let [x, _, h, _] = out[2 * (CELLS as usize + i)];
                (x, h)
            })
            .collect();
        let b = 2 * (CELLS as usize + PROFILE_LEN as usize);
        let [x, z, dy, ground] = out[b];
        let [d, height, _, skip] = out[b + 1];
        let [fx, fz, line, clearing] = out[b + 2];
        let [bx, bz, _, _] = out[b + 3];
        let read = std::array::from_fn(|n| {
            let [tx, tz, th, _] = out[b + 4 + n];
            (th, [tx, tz])
        });
        let sample = Sample {
            xz: [x, z],
            dy,
            ground,
            d,
            height,
            foot: [fx, fz],
            skip,
            line,
            clearing,
            base: (bx as i32, bz as i32),
            read,
        };
        Self {
            trees,
            profile,
            sample,
        }
    }

    /// The tree of cell `c` in the row.
    pub fn tree(&self, c: (i32, i32)) -> Option<&Tree> {
        self.trees.iter().find(|t| t.cell == c)
    }

    /// What the figure rests on (report-figures.md §3.3), checked whenever
    /// it is made: every tree of the row stands at full density (so
    /// `tree_at` gives it the same height wherever it is evaluated), and so
    /// does the sample point; the sample point's nearest tree is the one it
    /// was placed beside, its `z` is that tree's foot's, and its distance
    /// is below `tree_skip` (so `forest_sdf`'s distance is the bound the
    /// march uses).
    fn check(&self) -> Result<(), String> {
        for t in &self.trees {
            if t.line != 1.0 || t.clearing != 1.0 || t.height <= 0.01 {
                return Err(format!(
                    "the tree of cell {:?} no longer stands at full density \
                     (line {}, clearing {}, height {}): choose another row \
                     (forest.rs, ROW; survey_forest)",
                    t.cell, t.line, t.clearing, t.height
                ));
            }
        }
        let s = &self.sample;
        let (cell, _, _) = SAMPLE;
        let tree = self
            .tree(cell)
            .ok_or_else(|| format!("the sample's tree, cell {cell:?}, is not in the row"))?;
        if s.line != 1.0 || s.clearing != 1.0 {
            return Err(format!(
                "the sample point is not at full density (line {}, clearing {})",
                s.line, s.clearing
            ));
        }
        if s.foot != tree.foot || s.height != tree.height {
            return Err(format!(
                "the sample point's nearest tree is at {:?} ({} m), not cell {cell:?}'s \
                 at {:?} ({} m): choose another sample point (forest.rs, SAMPLE)",
                s.foot, s.height, tree.foot, tree.height
            ));
        }
        if s.xz[1] != tree.foot[1] {
            return Err("the sample point is not in its tree's plane".into());
        }
        if s.d >= s.skip {
            return Err(format!(
                "the sample point's distance {} is not below tree_skip {}",
                s.d, s.skip
            ));
        }
        Ok(())
    }

    /// The drawn vertical range, in whole meters: 3 m below the lowest
    /// terrain, and above the highest the canopy band and `PLAN_ROOM` for
    /// the plan inset, with 3 m to spare.
    pub fn range(&self) -> Range {
        let lo = self.profile.iter().map(|p| p.1).fold(f32::MAX, f32::min);
        let hi = self.profile.iter().map(|p| p.1).fold(f32::MIN, f32::max);
        Range {
            y_min: lo.floor() - 3.0,
            y_max: (hi + TREE_MAX_HEIGHT + PLAN_ROOM + 3.0).ceil(),
        }
    }

    /// The plan inset's window: the 2×2 cells the sample point reads, with
    /// `PLAN_MARGIN` around them.
    pub fn plan_window(&self) -> (f32, f32, f32, f32) {
        let (bx, bz) = self.sample.base;
        let (x0, z0) = (bx as f32 * TREE_CELL, bz as f32 * TREE_CELL);
        (
            x0 - PLAN_MARGIN,
            x0 + 2.0 * TREE_CELL + PLAN_MARGIN,
            z0 - PLAN_MARGIN,
            z0 + 2.0 * TREE_CELL + PLAN_MARGIN,
        )
    }

    /// `forest-data.tex`. GPU numbers are written to the millimeter and
    /// compared within it; the comments, table headers, cell indices and
    /// constants are compared exactly (report-figures.md §7).
    pub fn data_file(&self) -> Generated {
        let mut out = Lines::default();
        let ((si, sj), u, dy) = SAMPLE;
        out.cpu(
            "% Generated by `cargo run --release -- --figures forest`; do not edit.\n\
             % Inputs and provenance: manifest.json.",
        );
        out.cpu(&format!(
            "% The shader's forest (scene.wgsl: tree_at, forest_sdf, tree_skip,\n\
             % terrain_height at 11 octaves), evaluated on the GPU, in meters. An\n\
             % elevation of the {CELLS} tree cells ({i0},{j}) to ({i1},{j}) along +x, viewed\n\
             % across the row: x along the row, y the height. The sample point is\n\
             % beside the tree of cell ({si},{sj}), {u} m from its foot along the row (in\n\
             % the vertical plane of its axis), {dy} m above the terrain. GPU numbers are\n\
             % written to the millimeter.",
            i0 = ROW.0,
            i1 = ROW.0 + CELLS - 1,
            j = ROW.1,
        ));
        let x0 = ROW.0 as f32 * TREE_CELL;
        out.cpu(&format!("\\def\\dfForestXmin{{{x0}}}"));
        out.cpu(&format!(
            "\\def\\dfForestXmax{{{}}}",
            x0 + CELLS as f32 * TREE_CELL
        ));
        out.cpu(&format!("\\def\\dfForestCanopy{{{TREE_MAX_HEIGHT}}}"));
        out.cpu(&format!("\\def\\dfForestPlanSize{{{PLAN_ROOM}}}"));
        // The drawn range, rounded out from the GPU's terrain.
        let r = self.range();
        out.gpu(&format!("\\def\\dfForestYmin{{{}}}", r.y_min));
        out.gpu(&format!("\\def\\dfForestYmax{{{}}}", r.y_max));
        out.cpu(
            "% The terrain under the row's center line: x, h.\n\
             \\pgfplotstableread{\n\
             x h",
        );
        for (x, h) in &self.profile {
            out.gpu(&format!("{} {}", mm(*x), mm(*h)));
        }
        out.cpu("}\\dfForestTerrain%");
        out.cpu(
            "% The trees (tree_at, at full density), drawn as their axial sections,\n\
             % triangles standing on the terrain at the foot: i (the cell along the\n\
             % row), the foot (x, z), the terrain h there, the height H, the base's\n\
             % half-width 0.22 H, and the tint.\n\
             \\pgfplotstableread{\n\
             i x z h H half tint",
        );
        for t in &self.trees {
            out.gpu(&format!(
                "{} {} {} {} {} {} {}",
                t.cell.0,
                mm(t.foot[0]),
                mm(t.foot[1]),
                mm(t.ground),
                mm(t.height),
                mm(TREE_RADIUS * t.height),
                mm(t.tint)
            ));
        }
        out.cpu("}\\dfForestTrees%");
        let s = &self.sample;
        out.cpu("% The sample point (x, z, y) and its distance bound, forest_sdf's.");
        out.gpu(&format!("\\def\\dfForestSampleX{{{}}}", mm(s.xz[0])));
        out.gpu(&format!("\\def\\dfForestSampleZ{{{}}}", mm(s.xz[1])));
        out.gpu(&format!(
            "\\def\\dfForestSampleY{{{}}}",
            mm(s.ground + s.dy)
        ));
        out.gpu(&format!("\\def\\dfForestBound{{{}}}", mm(s.d)));
        let (px0, px1, pz0, pz1) = self.plan_window();
        let (bx, bz) = s.base;
        out.cpu(&format!(
            "% The plan inset: the 2x2 cells forest_sdf reads, from cell ({bx},{bz}), its\n\
             % window, and the four trees as forest_sdf reads them: the foot (x, z) and\n\
             % the base's radius 0.22 H."
        ));
        out.cpu(&format!(
            "\\def\\dfForestReadX{{{}}}",
            bx as f32 * TREE_CELL
        ));
        out.cpu(&format!(
            "\\def\\dfForestReadZ{{{}}}",
            bz as f32 * TREE_CELL
        ));
        out.cpu(&format!("\\def\\dfForestPlanXmin{{{px0}}}"));
        out.cpu(&format!("\\def\\dfForestPlanXmax{{{px1}}}"));
        out.cpu(&format!("\\def\\dfForestPlanZmin{{{pz0}}}"));
        out.cpu(&format!("\\def\\dfForestPlanZmax{{{pz1}}}"));
        out.cpu("\\pgfplotstableread{\nx z radius");
        for (height, foot) in &s.read {
            out.gpu(&format!(
                "{} {} {}",
                mm(foot[0]),
                mm(foot[1]),
                mm(TREE_RADIUS * height)
            ));
        }
        out.cpu("}\\dfForestRead%");
        Generated {
            file: "forest-data.tex".into(),
            text: out.text,
            compare: Compare::PerLine(out.modes),
        }
    }
}

/// The figure's entry in `manifest.json` (report-figures.md §2): the row,
/// the sample point and how they were chosen. Fixed, so it needs no GPU.
pub fn manifest_entry() -> String {
    let ((si, sj), u, dy) = SAMPLE;
    format!(
        r#"    "forest": {{
      "kind": "derived",
      "command": "cargo run --release -- --figures forest",
      "data": "forest-data.tex",
      "drawing": "forest.tex",
      "functions": "scene.wgsl tree_cell and tree_at (each tree at its own foot, no fade), terrain_height at 11 octaves, forest_line and clearing_noise, and forest_sdf and tree_skip at the sample point; evaluated on the GPU by a compute entry point appended to the scene shader (figures/forest.rs)",
      "row": {{ "first_cell": [{i}, {j}], "cells": {CELLS}, "along": "+x", "center_line_z": {zc}, "terrain_step_m": {PROFILE_STEP_M} }},
      "row_why": "in the forest valley at the start pose 0,0,0, 95 m behind it: eight cells at full forest density (the forest line's term and the clearing term 1 at every foot, so tree_at gives each tree the same size wherever it is evaluated), the flattest such row within a few hundred meters of the start (1 m of relief at the feet)",
      "sample": {{ "tree_cell": [{si}, {sj}], "u_m": {u}, "dy_m": {dy} }},
      "sample_why": "in the vertical plane of its nearest tree's axis, parallel to the elevation (z equal to the foot's), so the drawn circle is tangent to the drawn triangle; u along the row from the foot, where the terrain is back at the foot's height, since the shader measures a point's height above the terrain under it, not above the foot; dy in the canopy band, nearest that tree's side, below tree_skip",
      "checks": "the trees are tree_at's; the bound is forest_sdf's distance; the drawn circle is tangent to its tree's drawn triangle within 1 cm (figures/forest.rs tests)",
      "gpu_numbers": "written to the millimeter; --check compares them within 1 mm"
    }}"#,
        i = ROW.0,
        j = ROW.1,
        zc = (ROW.1 as f32 + 0.5) * TREE_CELL,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gpu() -> Gpu {
        pollster::block_on(Gpu::new(Gpu::instance(), None))
            .expect("this test needs a GPU (the owner's Mac has one)")
    }

    /// A number as the data file writes it, read back.
    fn drawn(v: f32) -> f64 {
        mm(v).parse().expect("a number")
    }

    #[test]
    fn forest_constants_match() {
        for c in [
            format!("const TREE_CELL: f32 = {TREE_CELL:.1};"),
            format!("const TREE_RADIUS: f32 = {TREE_RADIUS};"),
            format!("const TREE_MAX_HEIGHT: f32 = {TREE_MAX_HEIGHT:.1};"),
        ] {
            assert!(SCENE_WGSL.contains(&c), "{c}");
        }
        assert_eq!(
            PROFILE_LEN as f32,
            CELLS as f32 * TREE_CELL / PROFILE_STEP_M + 1.0
        );
        // The entry point calls the shader's own functions, and reads the
        // cells as forest_sdf does.
        for f in [
            "tree_at(c, line, w, foot, 1.0)",
            "forest_sdf(xz, FIG_SAMPLE_DY, line, 1.0)",
            "tree_skip(FIG_SAMPLE_DY)",
            "terrain_height(xz, TERRAIN_MAX_OCTAVES)",
        ] {
            assert!(FOREST_WGSL.contains(f), "{f}");
        }
        let read = "vec2<i32>(floor(xz / TREE_CELL - 0.5))";
        assert!(FOREST_WGSL.contains(read) && SCENE_WGSL.contains(read));
    }

    /// The figure's trees are `tree_at`'s: each stands at full density, so
    /// `tree_at` gives it the same foot and height wherever it is evaluated;
    /// the trees `forest_sdf` reads at the sample point (`tree_at` called
    /// as it calls it) are the row's, bit for bit, where their cells are
    /// the row's; each foot is within `TREE_JITTER` (0.2 of a cell) of its
    /// cell's center, and each height within 55–100% of 24 m.
    #[test]
    fn the_figures_trees_are_tree_ats() {
        let f = Forest::compute(&gpu()).unwrap();
        assert_eq!(f.trees.len(), CELLS as usize);
        for t in &f.trees {
            let center = [
                (t.cell.0 as f32 + 0.5) * TREE_CELL,
                (t.cell.1 as f32 + 0.5) * TREE_CELL,
            ];
            for a in 0..2 {
                assert!(
                    (t.foot[a] - center[a]).abs() <= 0.2 * TREE_CELL + 1e-4,
                    "{t:?}"
                );
            }
            assert!(
                t.height >= 0.55 * TREE_MAX_HEIGHT - 1e-4 && t.height <= TREE_MAX_HEIGHT,
                "{t:?}"
            );
            assert_eq!((t.line, t.clearing), (1.0, 1.0), "{t:?}");
        }
        let s = &f.sample;
        let mut shared = 0;
        for (n, (height, foot)) in s.read.iter().enumerate() {
            let cell = (s.base.0 + (n % 2) as i32, s.base.1 + (n / 2) as i32);
            if let Some(t) = f.tree(cell) {
                assert_eq!((t.height.to_bits(), t.foot), (height.to_bits(), *foot));
                shared += 1;
            }
        }
        assert_eq!(shared, 2, "the sample reads two of the row's cells");
        // Its nearest tree is the one it was placed beside, and it stands
        // in the vertical plane of that tree's axis.
        let t = f.tree(SAMPLE.0).unwrap();
        assert_eq!((s.foot, s.height.to_bits()), (t.foot, t.height.to_bits()));
        assert_eq!(s.xz[1].to_bits(), t.foot[1].to_bits());
        // The data file's tree table holds them.
        let text = f.data_file().text;
        for t in &f.trees {
            let row = format!(
                "\n{} {} {} {} {} ",
                t.cell.0,
                mm(t.foot[0]),
                mm(t.foot[1]),
                mm(t.ground),
                mm(t.height)
            );
            assert!(text.contains(&row), "{row}");
        }
    }

    /// The cone distance (`cone_sdf`, long form Equation `eq:cone`), in
    /// `f64`.
    fn cone(r: f64, y: f64, height: f64, radius: f64) -> f64 {
        let qa = (r, y - height);
        let side = (radius, -height);
        if qa.0 * side.0 + qa.1 * side.1 < 0.0 {
            return qa.0.hypot(qa.1);
        }
        (qa.0 * height + qa.1 * radius) / radius.hypot(height)
    }

    /// The sample point's bound is `forest_sdf`'s distance: the drawn
    /// radius is its distance to the millimeter; it is the least cone
    /// distance over the four trees it reads, recomputed on the CPU from
    /// their feet and heights; and it is below `tree_skip`, so the march's
    /// ball near it is this distance (times `TREE_STEP`).
    #[test]
    fn the_bound_is_forest_sdfs_distance() {
        let f = Forest::compute(&gpu()).unwrap();
        let s = &f.sample;
        let text = f.data_file().text;
        assert!(text.contains(&format!("\\def\\dfForestBound{{{}}}\n", mm(s.d))));
        let least = s
            .read
            .iter()
            .map(|(height, foot)| {
                let r = f64::from(s.xz[0] - foot[0]).hypot(f64::from(s.xz[1] - foot[1]));
                cone(
                    r,
                    f64::from(s.dy),
                    f64::from(*height),
                    f64::from(TREE_RADIUS * height),
                )
            })
            .fold(f64::MAX, f64::min);
        assert!((least - f64::from(s.d)).abs() < 1e-4, "{least} vs {}", s.d);
        assert!(s.d < s.skip);
        println!("forest sample: d {} m, tree_skip {} m", s.d, s.skip);
    }

    /// The distance from `p` to the segment `a`–`b`.
    fn to_segment(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
    }

    /// The distance from `p` to a tree's drawn outline: the two sides of
    /// the triangle with apex `(x, h + H)` and base from `x - half` to
    /// `x + half` at `h` (the drawing leaves out the base, where the cone
    /// goes on into the ground), in the numbers the data file holds.
    fn to_outline(p: (f64, f64), t: &Tree) -> f64 {
        let (x, h, height, half) = (
            drawn(t.foot[0]),
            drawn(t.ground),
            drawn(t.height),
            drawn(TREE_RADIUS * t.height),
        );
        let (a, b, c) = ((x - half, h), (x, h + height), (x + half, h));
        to_segment(p, a, b).min(to_segment(p, b, c))
    }

    /// The drawn circle is tangent to its tree's drawn outline within 1 cm:
    /// in the numbers the data file holds, the distance from the drawn
    /// sample point to the drawn triangle is the drawn radius within 1 cm,
    /// and every other drawn tree is outside the circle.
    #[test]
    fn drawn_circle_is_tangent_to_its_tree() {
        let f = Forest::compute(&gpu()).unwrap();
        let s = &f.sample;
        let centre = (drawn(s.xz[0]), drawn(s.ground + s.dy));
        let radius = drawn(s.d);
        let t = f.tree(SAMPLE.0).unwrap();
        let gap = to_outline(centre, t) - radius;
        println!(
            "forest tangency: {gap:.4} m (terrain at the point {} m, at the foot {} m)",
            s.ground, t.ground
        );
        assert!(gap.abs() < 0.01, "{gap} m");
        for other in f.trees.iter().filter(|o| o.cell != t.cell) {
            assert!(to_outline(centre, other) > radius, "{other:?}");
        }
    }

    #[test]
    fn the_data_file_holds_the_figure() {
        let f = Forest::compute(&gpu()).unwrap();
        let g = f.data_file();
        assert!(g.text.starts_with(
            "% Generated by `cargo run --release -- --figures forest`; do not edit.\n"
        ));
        let Compare::PerLine(modes) = &g.compare else {
            panic!("compared line by line")
        };
        assert_eq!(modes.len(), g.text.lines().count());
        // The terrain profile spans the row.
        assert_eq!(f.profile.first().unwrap().0, ROW.0 as f32 * TREE_CELL);
        assert_eq!(
            f.profile.last().unwrap().0,
            (ROW.0 + CELLS) as f32 * TREE_CELL
        );
        // The sample point is inside the 2x2 cells it reads.
        let (px0, px1, pz0, pz1) = f.plan_window();
        let m = PLAN_MARGIN;
        assert!(f.sample.xz[0] > px0 + m && f.sample.xz[0] < px1 - m);
        assert!(f.sample.xz[1] > pz0 + m && f.sample.xz[1] < pz1 - m);
    }

    /// The survey behind `ROW` and `SAMPLE` (report-figures.md, Step notes,
    /// step 3): over 160 × 160 cells around the start pose, a map of where
    /// the forest is at full density; the rows of eight cells along `x` or
    /// `z` at full density (the clearing noise at least 0.15 from
    /// thinning), flattest first; and for the flattest rows' trees, where
    /// the terrain along the row returns to the foot's height. Run by hand:
    /// `cargo test --release survey_forest -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn survey_forest() {
        let gpu = gpu();
        let (nx, nz, cx, cz) = (160i32, 160i32, -80i32, -40i32);
        let src = format!(
            "{SCENE_WGSL}\n{}",
            SURVEY_WGSL
                .replace("{nx}", &nx.to_string())
                .replace("{nz}", &nz.to_string())
                .replace("{cx}", &cx.to_string())
                .replace("{cz}", &cz.to_string())
        );
        let out = scene_compute(
            &gpu,
            &src,
            "survey_main",
            &Camera::at(0.0, 0.0, 0.0),
            Features::ALL,
            (2 * nx * nz) as u32,
            ((nx as u32).div_ceil(8), (nz as u32).div_ceil(8)),
        );
        let cell = |i: i32, j: i32| -> ([f32; 4], [f32; 4]) {
            let k = 2 * (j * nx + i) as usize;
            (out[k], out[k + 1])
        };
        println!(
            "full density (#), thinned (+), no tree (.), per 4x4 cells; x from {} m:",
            cx * 10
        );
        for j in (0..nz).step_by(4).rev() {
            let mut line = format!("z {:6} ", (cz + j) * 10);
            for i in (0..nx).step_by(4) {
                let (t, e) = cell(i, j);
                line.push(if t[2] < 0.01 {
                    '.'
                } else if e[1] == 1.0 && e[2] == 1.0 {
                    '#'
                } else {
                    '+'
                });
            }
            println!("{line}");
        }
        let mut found = Vec::new();
        for along_x in [true, false] {
            for j in 0..nz {
                for i in 0..nx {
                    let cells: Vec<_> = (0..8)
                        .map(|k| if along_x { (i + k, j) } else { (i, j + k) })
                        .filter(|&(a, b)| a < nx && b < nz)
                        .collect();
                    if cells.len() < 8 {
                        continue;
                    }
                    let full = cells.iter().all(|&(a, b)| {
                        let (t, e) = cell(a, b);
                        e[1] == 1.0 && e[3] > -0.3 && t[2] > 0.01
                    });
                    if !full {
                        continue;
                    }
                    let hs: Vec<f32> = cells.iter().map(|&(a, b)| cell(a, b).1[0]).collect();
                    let spread = hs.iter().fold(f32::MIN, |m, &h| m.max(h))
                        - hs.iter().fold(f32::MAX, |m, &h| m.min(h));
                    found.push((spread, along_x, cx + i, cz + j));
                }
            }
        }
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        println!("{} rows of eight cells at full density", found.len());
        for &(spread, along_x, i0, j0) in found.iter().take(6) {
            println!(
                "row from cell {i0},{j0} along {}: the terrain at the feet spans {spread:.2} m",
                if along_x { "x" } else { "z" }
            );
            if !along_x {
                continue;
            }
            for k in 0..8 {
                let (t, e) = cell(i0 + k - cx, j0 - cz);
                // Where the terrain along the row, from the foot, is back at
                // the foot's height: u in ±[2, 8] m (terrain::height, the
                // CPU's twin of the shader's terrain).
                let hf = crate::terrain::height(t[0], t[1], 11);
                let mut roots = Vec::new();
                for side in [-1.0f32, 1.0] {
                    let mut prev = None;
                    for q in 0..=600 {
                        let u = side * (2.0 + q as f32 * 0.01);
                        let d = crate::terrain::height(t[0] + u, t[1], 11) - hf;
                        if prev.is_some_and(|p: f32| p * d <= 0.0) {
                            roots.push(u);
                        }
                        prev = Some(d);
                    }
                }
                println!(
                    "  cell {:4}: foot {:8.3} {:8.3}, H {:5.2}, terrain {:7.2}; back at it at u = {roots:?}",
                    i0 + k,
                    t[0],
                    t[1],
                    t[2],
                    e[0]
                );
            }
        }
    }

    /// `survey_forest`'s entry point: per cell, its tree as it stands (as
    /// `standing` in `FOREST_WGSL`) and the ground at its foot.
    const SURVEY_WGSL: &str = r#"
@group(0) @binding(2) var<storage, read_write> out: array<vec4<f32>>;
const NX: i32 = {nx};
const NZ: i32 = {nz};
const C0: vec2<i32> = vec2<i32>({cx}, {cz});
@compute @workgroup_size(8, 8)
fn survey_main(@builtin(global_invocation_id) id: vec3<u32>) {
    if (i32(id.x) >= NX || i32(id.y) >= NZ) {
        return;
    }
    let c = C0 + vec2<i32>(id.xy);
    let foot = tree_at(c, 1.0, vec3<f32>(0.0), vec2<f32>(0.0), 1.0).xy;
    let h = terrain_height(foot, TERRAIN_MAX_OCTAVES);
    let line = forest_line(foot, h);
    let w = clearing_noise(foot);
    let k = 2u * (id.y * u32(NX) + id.x);
    out[k] = tree_at(c, line, w, foot, 1.0);
    out[k + 1u] = vec4<f32>(h, line, clearing_of(w.x), w.x);
}
"#;
}
