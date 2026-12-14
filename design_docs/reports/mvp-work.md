# The MVP work so far: what the coordinator saw

- **Date:** 2026-12-13
- **Author:** Claude (the coordinator session of `/implement-proposal
  design_docs/proposals/mvp-roadmap.md`), for the owner
- **Covers:** roadmap steps 1–4, dreamfly PRs #3–#15 and
  SallySoul/sally_workflow#6–#8
- **Related:** [sally_workflow-issues.md](sally_workflow-issues.md) (the
  itemised log, issues 1–41), [mvp-roadmap.md](../proposals/mvp-roadmap.md)

This report records observations; it decides nothing. The itemised workflow
problems are in the issues log, and this report cites them by number rather
than repeating them.

## Where things stand

- **Done:**
  - roadmap steps 1–3: the investigation (#4), the design (#5), `bibtool`
    for web sources (sally_workflow#6–#8, synced by #9), the app skeleton
    (#7) and the writing scope (#6);
  - items 4.1 (the reference list, #14) and 4.2 (app-mvp steps 2, 3a and 3b:
    #8, #10, #13, #12, #15).
- **Roadmap step 4 is not yet ticked,** though both of its items are merged.
  The next session should tick it.
- **app-mvp is Implemented.** The terrain, flight, forest, soft shadows, sky
  and fog pass the owner's windowed `--bench 60` at 60 Hz: 100% of intervals
  within two refreshes, GPU p99 20.6 ms of the 33.3 ms budget.
- **The reference list has 30 entries.** Only the JCGT hash paper waits, on a
  `bibtool` gap (issue 30). Bilodeau's talk is a footnote.
- **Next:** item 5.1, the long form.

## What the independent reads caught

Every step's PR was checked by a fresh subagent given the diff, the
proposal's text and the step's own claims, but not my brief. Each read
found something the step session had not reported:

| PR | What it found |
|---|---|
| sally_workflow#8 | The usage text said `EDITOR=`; the Makefile reads `EDITORS=`, so editors would have been dropped silently |
| #8 (terrain) | The precision-bug figures in Step notes were wrong. "Overshoot caught" held only for rays landing below the surface. Fog did not hide the view-distance cut-off from high poses |
| #9 (sync) | The proposal was marked Implemented while its main trial (G1, the fbm page) had not run |
| #10 (bench) | Step 3a was ticked at 80% of the budget. The tunnelling threshold was set after seeing the results. Headless output printed PASS/FAIL for a cost that is not a frame interval |
| #13 (lattice) | "The sum never repeats" was wrong: the octave rotation is rational, so the terrain repeats (every 3×10⁶ km, harmlessly) |
| #12 (cone) | 3a was ticked before the owner's windowed check. One Decisions row recorded my answer as the owner's |
| #14 (refs) | Candidates the proposal named were neither kept nor dropped. Two annotations reached past their abstracts. A count was off by one |
| #15 (forest) | Terrain shadows reached only tens to hundreds of metres, so the ridge pose was 60% too bright. The cuts table had compared short marches only with each other |

**Two patterns.** First, step sessions were reliable about what they
measured but overstated status: ticks, Implemented and "done" ran ahead of
the step's own Check four times. Second, the most valuable finds came from
the reviewer building its own reference: a 400-step shadow march, a mutated
corner order, a float64 port of the terrain. Re-reading the session's
numbers found much less. A review brief should ask for one independent
reference measurement wherever the step has numbers.

## The coordinator model in practice

- **One PR per step was wrong from the start** (issue 8). Steps took 1–5
  PRs: 3.1 took four, 3a took three (#10, #13, #12), and 4.2 grew a split
  (3a/3b) the owner approved mid-step.
- **Parallel sessions paid off** (issue 9): the forest and the reference
  list ran side by side without conflict, because the brief named disjoint
  files.
- **The cost of parallel sessions was the GPU** (issue 28). Sessions that
  shared the GPU had load averages of 15–36, and absolute timings drifted by
  tens of percent. Paired, alternating A/B runs inside one session gave
  stable ratios; they are the measurement to trust and to brief for.
- **Session topology broke silently twice:**
  - The 3a session started three investigation sessions of its own (issue
    26). I could not see or brief them, and the owner ended up talking to
    one directly.
  - Those sessions' reports went to their parent, not to me, so the work
    stalled until the owner asked "What are we waiting on?".
  - Fix: every brief now says "message the coordinator directly" and "don't
    start sessions of your own". sally_workflow's `/implement-proposal`
    should say both.
- **Permissions routed through the wrong person.** A force-push for a
  rebase was refused because I approved it, not the owner; the owner then
  approved it in the child session. Briefs should say up front that a
  force-push needs the owner's word in that session, or should push a new
  branch instead.
- **Isolation limits the coordinator.** My session could not run git in
  other worktrees, so I checked sally_workflow PRs in a scratch clone, and
  could not read the sessions' "shared notes folder". Reports must come as
  message text.
- **Gates that need the owner's machine worked well:**
  - The owner ran `--bench 60` in the app's terminal, and I read the output
    and the CSV it wrote.
  - The CSV exposed a truncated run: 1,066 frames, labelled "60 s". The
    bench still reports the requested time, not the recorded one, and
    passes a cut-short run. That is unfixed.

## The owner's gates

- **Quoting the owner verbatim is the rule that mattered most.**
  - Early on I hardened questions and "maybe"s into decisions (videos,
    saved PDFs). The owner caught it.
  - Later, the "recommendation, then the owner's yes" pattern worked: each
    Decisions row quotes the short reply and names the recommendation it
    answers.
- **Asking one question per hand-over kept answers clear.** When several
  questions went at once, the owner answered the ones they cared about.
  Unanswered ones (iq's lower-case titles, two page years, `nonacm`) should
  be carried forward rather than read as decided.
- **Proposals were merged at Proposed twice** (issue 21), and the acceptance
  was recorded in the next PR. The workflow has no check for it.
- **Owner decisions that changed the plan mid-step:**
  - relaxing the no-mesh invariant;
  - splitting step 3;
  - choosing the lattice and the cone over reprojection;
  - letting sessions save PDFs of pages that serve scripts;
  - citing only the software the report discusses.

  Each landed in Decisions and Changes. The proposals carried them, but
  app-mvp grew to 1,300 lines, which makes its Step notes hard to read
  forward from.

## Engineering observations

- **Investigations with measured prototypes were the best decision tool**
  (issue 27, which has no template). Three were built against one
  baseline:

  | Approach | Scene time | Outcome |
  |---|---|---|
  | Lattice texture | 0.47× | adopted |
  | Cone pre-pass | 0.66× | adopted |
  | Reprojection | 0.77× | parked |
  | CPU mesh (the owner's idea) | 0.72× | measured, not adopted |

  Most "obvious" levers measured as no gain: fewer octaves with a bound,
  shared hashes, a shorter `FAR`. The estimate that octaves dominate was
  right, but the bound was too loose at flight altitude. Hashing was half
  the cost, not a quarter.
- **Headless and windowed timings diverge.** On an Apple GPU with vsync,
  light frames let the GPU clock down. The terrain alone measured 7 ms
  headless and about 20 ms windowed, while the full scene, about 13 ms of
  work, stays clocked up. The budget is the windowed run; headless is a
  cost proxy.
- **Vsync quantisation matters to the pass rule.** "Under 33.3 ms" counted
  exact two-refresh frames as misses; the rule is now "≤ 2 refreshes at
  60 Hz".
- **Tests that build a reference are the ones that caught bugs:** CPU
  against shader in a compute pass, the march against a fine march, shadows
  against a 20 km march, tree layout by brute force. The empirical step
  bounds (`TREE_STEP` 0.8, the 0.35 slope factor) are documented as
  measured, not proven.

## bibtool and the citing workflow on real sources

- **The new kinds held up:** web pages, Shadertoy through `NOTES=`, talks,
  pinned software and Eurographics conversion added 30 real entries.
  Trials G1–G5 matched their assertions.
- **The gaps found (issues 29–41) cluster in three places:**
  - **Correction (38).** A manual entry cannot be fixed or removed. Twice,
    dropping entries meant resetting `dreamfly.bib` to `main` and re-adding
    every kept entry, which works only before merge.
  - **Sources that refuse scripts:** Springer (29), SlideShare (40), and
    iquilezles.org and Shadertoy by the owner's rule. The owner saving PDFs
    worked (13 so far), and dreamfly now lets sessions save pages that
    serve scripts (`tex/WORKFLOW-project.md`). sally_workflow should offer
    this (32).
  - **Metadata edge cases:** no DOI (30), no release tag (31), several years
    (41), handles (34), organisation keys (33), Archive timeouts (39), 429s
    (37).
- **"Annotate from the source" was kept to.** The reviewer re-read seven
  annotations against their sources and found two over-reaches, both since
  fixed. It is the rule worth keeping strictest.

## Open items for the next session

- **Roadmap step 4:** tick it (4.1 and 4.2 are merged).
- **dreamfly#11 (reprojection) is still open.** The owner chose to park it;
  convert it to a proposal-only PR at On Hold, or close it with a pointer.
- **The `--bench` summary.** It reports the requested seconds, and passes a
  run that ends early.
- **Code `Source:` lines:**
  - Name the 30 sources by key (roadmap, "Sources in the code").
  - Two comments claim more than their sources (`lod_octaves` and the sun
    disc).
  - Bilodeau's lines should become the footnote's wording.
- **Owner questions still open:**
  - iq's lower-case titles;
  - the years of `quilez2026distance` and `quilez2023domain`;
  - `nonacm`;
  - figure questions Q4 and Q7;
  - Q9b (`check --cargo-lock`);
  - the license.
- **Known look issues deferred past the MVP:** tree crowns without noise,
  forest edges that are walls, visible rows, the far fade erasing 12–24 km,
  and darker scenes at the 20° sun.
- **sally_workflow:**
  - Issues 22–41 are open there.
  - The coordinator-level ones (8, 9, 21, 24, 26, 27, 28) change
    `/implement-proposal` and the templates, not `bibtool`. They are worth
    one design pass together.
