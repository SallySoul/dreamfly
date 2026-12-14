# Writing rules for `dreamfly`

This project's additions to `tex/WORKFLOW.md`, read with it. Seeded: the
project keeps it, and sync never writes it.

## The report

The one publication is the report: under 8 pages, citations not counted,
on how the application was built, with particular attention to, and
appreciation of, its sources (owner, 2026-12-12). A topic's scope proposal
says which part of it the topic becomes.

It is set as a SIGGRAPH technical paper, with `acmart` (owner,
2026-12-12): it will not be submitted, but it should look as if it
belongs there. The document uses the `sigconf` format, the SIGGRAPH
Conference Papers track (`\documentclass[sigconf]{acmart}`; owner,
2026-12-13, replacing `acmtog`: `design_docs/proposals/mvp-roadmap.md`,
Decisions); `docs/example-acm` shows the shards under `sigconf`. It adds
`nonacm` (owner, 2026-12-14: "Add nonacm (Recommended)"): no ACM journal
block, copyright or reference format, and nothing claims it was
published (`\documentclass[sigconf,nonacm]{acmart}`; the document is
`docs/report/`).

## Saving web pages as PDFs

`tex/AGENTS.md` ("Manual entries") has the owner save a web page's PDF
from their own browser. In dreamfly a session may save it itself (owner,
2026-12-13: "Yes, if you can get a pdf from the page then we can use
that."), when all of these hold:

- the page answers scripts (no error, no bot check, no login), and the
  site's `robots.txt` does not disallow its path;
- the site is not one the owner reads for us: iquilezles.org and
  shadertoy.com stay with the owner (owner, 2026-12-13: "Please don't
  try to subvert sites that don't want robots or agents visiting.");
- the PDF is printed from the page as served (headless Chrome's
  `--print-to-pdf`, a fresh profile, no cookies accepted), into its own
  directory under `build/refs/pdf/`, never committed, and added with
  `PDF=` and the day it was printed as `ACCESSED=`.

The hand-over says which PDFs the session made, from which URL. A page
that fails any of these is listed for the owner, as before.

## Figure vocabulary

dreamfly's, proposed by `procedural-landscape` and accepted by the owner
(2026-12-14: "Approve, accept all";
`design_docs/proposals/procedural-landscape-writing.md`, Decisions):

- a ray is an arrow from the camera, which is drawn as a small hollow
  circle;
- sample points on a ray are filled dots;
- a distance bound is a dashed circle around its sample point;
- a surface (terrain profile, tree outline) is a solid thick line,
  filled below for terrain;
- a band or cell boundary is a thin dotted line.

A topic states it once, in the caption of its first figure with
geometry. The templates
(`tex/shards/example*/`) draw each point as a filled dot labelled in math
italic ($a$, $b$, $c$), and a directed line as an arrow from its first
point to its second.

## Screenshots

How a figure taken from the running application is made so that it can
be reproduced (owner, 2026-12-14: "Accept all, valley", accepting
`design_docs/proposals/report-figures.md`, §4 and its Decisions, Q3 and
Q6; it was a Known open item here since 2026-12-12):

- A screenshot in a document is made only by `dreamfly --figures teaser`
  (or a later `--figures` name for a rendered figure), never by hand or
  from the window. It renders as `--screenshot` does: 1280×720, every
  feature, render scale 1, time 0, no panel.
- It is made from a clean tree: the tool refuses while
  `git status --porcelain -- crates Cargo.lock` lists anything, so the
  commit it records is what made it.
- It records the commit, the pose `X,Z,HEADING` and the camera position
  the flight model gives it, the size, render scale, features and time,
  and the GPU adapter, in the topic's `tex/figures/<topic>/manifest.json`
  (with the date) and in the PNG's own text chunks.
- Remaking it is `git checkout <commit>` and
  `cargo run --release -- --figures teaser --out tex/figures`. On the same
  machine the PNG is byte-identical (checked at the proposal's step 4);
  on another GPU or driver, close.
- The `figures` job of `ci.py` reports it **stale**, a warning and not a
  failure, when a file it depends on (`crates/dreamfly/shaders/`,
  `src/scene.rs`, `src/terrain.rs`, `src/camera.rs`, `src/screenshot.rs`)
  changed since its commit. Remaking it needs the owner's eye: the
  caption and `\Description` are read against the new frame. `ci.py`
  prints only `pass` for the job, so a session that changes one of those
  files reads `build/ci/figures.log` for the warning and names a stale
  figure in its hand-over (sally_workflow issue 53).
- A caption or `\Description` says only what the frame shows.

## Known open items

None.
