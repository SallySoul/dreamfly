# Plan: the road to an MVP of both deliverables

- **Status:** Implemented (2026-12-14; accepted by the owner 2026-12-12)
- **Kind:** Plan (roadmap)
- **Author(s):** Russell Bentley (owner); first draft by Claude
- **Created:** 2026-12-12
- **Last updated:** 2026-12-14
- **Related:** [app-mvp.md](app-mvp.md) (the application, item 3.2);
  [architecture.md](../architecture.md);
  [sally_workflow-issues.md](../reports/sally_workflow-issues.md);
  [tex/WORKFLOW.md](../../tex/WORKFLOW.md),
  [tex/WORKFLOW-project.md](../../tex/WORKFLOW-project.md);
  the reference shaders' notes, `prompts/example_1/NOTES.md` and
  `prompts/example_2/NOTES.md`; original request:
  [prompts/mvp.md](../../prompts/mvp.md) and the owner's reply of
  2026-12-12 (below)

## Decisions

| Date | Decision | Where it applies |
|---|---|---|
| 2026-12-12 | The roadmap is accepted (owner). | Whole plan |
| 2026-12-12 | This is a roadmap for the MVP of both deliverables; sub-proposals are written along the way where needed. | Whole plan |
| 2026-12-12 | References come first: identify the reference problems found so far (step 1), then a proposal for dealing with them, such as how `bibtool` handles Shadertoy and other references (step 2). | Steps 1–2 |
| 2026-12-12 | The writing topic is `procedural-landscape` for now; a rendering-techniques topic may prove more interesting as frame-time work goes on. | Items 3.3, 4.1; "Keeping it current" |
| 2026-12-12 | Each topic has a long form (thesis style) written first, then a short form fit for a conference paper; the writing comes after the application works. | Steps 5–6 |
| 2026-12-12 | Code comments link to the sources the paper cites. | [app-mvp.md](app-mvp.md) |
| 2026-12-12 | The research explores Inigo Quilez's techniques for procedural sculpting (iquilezles.org); reference shaders `tcS3WD` and `4ttSWf`, the look leaning towards the first. | Items 1.1, 3.2, 3.3 |
| 2026-12-12 | The report is set as a SIGGRAPH paper (`acmart`, `acmtog`). | Item 6.1 |
| 2026-12-13 | Each step ends in at least one PR, and may end in more: one per item, or one per step of an item's own proposal. | "Steps" |
| 2026-12-13 | Items of one step run in parallel, each in its own session and worktree, when this roadmap allows it; this overrides `/implement-proposal`'s one-session-at-a-time rule (`sally_workflow-issues.md`, issue 9). | "Steps" |
| 2026-12-13 | Item 3.1 is done by a session started from dreamfly that works in its own worktree of sally_workflow and opens its PR there; a dreamfly PR then syncs it. | Item 3.1 |
| 2026-12-13 | Primary sources first: "A priority when building references is that we have a primary source that's available." A web page is cited from a PDF of it that the owner saves, used as the entry's `--pdf` copy. Confirmed by the owner, 2026-12-13: "Those decisions make sense to me." | Items 2.1, 4.1 |
| 2026-12-13 | Talks and slides are cited when they are a primary source; videos are not cited as primary sources. The owner leans towards noting a relevant video in a footnote ("Maybe we can note relevant videos in a footnote?"); how is a question for 2.1. Confirmed by the owner, 2026-12-13: "Those decisions make sense to me." The footnote stays a leaning. | Items 2.1, 4.1 |
| 2026-12-13 | Software is cited by its GitHub or GitLab repository by preference, crates.io only where no repository serves ("a rule of thumb more than an absolute"). | Items 2.1, 4.1 |
| 2026-12-13 | Short-form length, asked at item 3.3: "Lets aim for 6-7 pages for the MVP report." (owner). The final report stays under 8 pages. Recorded in [procedural-landscape-writing.md](procedural-landscape-writing.md)'s Decisions. | Items 3.3, 6.1 |
| 2026-12-13 | The report's format: "Let's lockin `sigconf`." (owner). The report uses `sigconf`, the SIGGRAPH Conference Papers track (`\documentclass[sigconf]{acmart}`); this supersedes the `acmtog` part of the 2026-12-12 row. Whether to add `nonacm` stays open (`tex/WORKFLOW-project.md`). | Items 3.3, 6.1 |
| 2026-12-13 | The report document: "Yes we will need to make the main.tex file." (owner). Item 3.3's proposal builds `tex/docs/report/main.tex`, in its step 4 (item 6.1). | Item 6.1 |
| 2026-12-13 | Where item 2.1's proposal lives: "Let's handle those proposals here in dreamfly." (owner). Item 2.1's proposal, and by the owner's words proposals of this kind found here, are written in dreamfly's `design_docs/proposals/`; the code is still made in sally_workflow (item 3.1). Confirmed by the owner, 2026-12-13: "Yes, let's handle changes to sally_workflow here where the context lives." | Item 2.1; Open questions |
| 2026-12-14 | The long form (item 5.1, PR #18): "Approve, accept all" (owner, 2026-12-14, answering the recommendations put to them with PR #18). The long form is approved; the recommendations it answers are recorded in [procedural-landscape-writing.md](procedural-landscape-writing.md)'s Decisions. | Item 5.1 |
| 2026-12-14 | `nonacm` (item 6.1; asked whether to add it, with the recommendation to add it): the owner chose "Add nonacm (Recommended)". The report is `\documentclass[sigconf,nonacm]{acmart}`. Recorded in [procedural-landscape-writing.md](procedural-landscape-writing.md)'s Decisions; closes the item in `tex/WORKFLOW-project.md`. | Item 6.1 |
| 2026-12-14 | The short form and the report (item 6.1, PRs #19 and #21): "Approve" (owner, 2026-12-14, answering "Do you approve the report?", asked about the report's PDF at `dc1cddc`). Recorded in [procedural-landscape-writing.md](procedural-landscape-writing.md)'s Decisions. | Items 6.1, 6.2 |

## Summary

The ordered work from today (no code, no topic) to an MVP of both
deliverables: the fly-through application of [app-mvp.md](app-mvp.md),
and a report whose one topic, `procedural-landscape`, has an approved
reference list, long form and short form, assembled as a SIGGRAPH-style
paper. References come first because dreamfly's main sources (web
articles, Shadertoy shaders, talks) are ones `bibtool` cannot cite today,
and finding that out early is what dreamfly is for (`AGENTS.md`,
"Project").

## Target

| Measure | Today | Target | How it is measured |
|---|---|---|---|
| The application's goals ([app-mvp.md](app-mvp.md), Goals: 30 fps, scene, steering, settings, sources) | No code | All met | That proposal's Validation; its Outcome section |
| `procedural-landscape`'s reference list, long form and short form | None | Each approved by the owner | A Decisions row per gate (`tex/WORKFLOW.md`, "Gates") |
| Sources the topic needs that `bibtool` cannot add | Unknown (web articles and Shadertoy shaders, at least) | None, or each listed with the owner's decision on it | Item 1.1's findings, then item 4.1's hand-over |
| The report document `tex/docs/report/` | None | Builds as `sigconf`; `make -C tex check arxiv-smoke` passes | `ci.py` |
| sally_workflow problems met on the way | 7 logged | Each logged in `sally_workflow-issues.md` when met | The log |

## Context

Today: the workflow, the design docs and the `tex/` templates; no code
and no topic (`architecture.md`). The owner read the two reference
shaders and saved their notes (`prompts/example_*/NOTES.md`; their code
and frames are kept locally, not committed, for license reasons). The
alternative to this plan is one proposal holding the application and the
topic; it was drafted and set aside for this roadmap, because the
reference problem needs its own design before the topic can reach its
reference list.

## Scope and non-goals

**Covers:** the reference problems and their fix, the application MVP,
one writing topic through its short form, and the report document.

**Leaves alone:** everything [app-mvp.md](app-mvp.md) lists as a
non-goal (water, clouds, web build, settings beyond speed); the full
report (under 8 pages); any second topic, which this roadmap may add
("Keeping it current").

## Inventory

Each step's items can run in parallel; a step starts when what it needs
is done. "File" is where the item's document goes.

### Step 1: what goes wrong with our references

| # | Item | Kind, file | Settles or builds | Needs | Serves |
|---|---|---|---|---|---|
| 1.1 | Reference sources | Investigation, `proposals/reference-sources-investigation.md` | Which kinds of source `procedural-landscape` will cite and what goes wrong with each today (below) | — | 2.1 |

**1.1 in more detail.** From the seeds (the two shaders and what they
credit: iquilezles.org's "fbm" and "morenoise" articles, nimitz's cloud
method, the Rainforest making-of video on YouTube and Bilibili;
iquilezles.org's article index; the crates the application uses), list
candidate sources by kind: papers with a DOI, books and chapters,
web articles, Shadertoy shaders, videos and talks, software on GitHub,
software elsewhere (crates.io). For each kind: how many the topic is
likely to need, whether `bibtool` adds it today (tried with `bib-add` on
a few examples, in a scratch copy of the `.bib` that is not committed),
whether its text can be read by script or browser for an annotation
(`tex/REFERENCES.md` §1), and what fails. Findings go in the
investigation; each problem also goes in `sally_workflow-issues.md`. The
recommendation names what item 2.1 must design.

### Step 2: a design for those references

| # | Item | Kind, file | Settles or builds | Needs | Serves |
|---|---|---|---|---|---|
| 2.1 | Citing web sources | Proposal, [citing-web-sources.md](citing-web-sources.md) (here, by the owner's decision of 2026-12-13) | From 1.1's recommendation ([reference-sources-investigation.md](reference-sources-investigation.md)) and the owner's decisions of 2026-12-13: an entry for a web page read from the owner's saved PDF of it (today `MANUAL=misc` is refused, and `bibtool`'s check of the `url` fails on iquilezles.org, which answers scripts with 404); a Shadertoy shader (403 to scripts and the browser), from an owner-supplied copy; a talk or its slides as a kind of its own (today only as `MANUAL=inproceedings`); whether and how a video is noted in a footnote; software by its repository, pinned to the release the build uses; what fields each entry has, how they are checked, and what stands in for the abstract of each kind; the smaller fixes 1.1 found (book and chapter records, Eurographics DOIs as `@misc`, the unknown-host message, a documented scratch `BIB=`; `sally_workflow-issues.md` issues 6, 11–15); the matching changes to `tex/REFERENCES.md` and `tex/AGENTS.md` | 1.1 | 3.1, 4.1 |

### Step 3: build the tools and start the work

| # | Item | Kind, file | Settles or builds | Needs | Serves |
|---|---|---|---|---|---|
| 3.1 | `bibtool` for web sources | Code in sally_workflow (a PR there, from a session started here in a sally_workflow worktree), then a sync PR here | 2.1, implemented and synced (`tools/workflow/sync.py --from …`) | 2.1 | 4.1 |
| 3.2 | The application, skeleton | [app-mvp.md](app-mvp.md) accepted; its step 1 | The Rust workspace, window, wgpu passes, egui panel with the speed slider, `check_sources.py`, the `rust` CI job | — (its proposal accepted) | 4.2 |
| 3.3 | Writing scope | Writing proposal, [procedural-landscape-writing.md](procedural-landscape-writing.md) (`tex/WORKFLOW.md` stage 0, `/tex-topic procedural-landscape scope`) | The topic's audience, short-form length, outline and figure plan, from the notes below | — | 4.1 |

**3.3 starts from** the first draft's outline (2026-12-12), a design
write-up (`tex/WORKFLOW.md`, "Kinds of topic") about how the application
was built and the sources it rests on: introduction (the fly-through, the
reference shaders, implicit geometry); rendering by ray marching
(distance functions, sphere tracing, height fields); terrain (noise, fbm,
derivatives, level of detail); forest (tree distance functions, domain
repetition, smooth blending); materials and lighting; atmosphere; camera
and interaction; performance (measured, `tex/STYLE.md` §6); and
**sources**: how each technique traces back to its authors, and what
shader art (Shadertoy, articles, size-coding demos) owes to the papers,
written with the care the owner asked for. Figure placeholders: a frame
of the fly-through, a ray marching a height field, terrain profiles by
octave, the tree layer, frame time by feature.

### Step 4: references in, application working

| # | Item | Kind, file | Settles or builds | Needs | Serves |
|---|---|---|---|---|---|
| 4.1 | References | `tex/shards/procedural-landscape/references.tex` (stage 1, `/tex-topic … refs`) | The annotated reference list: papers, software and the web sources 3.1 made citable | 3.1, 3.3 | 4.2, 5.1 |
| 4.2 | The application, scene and budget | [app-mvp.md](app-mvp.md) steps 2, 3a, 3b | Terrain, flight, forest, lighting; the 30 fps benchmark | 3.2 | 5.1 |

Code written before 4.1 names its sources by link alone; once 4.1 adds
their keys, the next code change names them by key too
([app-mvp.md](app-mvp.md), "Sources in the code").

### Step 5: the long form

| # | Item | Kind, file | Settles or builds | Needs | Serves |
|---|---|---|---|---|---|
| 5.1 | Long form | `tex/shards/procedural-landscape/long.tex` (stage 3) | The thesis-style write-up, with the benchmark's measurements and figure placeholders | 4.1, 4.2 | 6.1 |

### Step 6: the short form and the report

| # | Item | Kind, file | Settles or builds | Needs | Serves |
|---|---|---|---|---|---|
| 6.1 | Short form and report | `tex/shards/procedural-landscape/short.tex` (stage 4); `tex/docs/report/main.tex`, both built by step 4 of item 3.3's proposal, [procedural-landscape-writing.md](procedural-landscape-writing.md) | The conference-length text from the approved long form, aiming at 6–7 pages (owner); the `sigconf` document that assembles it | 5.1 | MVP |
| 6.2 | Close-out | This roadmap, Outcome | The Target table with results; what was left undone | 6.1, 4.2 | — |

## Invariants

- Every `dreamfly.bib` entry is fetched by `bibtool`; none is written by
  hand, and no source is worked around (`tex/REFERENCES.md`).
- No code from the reference shaders, or from any shader whose license we
  do not hold, enters the repository; their code and frames stay out of
  git (`.gitignore`).
- Managed files change only in sally_workflow; dreamfly gets them by
  sync.
- Every problem with sally_workflow met on the way is logged in
  `sally_workflow-issues.md` and named in that step's hand-over.
- The writing comes after the application works: stage 3 (5.1) waits
  for 4.2.

## Steps

Each step ends in at least one PR, and may end in more: one per item,
or one per step where an item has its own proposal (4.2 is
[app-mvp.md](app-mvp.md) steps 2, 3a and 3b, three PRs; 3.1 is a PR in
sally_workflow and a sync PR here). Each PR ends at the owner's gate.
Items of one step may run in parallel, each in its own session and
worktree (Decisions, 2026-12-13).

- [x] **1. What goes wrong with our references** (1.1; PR #4). *Done:* the
  investigation's findings and recommendation, and the log updated.
  *Check:* `ci.py`. *Owner reads:* the findings table and recommendation.
- [x] **2. A design for those references** (2.1; PR #5). *Done:* the proposal
  accepted. *Owner reads:* the proposal,
  [citing-web-sources.md](citing-web-sources.md).
- [x] **3. Tools and start** (3.1, SallySoul/sally_workflow#6–#8 and PR #9 ✓; 3.2, PR #7 ✓; 3.3, PR #6 ✓). *Done:* `bibtool` synced
  with web sources; the application's skeleton merged; the writing
  proposal accepted. *Check:* `ci.py`; `sync.py --check`. *Owner reads:*
  each item's own gate.
- [x] **4. References in, application working** (4.1, PR #14 ✓; 4.2, PRs #8, #10, #13, #12, #15 ✓). *Done:* the
  reference list approved; app-mvp.md's steps 2, 3a and 3b merged and its
  frame-rate goal met. *Owner reads:* the reference list PDF; screenshots
  and the benchmark.
- [x] **5. Long form** (5.1, PR #18). *Done:* approved. *Owner reads:* its PDF.
- [x] **6. Short form, report and close-out** (6.1, PRs #19, #21; 6.2, PR #21). *Done:* the
  short form approved; the report builds; Outcome filled in. *Owner
  reads:* the report PDF.

## Keeping it current

The session that finishes an item ticks it (with its PR number) and, if
the item changed what a later item needs, rewrites that item's entry in
the same PR. When a step is done, the next step's entries are reviewed
against what it learned. The owner expects the work, especially the
frame-budget work of 4.2, to raise rendering techniques for real-time
frame times (reprojection, level of detail, render scale) that may make a
better topic than `procedural-landscape`; when that is clear, a new item
proposes the topic, and the owner decides whether it joins or replaces
`procedural-landscape` in the MVP. Changes after acceptance are recorded
under Changes.

## Outcome

Filled in by item 6.2 (2026-12-14, PR #21). Each result points to where
it was measured or recorded.

| Measure | Target | Result |
|---|---|---|
| The application's goals ([app-mvp.md](app-mvp.md), Goals) | All met | Met on the owner's M1 Max ([app-mvp.md](app-mvp.md), Outcome; Implemented, PRs #7, #8, #10, #13, #12, #15). Frame rate: `cargo run --release -- --bench 60`, windowed, vsync, 120 Hz display: 100.0% of 5,099 present intervals within four refreshes (33.3 ms), PASS; intervals mean 11.77 ms, p99 25.18 ms; scene-pass GPU mean 11.34 ms, p99 20.46 ms (app-mvp.md, Outcome and Step notes, step 3b). Scene built; steering, settings and `Source:` lines met (app-mvp.md, Outcome; the lines name `dreamfly.bib` keys since PR #17). |
| `procedural-landscape`'s reference list, long form and short form | Each approved by the owner | Reference list: reviewed at Step 1's gate, 2026-12-13, PR #14; the owner's answers are the "Step 1 review" rows of [procedural-landscape-writing.md](procedural-landscape-writing.md)'s Decisions, the last "Yes, they stand" (no separate "approve" row was written). Long form: "Approve, accept all", 2026-12-14, PR #18 (that proposal's Decisions). Short form and report: "Approve", 2026-12-14, PRs #19 and #21 (Decisions, here and there). |
| Sources the topic needs that `bibtool` cannot add | None, or each listed with the owner's decision on it | Two stand. Jarzynski and Olano's JCGT hash paper (no DOI; `sally_workflow-issues.md` issue 30): not cited; the text names it as "a JCGT article not yet in our bibliography", wording the owner approved with both forms; no other decision recorded. Bilodeau's GDC 2014 talk, known only as a recording: a video footnote, no entry (owner, 2026-12-13 and 2026-12-14; writing proposal, Decisions). The Rainforest making-of is a video footnote too, by the owner's rule (Q10). Nothing else waits (writing proposal, Step notes, Step 1, "Waiting on a tool"). |
| The report document `tex/docs/report/` | Builds as `sigconf`; `make -C tex check arxiv-smoke` passes | Builds as `\documentclass[sigconf,nonacm]{acmart}` (owner, 2026-12-13 and 2026-12-14): PR #19 (text and document), PR #21 (figures, the gate's fixes and title). `make -C tex check selftest arxiv-smoke` and `make -C tex arxiv-smoke/report` pass at PR #21's head (`ci.py`, posted as `local-ci`). About 6.6 pages of text with five figure placeholders, 8 with references (writing proposal, Step notes, Step 4). |
| sally_workflow problems met on the way | Each logged when met | 49 logged in [sally_workflow-issues.md](../reports/sally_workflow-issues.md). Fixed upstream and synced: 6, 11, 13, 14, 15 (dreamfly #9) and 18 (dreamfly #20). Partly fixed: 12, 16, 19, 20. Resolved here: 49 (PR #21). Open: the other 38 (that file's "Open" section and the issues appended after it). |

**Left undone** (each recorded where it is named):

- The license of the report and of dreamfly's code: still open (Open
  questions, below); not decided here.
- The look issues [app-mvp.md](app-mvp.md) defers to after the MVP: the
  trees' look (crowns without noise, forest edges that are walls of
  full-height trees, rows visible from some angles), and mountain ranges
  12–24 km out, which the far fade erases (app-mvp.md, Outcome and
  Decisions; the long form's §4 and §6).
- The report's figures are placeholders, and how screenshots are made
  reproducible is open (`tex/WORKFLOW-project.md`, Known open items);
  the report has no affiliation, the owner having given none.
- Issue 30: the JCGT hash paper waits on `bibtool`.
- Issue 46: `make arxiv-smoke`, and so `ci.py`'s `tex` job, smoke-tests
  only `example-acm`; the report is checked only by
  `make -C tex arxiv-smoke/report`, run by hand.
- The open sally_workflow issues, above, each with its possible fix in
  [sally_workflow-issues.md](../reports/sally_workflow-issues.md).

## Step notes

- **Step 1 / item 1.1** (2026-12-13, PR #4): findings and recommendation
  in [reference-sources-investigation.md](reference-sources-investigation.md).
  `bib-add` adds papers with a Crossref DOI cleanly; it adds books,
  chapters, Eurographics (DataCite) papers, GitHub repositories and
  talks (as `inproceedings`, from the slides PDF) only with faults; it
  cannot add iquilezles.org articles (even from a saved PDF), Shadertoy
  shaders, videos, crates.io or online chapters without a DOI. Every
  trial ran against a scratch copy,
  `make -C tex bib-add BIB="$PWD/build/refs/scratch.bib" …`, and
  `dreamfly.bib` was not changed; PDFs used are in the gitignored
  `build/refs/pdf/`. Item 2.1's entry was rewritten to these findings
  and the owner's decisions of 2026-12-13. Logged: issue 6 updated,
  issues 11–15.
- **Step 2 / item 2.1** (2026-12-13): proposal written,
  [citing-web-sources.md](citing-web-sources.md), at Proposed with its
  open questions, answered by the owner the same day; accepted by the
  owner, 2026-12-13, which completes step 2 (PR #5). Its home is
  the owner's decision of 2026-12-13 (Decisions). Logged: issue 7
  updated, issue 16.
- **Item 3.3** (2026-12-13, PR #6): writing proposal
  [procedural-landscape-writing.md](procedural-landscape-writing.md), at
  Proposed; the owner answered most of its questions the same day (its
  Decisions), and its sources-section placement and the report's class
  options were answered later the same day (sources paragraphs per
  section, for now; `sigconf`). The item is done when the owner accepts the
  proposal. Logged: issue 5 (met again), issues 17 and 18. The owner
  accepted [app-mvp.md](app-mvp.md) the same day, recorded in that PR. The
  owner accepted the writing proposal after PR #6 merged it at Proposed
  (2026-12-13), which completes item 3.3; recorded in item 3.2's PR.
- **Item 3.2** (2026-12-13, PR #7): [app-mvp.md](app-mvp.md) step 1,
  the application's skeleton: workspace and crate, window, the three
  passes with a placeholder sky, the egui panel, `--screenshot`,
  `tools/check_sources.py` and the `rust` CI job (that proposal's Step
  notes). Step 3 still waits for item 3.1 (the `bibtool` sync). Logged:
  issue 21.
- **Item 3.1** (2026-12-13, SallySoul/sally_workflow#6, #7, #8, then PR
  #9 here): [citing-web-sources.md](citing-web-sources.md) built in
  sally_workflow and synced at `a9952fa`; dreamfly's video footnote and
  iq rules in `tex/STYLE-project.md`; trials G1–G5 hold on a scratch
  copy (G1 from the owner's saved PDF), both styles built (`sigconf`).
  The proposal is Implemented. This completes
  step 3, so item 4.1 can start. Settled for 4.1 by the owner (that
  proposal's Decisions): wgpu cited at `v30.0.2` as `{gfx-rs
  contributors}`; iq as `Quilez, Iñigo` everywhere. Logged: issues 22–25;
  6, 11, 13–15 fixed, 12, 16, 19, 20 partly fixed.
- **Step 4** (ticked 2026-12-14, PR #17): item 4.1, the reference list,
  merged in PR #14; item 4.2, app-mvp.md's steps 2, 3a and 3b, in PRs #8,
  #10, #13, #12 and #15 (app-mvp.md is Implemented). Ticked in the PR
  that readies the code for step 5: every `Source:` line names its
  `dreamfly.bib` key where it has one (30 of 34; `check_sources.py` now
  fails a link alone that has an entry), the two comments that claimed
  more than their sources and Bilodeau's lines fixed, and `--bench`
  reports the time it recorded and no longer passes a cut-short run
  (app-mvp.md, Step notes, "After Implemented").

- **Step 6 / items 6.1 and 6.2** (2026-12-14, PRs #19 and #21): the
  short form and the report document (#19); its figures after the
  issue-18 sync (#20), the review's fixes, the owner's answers at the
  gate and the title (#21); the owner approved the report ("Approve";
  Decisions). Item 6.2 filled in the Outcome above and set this roadmap
  and [procedural-landscape-writing.md](procedural-landscape-writing.md)
  to Implemented, in PR #21. Logged: issues 46–49 (49 resolved here).

## Open questions

- [x] **Where item 2.1's proposal lives:** in sally_workflow (which owns
  `bibtool` and the guides, but has no `design_docs/` of its own) or
  here, with the code change made there. Decided by the owner,
  2026-12-13 (Decisions): here.
- [x] **Short-form length** of the MVP report (the final report is under
  8 pages); asked at item 3.3. Decided by the owner, 2026-12-13
  (Decisions): 6–7 pages.
- [ ] **License** of the report and of dreamfly's code.

## Changes

<!-- Dated one-line records of changes after acceptance. -->

- 2026-12-13 (owner): a step may end in more than one PR; items of a
  step run in parallel sessions; item 3.1 runs from here in a
  sally_workflow worktree.
- 2026-12-13 (item 1.1, PR #4; owner): item 2.1's entry rewritten from
  1.1's findings; the owner's decisions on primary sources (a web page
  from a saved PDF), talks and videos, and software by repository added
  to Decisions.
- 2026-12-13 (owner): item 2.1's proposal lives here (Decisions); its
  entry points to [citing-web-sources.md](citing-web-sources.md).
- 2026-12-13 (owner, item 3.3): the short form aims at 6–7 pages; item
  3.3's proposal builds `tex/docs/report/main.tex` (item 6.1's entry).
- 2026-12-13 (owner, item 3.3): the report uses `sigconf`, superseding
  `acmtog` (Decisions); Target table and item 6.1 updated.
- 2026-12-13 (owner, app-mvp step 2's review): app-mvp.md's step 3 is
  split into 3a and 3b (its Decisions); item 4.2 and step 4 now name
  steps 2, 3a and 3b, three PRs.
