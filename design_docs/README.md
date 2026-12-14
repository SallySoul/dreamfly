# Design docs index

One line per document. Keep this list current: it's how humans and agents find
things without reading every file. The statuses, the choice of template
and the rules for keeping this index are in
[workflow/design_docs.md](../workflow/design_docs.md).

## Living docs

| Doc | Status | Summary |
|-----|--------|---------|
| [architecture.md](architecture.md) | Draft | How the system works today |

## Decisions (ADRs)

| # | Title | Status |
|---|-------|--------|

## Proposals

| Doc | Status | Summary |
|-----|--------|---------|
| [proposals/mvp-roadmap.md](proposals/mvp-roadmap.md) | Implemented | Roadmap to the MVP of both deliverables: references first, then the application and the `procedural-landscape` topic and report |
| [proposals/reference-sources-investigation.md](proposals/reference-sources-investigation.md) | Proposed | Which kinds of source `procedural-landscape` will cite, and what fails with each in `bibtool` today (roadmap item 1.1) |
| [proposals/citing-web-sources.md](proposals/citing-web-sources.md) | Implemented | How `bibtool` cites web pages, Shadertoy shaders and talks from the owner's saved PDFs, pins software to a release tag, and notes videos (roadmap item 2.1) |
| [proposals/app-mvp.md](proposals/app-mvp.md) | Implemented | The MVP application: a mouse-steered fly-through of a ray-marched procedural landscape (snowy peaks, conifer forest, soft shadows, sky) at 30 fps or more |
| [proposals/procedural-landscape-writing.md](proposals/procedural-landscape-writing.md) | Implemented | Writing scope for the topic `procedural-landscape`: audience, reference-list headings, long- and short-form outline, figure plan (roadmap item 3.3) |
| [proposals/cheaper-lattice.md](proposals/cheaper-lattice.md) | Implemented | The terrain's lattice from a 256² texture, one gather per cell, instead of nested PCG hashes: scene pass p99 26.7 → 15.4 ms headless; a new landscape and new poses (app-mvp step 3a's first lever) |
| [proposals/march-start-bounds.md](proposals/march-start-bounds.md) | Implemented | A start distance per ray so the terrain march skips its approach: a ¼-resolution cone pre-pass (built; scene pass p99 15.0 → 9.9 ms headless), with the owner's CPU-built bounding mesh prototyped and measured as the alternative (app-mvp step 3a's second lever) |
| [proposals/report-figures.md](proposals/report-figures.md) | Accepted | The report's five figures made from the application's own code: a `dreamfly --figures` subcommand writes data that pgfplots/TikZ draws in the figure vocabulary; a reproducible teaser screenshot (the `valley` pose); frame time from paired benchmark runs; a check that each figure still matches the code |

## Reports

Indexed in [reports/README.md](reports/README.md).

## Component-local designs

| Component | Doc | Status |
|-----------|-----|--------|
| `crates/dreamfly` (the application) | [crates/dreamfly/AGENTS.md](../crates/dreamfly/AGENTS.md): invariants and conventions | Living |
