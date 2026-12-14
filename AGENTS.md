# AGENTS.md

Guidance for AI coding agents (and humans) working in this repository.
Keep this file short: it is loaded into every agent session.

**Before any work, read `workflow/AGENTS.md`: the workflow rules shared
with other projects** (how to work here, pull requests, managed files).
This file holds what is dreamfly's own.

## Project

`dreamfly` is a research project on the state of the art in **shader art
and procedural generation**. It has two deliverables:

1. **The application**: a real-time, interactive program in **Rust +
   wgpu**, native (desktop, not web) for now (owner, 2026-12-12), in
   which the user flies through procedural landscapes. It relies on **implicit geometry** (signed distance fields, height
   fields, ray marching and sphere tracing) and other fragment-shader
   techniques rather than triangle meshes.
2. **The report**: a short paper (under 8 pages, citations not counted)
   on how the application was built, with particular attention to, and
   appreciation of, the sources it draws on, set as a SIGGRAPH paper
   (`tex/WORKFLOW-project.md`).

**dreamfly is also a test bed for sally_workflow**, and that is the
priority (owner, 2026-12-12): the deliverables exercise bibtool and the
research workflow in new ways (shader art's sources are often blogs,
Shadertoy pages, talks and code rather than DOIs). **When a managed file,
bibtool or a workflow stage gets in the way, is wrong, or misses a case,
record it** in `design_docs/reports/sally_workflow-issues.md` and name it
in the hand-over. Never work around it silently, and never edit the
managed file here (`workflow/AGENTS.md`, rule 7): the fix is made in
sally_workflow and arrives by sync.

The owner is Russell Bentley, a CS PhD student; this is research code.
Prefer clarity and correctness that can be checked over cleverness. When
a choice is not obvious, explain the geometric, numerical or GPU reasoning
behind it (step bounds of a distance field, precision far from the
origin, cost per pixel), and **name the source of every technique**: the
report credits each one, so a technique without a source is a gap to
fill, not a detail. See `design_docs/architecture.md`.

## Layout

- `design_docs/`: project-wide design. Start at `design_docs/README.md` (index).
  - `architecture.md`: how the system works **today**.
  - `decisions/`: numbered ADRs, append-only.
  - `proposals/`: designs in progress.
  - `archive/`: superseded docs; ignore unless asked.
  - `reports/`: findings and background. They report; they do not decide.
    Index: `design_docs/reports/README.md`.
- `prompts/`: the owner's original requests; background context only.
- `tex/`: LaTeX publications; start at `tex/AGENTS.md`. The shards and
  documents (`tex/shards/`, `tex/docs/`; at first only the templates) are
  this project's; so are `tex/bib/dreamfly.bib`, the one bibliography (entries
  are fetched with `make -C tex bib-add`, never written by hand),
  `tex/bib/corrections.json`, its corrections table, and the companions
  `tex/STYLE-project.md`, `tex/WORKFLOW-project.md` and
  `tex/preamble/dreamfly-local.sty`; and `tex/figures/`, the report's
  figures (each topic's drawings, written by hand, and the data and
  `manifest.json` that `dreamfly --figures` generates: "Conventions",
  below), and `tex/texlive-packages-project.txt`, the TeX Live packages
  only this project needs (`pgf`, `pgfplots`).
- Managed by sally_workflow, never edited here (`workflow.lock` lists
  them): `workflow/`, `.claude/skills/`, `design_docs/_*template.md`,
  `tools/workflow/`, `tools/bibtool/`, and in `tex/` the guides, the build
  files, `preamble/dreamfly.sty`, `preamble/shard-driver.tex`, `selftest/`
  and `bib/workflow-plainnat.bst`.
- `workflow.json`: this project's settings and CI jobs.

## Conventions

- Generated output goes to the repo-root `build/` (gitignored), never into
  source directories. The exception is Cargo's, which stays in its default
  `target/` (gitignored; owner, 2026-12-12).
- **Second exception: the report's figure data** (owner, 2026-12-14;
  `design_docs/proposals/report-figures.md`, Decisions, Q2). The files
  `dreamfly --figures` generates for the report are committed under
  `tex/figures/<topic>/` (each with a header naming its command, and a
  `manifest.json` per topic), so the TeX build and arXiv need no Cargo or
  GPU. They are written there only by `--figures --out tex/figures`,
  never by hand; the `figures` job of `ci.py` regenerates them into
  `build/figures/` and fails when a derived one no longer matches the
  code.

## Build, test and lint

```sh
python3 tools/workflow/ci.py          # the jobs this branch's changes need
python3 tools/workflow/ci.py --all    # every job
```

**Testing is local only** (owner, 2026-12-12): `ci.py` above is the test
script. Run it by hand before opening a PR; no git hooks, and no GitHub
Actions or other hosted CI. Do not add any.

**It passes before a PR is opened, and the PR ends with its summary
line.** The project's own jobs go in `workflow.json` under
`"ci": {"jobs": [...]}` (`python3 tools/workflow/ci.py --help`).
