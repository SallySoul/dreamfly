# Writing up the procedural landscape: how the fly-through was built, and its sources

- **Status:** Implemented (2026-12-14; accepted by the owner 2026-12-13)
- **Kind:** Design write-up
- **Author(s):** Russell Bentley (owner); first draft by Claude
- **Created:** 2026-12-13
- **Last updated:** 2026-12-14
- **Related:** item 3.3 of [mvp-roadmap.md](mvp-roadmap.md) (this
  proposal), then items 4.1, 5.1 and 6.1; the design written up,
  [app-mvp.md](app-mvp.md); how its sources are cited,
  [citing-web-sources.md](citing-web-sources.md) and
  [reference-sources-investigation.md](reference-sources-investigation.md);
  [tex/WORKFLOW.md](../../tex/WORKFLOW.md),
  [tex/WORKFLOW-project.md](../../tex/WORKFLOW-project.md),
  [tex/AGENTS.md](../../tex/AGENTS.md), [tex/STYLE.md](../../tex/STYLE.md),
  [tex/STYLE-project.md](../../tex/STYLE-project.md),
  [tex/REFERENCES.md](../../tex/REFERENCES.md); the reference shaders'
  notes, [prompts/example_1/NOTES.md](../../prompts/example_1/NOTES.md)
  and [prompts/example_2/NOTES.md](../../prompts/example_2/NOTES.md);
  original request: [prompts/mvp.md](../../prompts/mvp.md)

## Decisions

The rows dated 2026-12-12 and the first rows of 2026-12-13 are copied
from the roadmap's and [citing-web-sources.md](citing-web-sources.md)'s
Decisions tables; the rows marked "this proposal" are the owner's
answers to its Open questions (2026-12-13), relayed by the coordinator
session.

| Date | Decision | Where it applies |
|---|---|---|
| 2026-12-12 | The writing topic is `procedural-landscape` for now; a rendering-techniques topic may prove more interesting as frame-time work goes on (roadmap). | Whole proposal; §6 |
| 2026-12-12 | Each topic has a long form (thesis style) written first, then a short form fit for a conference paper; the writing comes after the application works (roadmap). | §4, §5; Implementation steps |
| 2026-12-12 | Code comments link to the sources the paper cites (roadmap; app-mvp.md, "Sources in the code"). | §3; "The code stage" |
| 2026-12-12 | The research explores Inigo Quilez's techniques for procedural sculpting (iquilezles.org); reference shaders `tcS3WD` and `4ttSWf`, the look leaning towards the first (roadmap). | §3, §4 |
| 2026-12-12 | The report is under 8 pages, citations not counted, on how the application was built, with particular attention to, and appreciation of, its sources; set as a SIGGRAPH paper, `acmart` with `acmtog` (`tex/WORKFLOW-project.md`; roadmap). The `acmtog` part is replaced by `sigconf` (2026-12-13, below). | §5 |
| 2026-12-13 | Primary sources first: "A priority when building references is that we have a primary source that's available." A web page is cited from a PDF of it that the owner saves, used as the entry's `--pdf` copy (roadmap). | §3 |
| 2026-12-13 | Talks and slides are cited when they are a primary source; videos are not cited as primary sources (roadmap). Q10 of citing-web-sources.md: "A footnote bypassing bibtool is fine, at least for this project." (owner): a relevant video may be noted in a hand-written footnote. | §3, §4 |
| 2026-12-13 | Software is cited by its GitHub or GitLab repository by preference, crates.io only where no repository serves, "a rule of thumb more than an absolute" (roadmap); pinned to the release tag the build uses (citing-web-sources.md, Q9). | §3 |
| 2026-12-13 | Q2 of citing-web-sources.md: no `shader` kind; a Shadertoy shader is cited as a web page, or as software from GitHub when its source lives there. Q6: "Shader author, prefer shadertoy author in most examples. Really only iq I think we should tie to his real name." Q7, a shader without a saved PDF: "Yes, we can use a NOTES.md entry from me." (owner). | §3 |
| 2026-12-13 | Q1 of citing-web-sources.md, the URL check: "I agree, if you can use internet archive that's fine. If not let me know and I can save a pdf for sites that you can't visit. Please don't try to subvert sites that don't want robots or agents visiting." (owner). And: "Yes, let's use my browser for those 404 pages." (owner, 2026-12-13): a page that answers scripts 404 is read in the owner's own browser. | §3; Step 1 |
| 2026-12-13 | Q5 of citing-web-sources.md, a page with no year: "Year accessed, we should decide by source if its good to pull in as a primary source or not." (owner). Such a page takes the access year; whether it is fit to cite as a primary source is decided per source. | §3 |
| 2026-12-13 | "You have my permission to download pdfs, or ask for it when you need it." (owner; reference-sources-investigation.md). The project's own rule, not the owner's words: downloaded PDFs go in the gitignored `build/` and are never committed. | Step 1 |
| 2026-12-13 | Q1, audience (this proposal): "Let's assume the reader has taken an undergraduate graphics course, or has equivalent knowledge, and we can make sure that terms like ray-marching get at least a short definition." (owner). | Context, "Audience"; §2; §4 |
| 2026-12-13 | Q2, literature breadth (this proposal): "I don't care about the history of terrain generation in general, I think the history of shader art as it pertains to my examples is what I would like to focus on." (owner). No survey of terrain rendering; the history covered is shader art's, as it bears on the two reference shaders and their sources. | Context, "Literature breadth"; §3; §4 |
| 2026-12-13 | Q3, short-form length (this proposal; the roadmap's open question): "Lets aim for 6-7 pages for the MVP report." (owner). The final report stays under 8 pages (roadmap). | §5 |
| 2026-12-13 | Q4, figure style and terms, and Q7, a sixth figure (this proposal): "Let's come back to figure questions when the writing is further along? I would like to prioritize getting the background review completed." and "I'm not sure on this one, see my answer for 4." (owner). Both deferred until the writing is further along; the reference list (Step 1) comes first. | §4; Open questions 4, 7 |
| 2026-12-13 | Q6, figures in the report (this proposal): "This sounds like sally_workflow feedback, short form can have figures, dreamfly shouldn't be an exception." (owner). The short form may carry figures; the fix is made in sally_workflow (`sally_workflow-issues.md`, issue 18), not as a dreamfly exception. | §5 |
| 2026-12-13 | Q5, where the sources discussion goes (this proposal): "Q5: I want to go with c) for now. Lets mark that down and I can re-visit during writing." (owner). Option (c), for now: no separate sources section; each technique section ends with a short sources paragraph, plus a lineage table. To be revisited during writing. | §4; §5 |
| 2026-12-13 | The report's format: "Let's lockin `sigconf`." (owner). The report uses `sigconf`, the SIGGRAPH Conference Papers track (`\documentclass[sigconf]{acmart}`), replacing `acmtog` (roadmap, Decisions); whether to add `nonacm` stays open. | §1; §5; Step 4 |
| 2026-12-13 | The report document: "Yes we will need to make the main.tex file." (owner). This proposal builds `tex/docs/report/main.tex` (roadmap item 6.1). | Goals; Step 4 |
| 2026-12-13 | Frame time by feature: "Yes lets add that feature note to the app-mvp proposal." (owner). app-mvp.md notes that `--bench` can run with features toggled, for the frame-time figure. | §4, `…:fig:frametime`; "The code stage" |
| 2026-12-13 | "Ah, I keep forgetting to accept proposals prior to merging. But both are merged, looks good." (owner, in chat, asked after PR #6 merged this proposal at Proposed): the proposal is accepted. Recorded in app-mvp.md step 1's PR. | Whole proposal |
| 2026-12-13 | Asked "May sessions save PDFs of pages that serve scripts (NVIDIA's GPU Gems, Narkowicz's blog, the WGSL spec)?" (Step 1 review): "Yes, if you can get a pdf from the page then we can use that." (owner). A session may save a PDF of a page that answers scripts and whose `robots.txt` allows it; iquilezles.org and Shadertoy stay with the owner (`tex/WORKFLOW-project.md`, "Saving web pages as PDFs"). | §3; Step 1 |
| 2026-12-13 | Software dependencies (Step 1 review): "I don't think we need to include every software dependency in the pdf file. WGPU sure, but env_logger I'm not so sure. When in doubt, a sensible default for <SoftwareProject> authors is <SoftwareProject Contributors>." (owner). wgpu kept, `env_logger` dropped; whether `log`, `bytemuck`, `winit` and `egui` are cited is still to be asked; the author default is in `tex/STYLE-project.md`. | §3; Step 1 |
| 2026-12-13 | The cone-marching slides' author `{Seven/Fulcrum}` (Step 1 review): "Sounds good." (owner). Demoscene authors are cited by their handle as the work shows it (`tex/STYLE-project.md`). | §3; Step 1 |
| 2026-12-13 | Musgrave 1989 (Step 1 review): "Sounds good." (owner). `musgrave1989synthesis` kept; its annotation claims no lineage to the slope-damped octaves that no source states. | §3; Step 1 |
| 2026-12-13 | `tcS3WD`'s access date (Step 1 review): "2026-12-12 confirmed for tcS3WD." (owner). `lerrain2025cloudy` kept as it is. | §3; Step 1 |
| 2026-12-13 | Hart 1996 (Step 1 review): "I added the hart paper." (owner). The owner saved its PDF; `hart1996sphere` is added by DOI and annotated from it. | §3; Step 1 |
| 2026-12-13 | Bilodeau's GDC 2014 talk (Step 1 review): "I can't grab the slides, sorry. We can still have a footnote." (owner). No entry; the full-screen triangle gets a video footnote in the long form (`tex/STYLE-project.md`). | §3, §4; Step 2 |
| 2026-12-13 | iquilezles.org pages (Step 1 review): "I added the iquilezles pdfs as well." (owner). The 11 articles the list waited on are added from the owner's saved PDFs, accessed 2026-12-13, the day saved. | §3; Step 1 |
| 2026-12-13 | The software cited (Step 1 review; recommended: keep winit and egui, drop log, bytemuck, pollster and png): "Yes, they stand" (owner, to the recommendations put to them). The cited software is wgpu, winit and egui; `log` and `bytemuck` dropped, `pollster` and `png` no longer waiting. | §3; Step 1 |
| 2026-12-13 | WGSL's authors (Step 1 review; recommended: keep its three current editors): "Yes, they stand" (owner, to the recommendations put to them). `baker2026webgpu` kept as it is. | §3; Step 1 |
| 2026-12-13 | The talk titles in title case (Step 1 review; recommended: accept): "Yes, they stand" (owner, to the recommendations put to them). `quilez2008rendering` and `sevenfulcrum2012rendering` kept as they are. | §3; Step 1 |
| 2026-12-14 | The long form (Step 3's gate, PR #18): "Approve, accept all" (owner, 2026-12-14, answering the recommendations put to them with PR #18). The long form is approved; the rows below record what the same words answer. | Step 3; §4 |
| 2026-12-14 | Q4 and Q7, figure vocabulary and terms, a sixth figure (Step 3 review; recommended: accept the proposal's figure vocabulary and terms; keep five figures, no sixth; US English spelling throughout): "Approve, accept all" (owner, 2026-12-14, answering the recommendations put to them with PR #18). The vocabulary is written in `tex/WORKFLOW-project.md`, the terms and spelling in `tex/STYLE-project.md`. | §4; Open questions 4, 7 |
| 2026-12-14 | Bilodeau's footnote (Step 3 review, `sally_workflow-issues.md` issue 42; recommended: in place of channel and upload date, give speaker, company and event, "Bill Bilodeau (AMD), GDC Vault, GDC 2014", and add that form to `tex/STYLE-project.md`): "Approve, accept all" (owner, 2026-12-14, answering the recommendations put to them with PR #18). | §4; `tex/STYLE-project.md` |
| 2026-12-14 | iq's lower-case titles (Step 3 review; recommended: keep them as the pages show them): "Approve, accept all" (owner, 2026-12-14, answering the recommendations put to them with PR #18). | §3 |
| 2026-12-14 | The years of `quilez2023domain` and `quilez2026distance` (Step 3 review; recommended: `quilez2023domain` stays 2023; `quilez2026distance` takes its access year and is accepted as a primary source): "Approve, accept all" (owner, 2026-12-14, answering the recommendations put to them with PR #18). | §3 |
| 2026-12-14 | The frame-time figure, `…:fig:frametime` (Step 3 review; recommended: draw it from paired headless runs with one feature disabled at a time, with the windowed total beside them as the budget check): "Approve, accept all" (owner, 2026-12-14, answering the recommendations put to them with PR #18). | §4, `…:fig:frametime` |
| 2026-12-14 | `nonacm` (Step 4; asked whether to add it, with the recommendation to add it): the owner chose "Add nonacm (Recommended)". The report is `\documentclass[sigconf,nonacm]{acmart}`: no ACM journal block, copyright or reference format; nothing claims it was published. Closes Open question 8 and the item in `tex/WORKFLOW-project.md`. | §1; §5; Step 4 |
| 2026-12-14 | Issue 18 for Step 4 (asked how to handle the managed guides' "a short form has no figures"): the owner chose "Fix in parallel (Recommended)". The fix is made in sally_workflow while Step 4 writes the text without figures; the figures are added after the sync merges into `main`. | §5; Step 4 |
| 2026-12-14 | Where the report's teaser lives (asked at the review of sally_workflow#10, the issue-18 fix): the owner chose "In main.tex (Recommended)". Under `acmart` the teaser is a `teaserfigure` in the document's `main.tex`, before `\maketitle`, labelled `<topic>:short:fig:teaser`, a `\figureplaceholder` until made; the short form does not refer to it by number (`tex/AGENTS.md`, "Topic files", synced by PR #20). Here `procedural-landscape:short:fig:teaser`, in `tex/docs/report/main.tex`, replaces the planned `…:short:fig:frame`. | §4; §5; Step 4 |
| 2026-12-14 | The ellipsoid's distance (Step 4 gate; recommended: add "in general" to `long.tex`, matching the short form and `quilez2008ellipsoid`'s annotation): "I approve your recomemdations for the questions." (owner, 2026-12-14, answering the three recommendations put to them at Step 4's gate). `long.tex` now says an ellipsoid has, in general, no closed-form distance. | §4; Step 4 |
| 2026-12-14 | The example document's teaser (Step 4 gate, `sally_workflow-issues.md` issue 49; recommended: copy the commented teaser block of sally_workflow's seed into dreamfly's own `tex/docs/example-acm/main.tex`, between the abstract and `\maketitle`, and mark issue 49 resolved here): "I approve your recomemdations for the questions." (owner, 2026-12-14, answering the three recommendations put to them at Step 4's gate). | §5; Step 4 |
| 2026-12-14 | The octaves' rotation (Step 4 gate; recommended: "rotated through an angle with rational sine and cosine" in place of "rotated by a rotation with…", in the short and long forms): "I approve your recomemdations for the questions." (owner, 2026-12-14, answering the three recommendations put to them at Step 4's gate). | §4; §5 |
| 2026-12-14 | The report's title (owner's own request at Step 4's gate): "Could we remove the "and Where Its Techniques Come From" from the title?" (owner, 2026-12-14). The title is "dreamfly: Flying Through a Ray-Marched Procedural Landscape". | §5; Step 4 |
| 2026-12-14 | The short form and the report (Step 4's gate, PRs #19 and #21): "Approve" (owner, 2026-12-14, answering "Do you approve the report?", asked about the report's PDF at `dc1cddc`). The short form and the report are approved; Step 7, the hand-over, follows in PR #21. | Step 4; Step 7 |

## Summary

The topic `procedural-landscape` writes up how dreamfly's fly-through
([app-mvp.md](app-mvp.md)) is built: ray marching a height-field
terrain and a forest of distance functions, its materials, lighting and
atmosphere, its camera, and the frame time each part costs, and, with
the care the owner asked for, where each technique comes from. It is a
design write-up for graphics readers. It is dreamfly's only topic, so
its short form is the body of the report (roadmap item 6.1); no other
topic exists to `\shardref`.

## Context and motivation

Today there is no application code and no topic (`architecture.md`).
The application is designed in [app-mvp.md](app-mvp.md); its "Scene
shader" section names the iquilezles.org article behind each technique.
The roadmap fixes the order: this proposal (item 3.3) now; the reference
list (4.1) once `bibtool` can cite web pages, Shadertoy pages and talks
(3.1, designed in [citing-web-sources.md](citing-web-sources.md)); the
long form (5.1) only after the application's scene and frame budget work
(4.2); the short form and the report (6.1) last. So this proposal plans
writing about a design that is not built: every section below that
depends on what is built says so, and the long form follows the code and
`app-mvp.md` as they stand at step 3, not this outline (`tex/AGENTS.md`:
the design doc wins).

**Owner constraints** (2026-12-13; from the roadmap's and
citing-web-sources.md's Decisions where the owner has answered, and
from Open questions where not):

- **Topic name.** New topic `procedural-landscape` (owner, 2026-12-12).
  Not a rename. A rendering-techniques topic may join or replace it
  later (roadmap, "Keeping it current"); that is a new item's proposal,
  not this one's.
- **Audience** (owner, 2026-12-13; Decisions). A reader who has taken
  an undergraduate graphics course, or has equivalent knowledge. Every
  term beyond such a course (ray marching, sphere tracing, signed
  distance function, fbm, …) gets at least a short definition (§2).
- **Literature breadth** (owner, 2026-12-13; Decisions). Quilez's
  techniques and the two reference shaders; primary sources only, videos
  at most in footnotes; software by repository. The history covered is
  shader art's, as it bears on the two reference shaders and their
  sources. Excluded: the history of terrain generation in general (no
  survey of terrain rendering), and any work not read.
- **Short form** (owner, 2026-12-13; Decisions). Aims at 6–7 pages for
  the MVP report; the final report stays under 8 pages, citations not
  counted (roadmap).
- **Relation to other topics.** None exists; nothing to `\shardref`, and
  no redundancy pass is planned (§6).
- **Code.** Yes: the application, built under its own proposal
  ([app-mvp.md](app-mvp.md), steps 1–3; roadmap items 3.2 and 4.2)
  between the reference list and the long form. This proposal designs no
  code ("The code stage", below).

**Audience.** A reader with an undergraduate graphics course or
equivalent knowledge: the rasterization pipeline, transforms, basic
shading. Ray marching, sphere tracing, signed distance functions, fbm
and the shader-art literature are not assumed: each such term in §2
gets at least a short definition.

**The code stage.** `tex/WORKFLOW.md` stage 2 produces "whatever the
proposal names" and is reviewed as that code's own review. Here it names
another proposal, [app-mvp.md](app-mvp.md), which has its own steps,
gates and Step notes:

- Stage 2 of this topic *is* app-mvp.md's steps 1–3. This proposal's
  Step 2 is ticked when app-mvp.md's step 3 merges (the frame-rate goal
  met), with those PR numbers; it is not done under this proposal.
- What the long form needs from the code, which app-mvp.md plans: the
  benchmark CSV and percentiles (`--bench`) for the performance section,
  with features toggled for the frame-time figure (a note added to
  app-mvp.md at the owner's word, 2026-12-13; Decisions); Step notes
  recording what step 3 cut to meet the budget, since the long form
  describes what survived; `--screenshot` poses for the frame figure;
  and a `Source:` comment naming each technique's source, so the long
  form's section on a technique and the function that implements it cite
  the same work.
- Keys reach the code after step 1 here: "the next code change names
  them by key too" (roadmap, step 4). Writing never changes code
  (`tex/WORKFLOW.md` stage 2): if the long form finds code and text
  disagreeing, or a technique with no `Source:` line, the long form's
  hand-over reports it and app-mvp.md's next step fixes it.
- No sally_workflow template says how a writing topic's code stage
  points at a separate code proposal (`sally_workflow-issues.md`, issue
  5); this section is dreamfly's way meanwhile.

## Goals

- `tex/shards/procedural-landscape/references.tex`: an annotated
  reference list, grouped under the long form's headings (§3).
- `tex/shards/procedural-landscape/long.tex`: the long form, thesis
  style, with figure placeholders (§4).
- `tex/shards/procedural-landscape/short.tex`: the short form, the
  report's body, aiming at 6–7 pages (owner; §5).
- `tex/docs/report/main.tex`: the `sigconf` document that assembles the
  short form (roadmap item 6.1; owner, 2026-12-13), with Step 4.

## Non-goals

- Code: the application is app-mvp.md's. An inconsistency between
  writing and code is reported, not fixed here.
- A `bibtool` change: that is item 3.1, built in sally_workflow; a
  source it still cannot add at Step 1 is listed and becomes its own
  task (`tex/WORKFLOW.md` stage 1).
- Real figures or figure tooling (placeholders only), and how
  screenshots are made reproducible (`tex/WORKFLOW-project.md`, Known
  open items: later).
- Any frame or code from the reference shaders, in the text or a figure
  (roadmap, Invariants): their licenses forbid it. The text describes
  them only as their pages and the owner's notes do.
- Techniques the application does not use (water, clouds, reprojection
  unless step 3 adds it): mentioned only where a source or a cut needs
  it.
- Performance claims without measurements (`tex/STYLE.md` §6).

## Design

### 1. Topic layout

Directory `tex/shards/procedural-landscape/`; files `references.tex`,
`long.tex`, `short.tex`, each starting with
`\shardtopic{procedural-landscape}` and the shard header of
`tex/WORKFLOW.md` ("Conventions"). Labels
`procedural-landscape:<kind>:<name>` in the long form and reference
list, `procedural-landscape:short:<kind>:<name>` in the short form.
Document `tex/docs/report/` (Step 4), copied from `docs/example-acm`
with `\documentclass[sigconf,nonacm]{acmart}` (owner: `sigconf`
2026-12-13, `nonacm` 2026-12-14; Decisions, Open question 8). New
topic: nothing is renamed. The topic is added to `architecture.md`
("Writing") at Step 1.

### 2. Terms to cover

The terms the design written up uses without defining, read line by line
from [app-mvp.md](app-mvp.md) ("Scene shader", "Frame", "Camera",
"Performance") and the roadmap's outline for item 3.3. Provisional: the
application is not built, and Step 3 re-reads the code and app-mvp.md
as they then stand and adds what they use. Each term beyond an
undergraduate graphics course gets at least a short definition (owner,
Q1).

| Term | Where it is used | Covered in §4 by |
|---|---|---|
| Implicit geometry | roadmap 3.3 outline; `AGENTS.md` | 4.1 |
| Ray marching | app-mvp.md Summary, "Scene shader" | 4.2 |
| Signed distance function (SDF), distance bound | app-mvp.md "Forest"; roadmap outline | 4.2 |
| Sphere tracing | roadmap outline | 4.2 |
| Height field | app-mvp.md "Terrain" | 4.2 |
| Step proportional to height above the terrain; refinement at the crossing | app-mvp.md "Terrain" | 4.2 |
| Value noise | app-mvp.md "Terrain" | 4.3 |
| Fractional Brownian motion (fbm), octave | app-mvp.md "Terrain", "Camera" | 4.3 |
| Analytic noise derivatives; damping octaves by slope (erosion look) | app-mvp.md "Terrain" | 4.3 |
| Level of detail (fewer octaves with distance) | app-mvp.md "Terrain", "Performance" | 4.3 |
| Domain repetition, random offset per cell | app-mvp.md "Forest" | 4.4 |
| Ellipsoid (and cone) distance functions | app-mvp.md "Forest" | 4.4 |
| Smooth minimum | app-mvp.md "Forest" | 4.4 |
| Canopy layer (marching trees only inside it) | app-mvp.md "Forest", "Performance" | 4.4 |
| Material by slope and altitude; snow line | app-mvp.md "Materials" | 4.5 |
| Normals from derivatives; normals by finite differences | app-mvp.md "Lighting" | 4.5 |
| Sun, sky and bounce lighting | app-mvp.md "Lighting" | 4.5 |
| Soft shadows by a shadow march | app-mvp.md "Lighting" | 4.5 |
| Fog by distance, colored towards the sun | app-mvp.md "Atmosphere" | 4.6 |
| Tone mapping, gamma | app-mvp.md "Color" | 4.6 |
| Flight model: heading, yaw rate, exponential smoothing, roll | app-mvp.md "Camera" | 4.7 |
| CPU height function sharing the shader's low octaves | app-mvp.md "Camera", Validation | 4.7 |
| Render scale; full-screen triangle; blit | app-mvp.md "Frame" | 4.8 |
| Frame budget, frame interval, percentile | app-mvp.md Goals, "Performance" | 4.8 |
| `f32` precision far from the origin | app-mvp.md "Performance" | 4.8 |
| Temporal reprojection | app-mvp.md Alternatives; `4ttSWf`'s notes | 4.8 (only if step 3 uses it or names it as a cut lever) |
| Shadertoy; shader art; size coding (demoscene) | roadmap outline, "sources" | 4.1; the sources paragraphs |

### 3. Reference list

Step 1 (roadmap item 4.1), after item 3.1 makes web pages, Shadertoy
pages and talks citable. Grouped under the long form's headings; each
entry says what the work is, from its abstract or what stands in for one
([citing-web-sources.md](citing-web-sources.md), "Stands in for the
abstract": a web page's saved PDF, a shader's description, a talk's
slides), and why this topic cites it (`tex/REFERENCES.md`). Breadth
is the owner's (Decisions, Q2): the sources of the techniques the
application uses, and the history of shader art as it bears on the two
reference shaders and their sources; no survey of terrain rendering. The
investigation estimated 33–56 sources (videos and crates.io left out);
that is an estimate, not a target.

Nothing below has been read for this proposal. Every work is a
candidate named by the investigation, app-mvp.md or the owner's notes,
and what it covers is to be read at Step 1.

**Reuse these keys** (already in `tex/bib/dreamfly.bib`): none. The one
entry, `shewchuk1997adaptive`, is the templates' and outside this topic.

**Seed sources** (from the owner; not a limit):

- The reference shaders, as web pages from the owner's notes
  (citing-web-sources.md, S): `tcS3WD`, "Cloudy Sunrise on Alps Lake",
  lerrain, 2025, CC-BY-NC-SA-4.0; `4ttSWf`, "Rainforest", iq, 2016,
  all rights reserved. Per the investigation, which read the owner's
  local copies of their code (Shadertoy answers 403), `tcS3WD`'s header
  credits "the examples of @IQ" and "the method of @nimitz for cloud
  rendering", and `4ttSWf`'s links iq's "fbm" and "morenoise" articles
  and a making-of video.
- iquilezles.org articles (owner: explore Quilez's techniques).

**Candidates** (provisional; kept or dropped at Step 1), by heading:

| Heading (§4) | Web pages (iquilezles.org articles, as the investigation names them) | Papers, books, talks (investigation's trial cases; to be read) | Software |
|---|---|---|---|
| 4.1 Introduction | the two reference shaders | — | — |
| 4.2 Rendering by ray marching | raymarching SDFs; raymarching terrains; the 3D SDF index | Hart 1996 (`hart1996sphere` in the trial); Keinert 2014, "Enhanced Sphere Tracing" (Eurographics) | — |
| 4.3 Terrain | FBM; value noise derivatives ("morenoise"); gradient noise derivatives; domain warping; filtering procedural textures | Perlin 1985; Perlin 2002; Musgrave 1989; Mandelbrot 1968; Musgrave, "Procedural fractal terrains", in *Texturing and Modeling* (2003) | — |
| 4.4 Forest | domain repetition; smooth minimum; ellipsoid SDF; FBM detail in SDFs | — | — |
| 4.5 Materials and lighting | outdoors lighting; soft shadows; normals for SDFs; biplanar mapping | *Real-Time Rendering* (its author list is an open question of the investigation) | — |
| 4.6 Atmosphere | better fog | course notes such as SIGGRAPH's "Advances in Real-Time Rendering" (investigation, inferred; none fetched) | — |
| 4.7 Camera and interaction | — (no source named in app-mvp.md; Step 1 looks for one or the long form says the model is ours) | — | `winit`, `egui` |
| 4.8 Performance | — | *Real-Time Rendering* | `wgpu`, `glam`, `bytemuck`, `pollster`, a logger (pinned to the tags in `Cargo.lock`) |
| 4.1 and the lineage table | all of the above, seen as a lineage | iq, "Rendering Worlds with Two Triangles…", NVSCENE 2008 slides (a talk) | — |
| Not yet placed | — | GPU Gems 3, ch. 1 (Geiss 2007; an online chapter without a DOI): the investigation tried it only as a kind of source; what it covers, and so its heading, is to be read at Step 1 | — |

- **Footnote only** (owner: videos are not primary sources): iq's
  making-of of Rainforest, "I painted a Landscape with Mathematics"
  (YouTube, as the investigation read it; also on Bilibili); `tcS3WD`'s
  recorded video on Bilibili, if the long form needs it at all.
- **Probably not cited:** nimitz's cloud method (likely "Protean
  clouds", `3l23Rh`, inferred and unconfirmed by the investigation);
  clouds are out of the MVP. Kept as a candidate only if 4.1's
  introduction credits `tcS3WD`'s sources in full.
- **The papers behind each article.** The articles cite their own
  sources (the fbm and morenoise articles link Shadertoy shaders and
  videos, per the investigation). Step 1 follows each article's links
  and references back to the paper a technique first appeared in,
  as far as the history bears on the reference shaders (Decisions, Q2).
- **What may fail at Step 1** even after item 3.1: GPU Gems (online, no
  DOI), books and chapters (issue 12), Real-Time Rendering's authors, an
  article whose page shows no year (owner: the access year, and whether
  it is fit to cite is decided per source). Each is listed in the
  hand-over, never worked around.

### 4. Long form

Thesis style, written after the application works (roadmap item 5.1).
The outline is the roadmap's first draft (2026-12-12), in its order,
with what each section states and the sources it needs. Each section
describes what the application does as app-mvp.md and the code then
describe it; where step 3 cut a technique, the section says so and why,
with the measurement.

**Sources** (owner, Q5: option (c) for now, to be revisited during
writing). There is no separate sources section. Each technique section
(2 to 8) ends with a short **sources paragraph**, written with the care
the owner asked for: who described the technique, in which kind of work
(paper, article, shader, talk), how it reached this application, and,
where it applies, what the shader-art work owes to the paper behind it
and what it adds (articles that teach, shaders that show running code).
A **lineage table** (`procedural-landscape:tab:lineage`) gathers them:
one row per technique, with its paper, its article, shader or talk, and
the place in our code that names it. Where the table sits (the
introduction or the end) is chosen while writing. The history of shader
art as it bears on the two reference shaders (owner, Q2: size-coding
demos, Shadertoy, the articles) goes in the introduction, where the
shaders are introduced. Every claim of priority ("first described in")
rests on a work read at Step 1, or is not made. Videos appear only in
footnotes.

1. **Introduction** (`procedural-landscape:sec:intro`). The fly-through
   and its goals (30 fps, the look, steering); the two reference shaders
   and what was taken from each (techniques, not code: licensing);
   implicit geometry instead of meshes, and why: a scene evaluated per
   pixel, endless without storage; the history of shader art as it bears
   on the two shaders. Sources: the shaders; Quilez's articles as the
   body of work explored; §3, "4.1 and the lineage table".
2. **Rendering by ray marching** (`…:sec:marching`). Distance functions
   and the bound they give; sphere tracing; why a height field is not a
   distance function and how it is marched instead (steps proportional
   to height above it, refinement at the crossing); step counts and
   view distance as the cost. Sources paragraph: §3, 4.2.
3. **Terrain** (`…:sec:terrain`). Value noise; fbm and its octaves;
   analytic derivatives and slope-damped octaves; fewer octaves with
   distance (level of detail); the CPU height function sharing the low
   octaves. Sources paragraph: §3, 4.3.
4. **Forest** (`…:sec:forest`). Tree distance functions (ellipsoids or
   cones with noise); domain repetition with a random offset per cell,
   and the bound it keeps or breaks; the altitude band; smooth blending
   into the ground; marching only in the canopy layer. Sources paragraph: §3, 4.4.
5. **Materials and lighting** (`…:sec:shading`). Rock, grass, forest
   floor and snow by slope and altitude; normals from derivatives and by
   finite differences; sun, sky and bounce terms; soft shadows. Sources
   paragraph: §3, 4.5.
6. **Atmosphere** (`…:sec:atmosphere`). Sky gradient and sun disc; fog
   by distance, colored towards the sun, hiding the view-distance
   cut-off; tone mapping and gamma. Sources paragraph: §3, 4.6.
7. **Camera and interaction** (`…:sec:camera`). The flight model,
   steering by the mouse, height from the path ahead and the clearance
   bound; the settings panel. Sources paragraph: §3, 4.7, or ours,
   said so.
8. **Performance** (`…:sec:performance`). Cost per pixel; the frame
   budget and how it is measured (`--bench`: percentiles of frame
   intervals on the owner's Mac); render scale; what was cut, from
   app-mvp.md's Step notes; `f32` precision. Only measured numbers
   (`tex/STYLE.md` §6). Sources paragraph: §3, 4.8.
**Figure placeholders** (the roadmap's five, and no sixth: owner,
2026-12-14, Decisions, Q4 and Q7), each a `figure` float with
`\figureplaceholder`, caption and label as the real figure will have:

| Label | Section | Caption (draft) | Needs |
|---|---|---|---|
| `procedural-landscape:fig:frame` | 1 | A frame of the fly-through: snow-capped peaks above dark conifer forest in the valleys. In the short form, the report's teaser, `procedural-landscape:short:fig:teaser`, in `tex/docs/report/main.tex` (owner, 2026-12-14, Decisions). | A `--screenshot` pose from the application (reproducibility: `tex/WORKFLOW-project.md`, later) |
| `procedural-landscape:fig:heightfield-march` | 2 | A ray marching a height field: steps proportional to its height above the terrain, refined where it crosses. | A 2D profile of the terrain, the ray and its sample points; the shared vocabulary (below) |
| `procedural-landscape:fig:octaves` | 3 | Terrain profiles by octave: the height along one line after 1, 2, 4 and all octaves of fbm, with and without slope damping. | The CPU height function sampled along a line |
| `procedural-landscape:fig:forest` | 4 | The tree layer: tree distance functions placed by domain repetition with a random offset per cell, inside the canopy band. | A 2D section through cells, trees and the band |
| `procedural-landscape:fig:frametime` | 8 | Frame time by feature: each feature's cost to the scene pass, from paired headless runs with that feature disabled, beside the whole scene's windowed frame interval against the 33.3 ms budget. | Paired headless `--bench` runs, one feature disabled at a time; a windowed `--bench` run of the whole scene as the budget check (owner, 2026-12-14, Decisions) |

**Figure vocabulary** (dreamfly's first, `tex/WORKFLOW.md`
"Conventions"; accepted by the owner, 2026-12-14, Decisions, Q4): a ray
is an arrow from the camera, drawn as a small hollow circle; sample points on a ray are filled
dots; a distance bound is a dashed circle around its sample point; a
surface (terrain profile, tree outline) is a solid thick line, filled
below for terrain; a band or cell boundary is a thin dotted line. Stated
once in the caption of the first figure with geometry
(`…:fig:heightfield-march`) and in the long form's header comment, and
written in `tex/WORKFLOW-project.md`.

**Terms and spelling** (dreamfly's first, `tex/STYLE-project.md`:
"the first topic proposes them and the owner decides"; accepted by the
owner, 2026-12-14, Decisions, Q4, and written there, with US English
spelling throughout):
*distance function* (SDF in the short form only, defined once); *ray
marching* for the general method and *sphere tracing* for marching by a
distance bound; *fbm* in prose after "fractional Brownian motion" is
defined (this said "fractal" until PR #18's review, which followed the
article; the long form the owner approved says "fractional"); *height field*, two words; the author as *Quilez* in prose and
*iq* only as a Shadertoy name.

### 5. Short form

Written only from the approved long form (`tex/STYLE.md` §7), as the
body of the report: a SIGGRAPH paper in `sigconf`. It aims at
6–7 pages for the MVP report; the final report stays under 8 pages
without citations (owner; Decisions, Q3). It keeps
the outline's order, compressed: what the application does and the
techniques that carry it, each with its sources paragraph, the measured
frame budget, and the lineage table; the sources, which the owner
singled out, are the last thing to cut.
It cuts whole subjects (camera, the precision note) before cutting
conditions or citations. It stands alone: no `\shardref` to its own long
form, and labels `procedural-landscape:short:…`. **Figures:** the
short form carries the report's figures (owner, Q6; sally_workflow's
issue 18, synced by PR #20): §4's four other figures, in `short.tex`
under `procedural-landscape:short:fig:…` labels, and the teaser,
`procedural-landscape:short:fig:teaser`, a `teaserfigure` in
`tex/docs/report/main.tex` before `\maketitle` whose caption states the
figure vocabulary and which `short.tex` does not `\ref` (owner,
2026-12-14, Decisions; `tex/AGENTS.md`, "Topic files"). Step 4 states its measured length
in pages of `sigconf`.

### 6. Redundancy pass

None planned: no other topic exists. If a rendering-techniques topic
joins later (roadmap, "Keeping it current"), its scope proposal decides
whether §4.8's material moves there and is `\shardref`ed from here.

### Invariants

- Every `tex/bib/dreamfly.bib` entry is fetched by `bibtool`; none is
  written by hand, and no source is worked around.
- No sentence describes another work beyond what was read from it.
- Every result in the long form cites where it is proved.
- The short form is written only from the approved long form.
- No code or frame from the reference shaders, or any shader whose
  license we do not hold, appears in the text, a figure or git.
- Every technique the long form describes cites the source its code's
  `Source:` comment names, or the hand-over reports the mismatch.
- Every shard file passes `check-shard`; `make -C tex check selftest
  arxiv-smoke` stays green.

## Alternatives considered

| Option | Pros | Cons | Why not chosen |
|---|---|---|---|
| A related-work topic (survey of terrain and SDF rendering) | Broader literature; a findings report | The owner asked for a write-up of how the application was built, with its sources | The roadmap's outline is a design write-up |
| One sources section at the end (Q5, a), as the roadmap's outline had it | A lineage read in one place | Credits far from the techniques | Owner chose (c) for now (Q5); to be revisited during writing |
| One sources section after the introduction (Q5, b) | The techniques read as a lineage | Credits before the techniques are explained | As above |
| Code designed in this proposal (the template's stage 2) | One document | Duplicates app-mvp.md, which the roadmap made a separate item | The code stage points at app-mvp.md |
| Figures drawn from the reference shaders | Shows the target look | Their licenses forbid it | Invariants |
| A sixth figure, sphere tracing by distance bounds | Shows §2's main idea | Not in the roadmap's figure plan | Deferred by the owner with the other figure questions (Q7) |

## Validation

- Each step: `check-shard` on its files; `make -C tex check selftest
  arxiv-smoke`; the STYLE.md cutting pass.
- This step: `python3 tools/workflow/ci.py` (no shard file exists yet,
  so no `check-shard`).
- Step 1: every annotation traceable to its abstract or stand-in
  (citing-web-sources.md); failed fetches and sources `bibtool` cannot
  add listed under Step notes; `check-shard` on `references.tex`.
- Step 3: the §2 checklist in the hand-over, re-read against the code;
  every result cited; every technique's citation matches its `Source:`
  comment; the independent read.
- Step 4: measured length; the independent read; `check-doc
  DOC=report` and `arxiv-smoke/report`.

## Implementation steps

Each step is one PR and ends at an owner gate (`tex/WORKFLOW.md`,
"Gates"): the owner reads the rendered PDF, and the approval is recorded
under Decisions. The step's own PR ticks it and adds its PR number.
Numbers follow the workflow's stages; a design write-up has no stage 6.

- [x] **Step 1: Reference list** (roadmap 4.1; needs 3.1 synced; PR #14). §3;
  add the topic to `architecture.md` ("Writing"). **Owner review.**
- [x] **Step 2: Code** (roadmap 3.2 and 4.2; PRs #7, #8, #10, #13, #12, #15): app-mvp.md's steps 1–3,
  under that proposal and its reviews ("The code stage"). Ticked here
  with their PR numbers when app-mvp.md's step 3 merges.
- [x] **Step 3: Long form** (roadmap 5.1; needs Steps 1 and 2; PR #18). §4,
  citing only approved keys; independent read before hand-over. **Owner
  review.**
- [x] **Step 4: Short form and report** (roadmap 6.1; PRs #19, #21). §5, from the
  approved long form; `tex/docs/report/main.tex`; independent read.
  **Owner review.**
- [x] **Step 7: Hand-over** (PR #21). Status Implemented; update the index.

## Step notes

- **Step 0 / scope** (2026-12-13, roadmap item 3.3): written from the
  roadmap's outline and figure plan, app-mvp.md and the investigation;
  no source was read for it, and every source named in §3 is a candidate
  to be read at Step 1. The terms table (§2) is read from app-mvp.md,
  not from code, which does not exist yet. Logged:
  `sally_workflow-issues.md` issue 5 (met again), issues 17 and 18.
  Revised the same day with the owner's answers to Q1–Q4, Q6 and Q7
  (Decisions), then Q5 (option (c), for now) and the report's class
  (`sigconf`).
  Merged at Proposed (PR #6); accepted by the owner after the merge,
  2026-12-13 (Decisions), recorded with app-mvp.md's step 1.
- **Step 1 / reference list** (2026-12-13, roadmap item 4.1, PR #14;
  revised the same day after the coordinator's review and the owner's
  answers, Decisions).
  `references.tex` with 30 new keys, each added by `bib-add`: papers by
  DOI `amanatides1984ray`, `hart1989ray`, `hart1996sphere` (annotated
  from the abstract in the owner's PDF), `keinert2014enhanced`,
  `musgrave1989synthesis`, `perlin1985image`, `perlin2002improving`
  (abstracts from Crossref; Keinert's from its diglib.eg.org page);
  web pages `quilez2019fbm` (the owner's saved PDF), `quilez2016rainforest`
  and `lerrain2025cloudy` (the owner's `NOTES.md`; the annotations also
  read the header comments of the owner's copies of their code under
  `prompts/example_*/`, gitignored), iq's articles from the owner's saved
  PDFs (`prompts/web_pdfs/`, accessed 2026-12-13, the day saved)
  `quilez2002raymarching`, `quilez2008ellipsoid`,
  `quilez2008raymarching`, `quilez2008value`, `quilez2010better`,
  `quilez2010soft`, `quilez2013outdoors`, `quilez2013smooth`,
  `quilez2015normals`, `quilez2023domain`, `quilez2026distance`, and
  `narkowicz2016aces` and
  `baker2026webgpu` (PDFs the session printed, below); book chapters
  `green2005implementing` and `donnelly2005pixel` (`MANUAL=incollection`,
  PDFs the session printed); talks `quilez2008rendering` and
  `sevenfulcrum2012rendering` (slides downloaded to `build/refs/pdf/`,
  read in full); software pinned to `Cargo.lock`'s tags (READMEs read at
  the pinned commits) `gfxrscontributors2026wgpu` (`AUTHOR=`, the
  owner's), `thewinitcontributors2026winit`, `ernerfeldt2026egui`
  (`CARGO_TOML=crates/egui/Cargo.toml`). Reused: none. The owner
  limited the software to wgpu, winit and egui (Decisions), so
  `log` and `bytemuck`, added at first, were dropped by a second rebuild
  (below).
  - **Field sources.** fbm: as trial G1 (heading "fBM - 2019"; accessed
    2026-12-13, the PDF's date). Rainforest: as G2. `tcS3WD`: title,
    user, year from `NOTES.md` ("Created on: 2025-02-20"); accessed
    2026-12-12, the day the owner wrote the notes (their commit date),
    inferred at first, not asked (issue 23), then confirmed by the owner
    (Decisions). NVSCENE: as G3.
    Cone marching: title slide ("Rendering Mandelbox fractals faster /
    with Cone Marching", "Seven/Fulcrum", "the longer version of the
    presentation given at Revision 2012"), title joined and title-cased
    as G3 was; year 2012 from the slide, no month printed. `winit`'s and
    `egui`'s authors are their `Cargo.toml`'s,
    each standing for its project, so the "<Project> contributors"
    default (`tex/STYLE-project.md`) changes none. Narkowicz: heading,
    byline and "Posted on January 6, 2016" from the page. GPU Gems 2
    chapters: title, author and chapter number from each chapter's
    heading; book title, editor (Pharr; Fernando is the series editor),
    publisher and year from the book's copyright page, reproduced on each
    chapter's page. WGSL: title and "W3C Candidate Recommendation Draft,
    28 November 2026" from the page; authors are its three current
    Editors (the two Former Editors left out); URL the latest-version
    address the page was printed from. iq's articles: title and year from
    each page's heading ("Inigo Quilez :: articles :: <title> - <year>"),
    the title in the heading's case with acronyms braced (as `{fBM}`),
    the author `Quilez, Iñigo` (`tex/STYLE-project.md`). Two years are
    not plain: "distance functions" shows none, so it takes the access
    year, 2026, and whether it is fit to cite is the owner's to say
    (`tex/AGENTS.md`); "domain repetition" shows "2008, 2013, 2023" and
    takes 2023, the version read (issue 41). Hart 1996: Crossref's record,
    which matches the PDF (The Visual Computer 12, 527–545).
  - **PDFs the session saved** (owner's answer, Decisions; headless
    Chrome, a fresh profile, 2026-12-13; `robots.txt` read first, each
    page answered 200): `build/refs/pdf/narkowicz_aces/` from
    knarkowicz.wordpress.com, `gpugems2_ch26_green/` and
    `gpugems2_ch8_donnelly/` from developer.nvidia.com (its cookie banner
    prints over every page; the text is all there, issue 40),
    `w3c_wgsl/` from w3.org. SlideShare, the one host of Bilodeau's
    slides, answered with a bot check, so nothing was saved from it.
  - **Rebuilt `dreamfly.bib`.** The owner dropped `env_logger`; no tool
    removes an entry and hand edits are forbidden (issue 38), so, since
    these entries existed only in this PR, `dreamfly.bib` was reset to
    `main`'s and every kept entry added again with the same `bib-add`
    arguments; each came back identical to the first run (Keinert's
    `pages` included). Rainforest's URL check failed on the rebuild while
    the Internet Archive's API timed out (issue 39) and passed when run
    again.
  - **Second rebuild of `dreamfly.bib`.** After the owner's answer on
    software, `dreamfly.bib` was reset to `main`'s again and the 30 kept
    entries added with the same `bib-add` arguments; each came back
    identical, and only `log` and `bytemuck` are gone (issue 38).
  - **Waiting on a tool:** JCGT's hash paper, cited in `terrain.rs` and
    `scene.wgsl` (issue 30). `pollster` and `png` are not cited (owner,
    Decisions), so they no longer wait. Nothing waits for the owner's
    PDFs any more: 15 pages first waited (11 on iquilezles.org, saved by
    the owner; 4 the session saved), and Hart 1996.
  - **Footnote, no entry:** Bilodeau's GDC 2014 "Vertex Shader Tricks"
    (the full-screen triangle), known only as a recording (owner,
    Decisions): a video footnote in the long form. The code's `Source:`
    lines for it (`blit.wgsl`, `scene.wgsl`) point at the GDC Vault
    recording; changing them is app-mvp.md's, later.
  - **Code comments that say more than their sources** (writing does not
    change code; for app-mvp.md): `scene.wgsl`'s `lod_octaves` credits
    "Raymarching terrains" with "fewer octaves, coarser steps, farther",
    but the article has only the coarser steps; the sky's sun disc and
    glow are credited as "after Quilez's outdoor lighting", which
    describes neither.
  - **Source: lines after PR #15** (`tools/check_sources.py`: 33 lines,
    no problem): every URL maps to a key above or to a waiting item.
  - **Candidates closed out** (§3's table):
    - Kept: everything listed above, all 11 iq articles included;
      `smin`, `ellipsoids` and `normalsSDF` are in app-mvp.md's plan but
      not the code (the trees are cones, the normals analytic), and their
      annotations say so.
    - Footnote: Bilodeau.
    - Dropped, not used by the code or the plan, so outside the breadth
      (Decisions, Q2): iq's gradient noise derivatives, domain warping,
      filtering procedural textures, biplanar mapping and fbm detail in
      SDFs (the code uses value noise, no warping, filtering, texturing
      or SDF detail); the 3D SDF index (an index, `distfunctions` is
      the page used).
    - Dropped: GPU Gems 3 ch. 1 (Geiss): read only as a kind of source
      by the investigation; no part of the code or plan names it.
    - Dropped: "Advances in Real-Time Rendering" course notes: inferred
      by the investigation, no course named and none fetched; the fog
      cites iq's article.
    - Dropped: Mandelbrot and Van Ness 1968 (no abstract readable:
      SIAM); *Real-Time Rendering* and Musgrave's chapter in *Texturing
      and Modeling* (no abstract, and outside the breadth unless the
      long form needs them); nimitz's cloud shader (clouds are out of
      the MVP); `naga` (inside the wgpu repository, cited with it).
    - 4.7 Camera and interaction: the model is ours; `camera.rs` says so
      ("The flight model is ours", its parts textbook smoothing and a
      look-ahead), so the long form says so and cites no source.
  - **Review fixes.** Perlin 1985's "why" no longer says "built per
    pixel" (the abstract says "parallelizable at the pixel level"); Perlin
    2002's quintic derivatives are marked as the code's claim, not the
    abstract's; Musgrave's "why" claims no lineage. `log` has no "why"
    at first; the owner then dropped it (Decisions).
  - **Process notes.** `env_logger` was added with GitHub's organisation
    as its author before asking, where `tex/AGENTS.md` says to stop and
    ask; `tcS3WD`'s access date was inferred, not asked (issue 23).
  - **Failed fetches:** one HTTP 429 from doi.org, run again (issue 37);
    the Archive timeouts above (issue 39).
  - Logged: issues 29–41; 29, 32 and 34 updated with the owner's
    answers.
- **Step 3 / long form** (2026-12-14, roadmap item 5.1, PR #18). `long.tex`,
  sections 1–8 in §4's order, each technique section closing with its
  sources paragraph; the lineage table (`…:tab:lineage`) at the end of
  the introduction, beside the shader-art history; a second table
  (`…:tab:march-history`) for the terrain's scene pass by change; the
  five figure placeholders with §4's labels and captions, the figure
  vocabulary in the first geometric figure's caption and the header
  comment (provisional until the owner accepted it, 2026-12-14).
  - **The outline against the code.** §4 was written before the code;
    the text follows the code (app-mvp.md, Decisions and Changes): one
    march for terrain and trees, not a canopy march (13.4 ms against
    4.5 ms); no smooth minimum; cones, not ellipsoids, with no crown
    noise; the cones' analytic normals, not finite differences; the far
    fade, not the fog, hides the cut-off; render scale is not a lever.
    Each cut is said in the text with its measurement. §2's
    "canopy layer" is now the test that skips the trees
    (`canopy_free`), and over-relaxation, the cone pre-pass, the lattice
    texture, Lipschitz bounds and the far fade are terms §2 did not
    list; each is defined.
  - **Read past annotations, and widened in `references.tex`:**
    `hart1996sphere` (Theorem 1, the recurrence, "unbounding sphere";
    the owner's PDF); `keinert2014enhanced` (§3.1, over-relaxation and
    its fallback; the paper's PDF from the Eurographics Digital Library,
    downloaded 2026-12-14 to `build/refs/pdf/keinert2014/` in the main
    checkout, not committed, as the owner allowed); `quilez2008value`
    (its erosion listing); `quilez2002raymarching` (refinement, error
    linear in distance, material rules), whose "why" was also wrong:
    the code's step is proportional to the height above the terrain,
    which the article does not have (sphere tracing on a slope bound,
    `hart1996sphere`); `quilez2016rainforest` (its tags, from the
    owner's notes, include reprojection).
  - **Footnotes.** The Rainforest making-of: title and channel from
    YouTube's oEmbed, upload date 2022-04-10 from the page's JSON, read
    2026-12-14. Bilodeau: title, speaker, company and event from the GDC
    Vault page (re-read by script 2026-12-14); channel and upload year
    are not on the page (issue 42), so put to the owner.
  - **Numbers.** None was measured for the text: every number comes
    from app-mvp.md's Step notes or Outcome, march-start-bounds.md or
    cheaper-lattice.md, each named in a `%` comment beside it (issue 44).
    No new `--bench` run was needed; the frame-time figure stays a
    placeholder.
  - **Not cited: the JCGT hash** (issue 30); the text names it as a PCG
    hash from a JCGT article not yet in the bibliography.
  - Logged: issues 43, 44; 42 met again.
  - **Review round** (2026-12-14, the coordinator's review of PR #18).
    Three `%` comments placed mid-line had deleted prose from the PDF;
    each comment is now on its own line, and no other prose line holds a
    `%` (issue 45). Two errors in app-mvp.md, found against the code and
    corrected there with a dated note: the sun's disc is 0.89–1.15°
    across (`2 acos` of `SUN_COS_INNER` and `SUN_COS_OUTER`), not 0.6°,
    which `scene.wgsl`'s comment still says (a code follow-up); and the
    terrain's top is 3,700 m (`700 + 1500 × 2`), not 2,300 m. The text
    now names each measurement's configuration where two differ (the
    canopy march's 13.4 ms with shadows off, the single march's 4.5 ms
    with shading also off; the features' 10 s paired runs against the
    terrain's 60 s mean), and the lineage table follows the code's
    `Source:` lines (`sky` and `quilez2010better`, `lod_octaves` and
    `quilez2002raymarching`, `scene_ball` for the step, a PCG row
    without a key). `quilez2008value`'s annotation now gives its
    listing's rotation, `mat2(0.8,-0.6,0.6,0.8)`, read from the owner's
    PDF; the text credits it. "Fractal Brownian motion" is now
    "fractional", as the article and annotation say. ACES's expansion is
    general knowledge, noted in a `%` comment.
  - **Approved** (owner, 2026-12-14, "Approve, accept all", answering
    the five recommendations put to them; Decisions). Recorded in the
    same PR: the figure vocabulary in `tex/WORKFLOW-project.md`; the
    terms, US spelling and the talk-video footnote form in
    `tex/STYLE-project.md`; the remaining British spellings changed
    (`tunnelled`, `travelled` in `long.tex`; `neighbour(s/ing)` in
    `references.tex`); the provisional note dropped from `long.tex`'s
    header; and `fig:frametime`'s placeholder and caption redrawn as
    paired headless runs with the windowed total beside them.

- **Step 4 / short form and report** (2026-12-14, roadmap item 6.1,
  PR #19).
  `short.tex`, written only from the approved `long.tex`, in §4's order;
  `tex/docs/report/main.tex`, copied from `docs/example-acm`, as
  `\documentclass[sigconf,nonacm]{acmart}` (owner, Decisions), titled
  and with an abstract, CCS concepts (`\ccsdesc` only, no CCSXML) and
  keywords written from the short form; author Russell Bentley, with no
  affiliation, which the owner has not given.
  - **Measured length** (`make -C tex check-doc DOC=report`, text without
    figures): the text runs from page 1 to halfway down page 6's right
    column, about 5.75 pages of `sigconf`; the references fill the rest
    of page 6 and page 7. The five planned figures, at the long form's
    placeholder size, add about 0.7 page, which brings the text to about
    6.5 pages, inside the 6–7 the owner set and under 8 without
    citations. Re-measured once the figures are in.
  - **What was cut**, by section (no citation was cut: all 30 keys of
    the long form are cited): §1, the settings panel and the figure;
    the detail of Quilez's history (named names and years) and of the
    reference shaders' pages. §2, the sphere-tracing
    recurrence's display, the 99.9th slope percentile, the cost paragraph's start distance and
    skip, and over-relaxation's safety remark. §3, the lattice's
    rotation's sine and cosine, the CPU height test and its tolerance
    (which needs the precision note). §4, the forest's caps' derivation,
    the clearing's extrapolation,
    the far trees' size in pixels, the march's skip conditions, and the
    cut design's numbers other than the two costs. §5, the snow line's
    wander and the trees' shading paragraph (needles, whorls, wrap
    light). §6, the far fade's pose height. §7, the flight model's
    equations, its constants and the backstop, kept as one paragraph with
    its two citations. §8, the pass details, the render scale's
    explanation, the 3\% shading share, the measurement of each lever
    not kept, and **the precision note, whole** (owner's brief: cut
    first).
  - **Figures** were left out of this PR until sally_workflow's fix to
    issue 18 was synced (owner, Decisions: "Fix in parallel"); they were
    added by the next PR (below).
  - **Code:** `scene.wgsl`'s sun-disc comment now says 0.89–1.15° across,
    as Step 3's review found; nothing else in the code changed.
  - **Independent read** (a read-only subagent given both forms, §5,
    `references.tex` and the style guides): no number differed and no
    key was missing. Fixed from it: conditions dropped from kept numbers
    (the 16-step shadow march "as first cut", on flat ground with the sun
    at 20°, to 20 km; every fourth pixel's ray; the pre-pass's own
    share; paired runs), two changed attributions (the 1 ms saved
    "together with" the clearing read; each octave's *gradient* rotated),
    Rainforest's normals "for terrain and clouds", the outdoors rig's
    "small outdoor scenes", terms used before their definition (octaves,
    value noise, domain repetition, unbounding sphere, pixel quads,
    render scale), and the derivations of the 3,700 m and 4.4 m bounds.
    Not fixed, as it is the approved long form's: `long.tex` says an
    ellipsoid has "no closed-form distance", where the annotation of
    `quilez2008ellipsoid` says "in general"; the short form says "in
    general".
  - Logged: issues 46–48; 43 met again.
  - **Figures** (2026-12-14, PR #21, after the sync, PR #20). The teaser
    `…:short:fig:teaser` (6 cm, full width) in `tex/docs/report/main.tex`
    before `\maketitle`, its caption stating the figure vocabulary, with
    a comment naming the topic; `…:short:fig:heightfield-march`,
    `…:short:fig:octaves`, `…:short:fig:forest` and
    `…:short:fig:frametime` in `short.tex` as `\figureplaceholder`
    floats, with the long form's descriptions and captions (the
    vocabulary sentence moved from the height-field caption to the
    teaser's), each referred to in the text. All four kept: the page
    budget holds them. **Measured length:** the text and its floats run
    from page 1 to the bottom of page 7's left column, with Table 2 and
    the frame-time figure at the top of the right column, about 6.75
    pages of `sigconf`, inside the owner's 6–7 and under 8 without
    citations; with the references, 8 pages. Logged: issue 49.

- **Step 7 / hand-over** (2026-12-14, PR #21). The owner approved the
  short form and the report (Decisions, "Approve"); Status set to
  Implemented and the index updated. Every Open question here is
  decided. Left for later work, not this proposal's: the figures are
  still placeholders (how screenshots are made reproducible is open in
  `tex/WORKFLOW-project.md`); the JCGT hash is named in the text but not
  cited (`sally_workflow-issues.md` issue 30); the report's affiliation
  is empty, the owner having given none.

## Open questions

For the owner. Each lists options; where a lean is given it is a
suggestion, not a decision.

- [x] **1. Audience.** Decided by the owner, 2026-12-13 (Decisions,
  Q1): a reader with an undergraduate graphics course or equivalent;
  terms beyond it get at least a short definition.
- [x] **2. Literature breadth.** Decided by the owner, 2026-12-13
  (Decisions, Q2): the history of shader art as it bears on the two
  reference shaders; no history of terrain generation in general.
- [x] **3. Short-form length.** Decided by the owner, 2026-12-13
  (Decisions, Q3): 6–7 pages for the MVP report.
- [x] **4. Figure vocabulary and terms** (§4). Decided by the owner,
  2026-12-14 (Decisions, Q4 and Q7): the vocabulary and terms proposed,
  with US English spelling throughout; deferred on 2026-12-13 until the
  writing was further along.
- [x] **5. Where the sources discussion goes.** Decided by the owner,
  2026-12-13, for now (Decisions, Q5): (c), a sources paragraph closing
  each technique section, plus a lineage table; to be revisited during
  writing.
- [x] **6. Figures in the report.** Decided by the owner, 2026-12-13
  (Decisions, Q6): the short form may carry figures; the change is made
  in sally_workflow (issue 18), not as a dreamfly exception.
- [x] **7. A sixth figure** for sphere tracing by distance bounds
  (Alternatives), or the height-field figure with an inset. Decided by
  the owner, 2026-12-14 (Decisions, Q4 and Q7): five figures, no
  sixth.
- [x] **8. The report's class.** Decided by the owner, 2026-12-13
  (Decisions): `sigconf`; and 2026-12-14 (Decisions): with `nonacm`.

## Changes

<!-- Dated one-line records of changes after acceptance. -->

- 2026-12-14 (owner, in chat: "Can we generate the missing figures for
  the writeup?"): real figures, and the tooling that makes them, are now
  in scope, replacing the Non-goal "Real figures or figure tooling
  (placeholders only)"; designed in [report-figures.md](report-figures.md)
  (Proposed), which also proposes how screenshots are made reproducible.
