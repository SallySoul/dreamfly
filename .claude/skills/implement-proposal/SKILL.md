---
name: implement-proposal
description: Coordinate the implementation of an accepted design proposal one step at a time, starting a separate session (its own worktree and PR) for each implementation step and starting the next only after the owner says the previous PR is merged. Use when the owner asks to implement, coordinate or roll out an accepted proposal step by step.
argument-hint: <design_docs/proposals/<name>.md>
disable-model-invocation: true
---

<!-- Managed by sally_workflow (https://github.com/SallySoul/sally_workflow): do not edit it here; change it there and run tools/workflow/sync.py. -->
# /implement-proposal

Coordinates the implementation of the accepted proposal named in the
argument. **This session is the coordinator: it writes no code.** Each
implementation step runs in its own session, and only one runs at a time.

## 1. Read and plan

Read the proposal, `design_docs/README.md` and the ADRs the proposal cites.
If the proposal's status is not Accepted, stop and tell the owner.

List the implementation steps back to the owner. For each step, say:

- what "done" means (behaviour, tests, docs), and that it can be one PR;
- **the check that decides it**: a command that passes or fails
  (`python3 tools/workflow/ci.py`, a named test,
  a reference render within a stated image difference, a frame-time budget, a build, a lint)
  wherever one exists. A step with no such check is decided by the
  owner's reading; say so;
- **what the owner reads** at its gate: the rendered artifact
  (a PDF and its build command, a screenshot or video of the app, a frame-time table),
  not only the diff.

Suggest splitting or merging steps where that would make better PRs. In
particular, merge consecutive steps that are decided by a command alone
and need no reading from the owner, so that each remaining gate is one the
owner has time to read. **Wait for the owner's OK** before starting
anything.

**Where progress is recorded.** A proposal written from the current
templates has a ticked "Implementation steps" list, a Decisions table and
Step notes.
Follow the convention the proposal already uses; do not convert it unless
the owner asks. Below, "tick the step" and "Decisions table" mean
whichever the proposal has.

## 2. Run one step

Start one new session for the next step:

- fresh context, in its own worktree branched from an up-to-date `main`;
  never a session or worktree left over from another task;
- a brief that covers only this step: the files and area it touches, the
  proposal sections it implements, the proposal's Decisions table, the
  check that decides the step, and what done looks like;
- the brief tells it to follow `AGENTS.md`, `workflow/AGENTS.md` and the
  component `AGENTS.md` and `DESIGN.md` files, to tick the step in the
  proposal's Implementation steps with its PR number in the same PR (a
  second commit once the number is known; the Status line stays one
  line), and to update `design_docs/architecture.md` and
  `design_docs/README.md` when the step changes what they say;
- the brief says: the owner authorizes this session to commit, push and
  open a PR to `main` for this step, to run
  `python3 tools/workflow/ci.py --status` on the pushed commit, and to
  write a description of two or three lines ending with the summary line
  of `python3 tools/workflow/ci.py` (workflow/AGENTS.md, "Pull requests"). What the
  owner must read goes in its final report to you; what a later reader
  needs goes in the proposal's Step notes. Its report lists, one per
  line, each thing it asserts about its own work ("no label removed",
  "every result cited"), and each check that could not run on its
  machine, with why. It must not merge. If the step shows the proposal is
  wrong or incomplete, it stops and reports instead of changing the
  design.

## 3. Check, then stop

When the step session reports back, its report is a claim, not a result.

1. **Run the deciding check yourself**, in the step's worktree, after
   confirming the tree is clean and `HEAD` is the PR's head commit
   (`gh pr view <n> --json headRefOid`): `python3 tools/workflow/ci.py` and the
   step's own check. Do not take the `local-ci` commit status as the
   result; the step session posted it. If a check fails, send the step
   session the output; do not hand over.
2. **Get an independent read.** Start a subagent with a fresh context.
   Give it the PR's diff, the proposal sections the step implements, and
   the list of the step's assertions about itself, copied out of its
   report and Step notes ("no label removed", "every result cited", "no
   claim dropped"); give it neither your brief nor the rest of the
   report. Ask it what the diff does that the proposal does not say, what
   the proposal asks that the diff lacks, whether any invariant of the
   area touched (the `AGENTS.md` of each component touched) is broken,
   and to verify a sample of the assertions against the diff and the
   sources. For writing, the sample includes claims about other works,
   checked against the topic's annotations. For code with numbers in it,
   the sample includes one tolerance or expected value traced to where
   the proposal or a reference gives it.
3. Tell the owner, in this session and in full, everything they need to
   read; do not send them to the PR for it. That is: what the check and
   the independent read found, **what the owner should read and where it
   is** (path of the rendered artifact and the command that builds it),
   what was checked only by machine, and what could not run on this
   machine. Then **stop**.

## 4. Next step only after the merge

Do not start the next step until the owner says the PR is merged. Then
confirm the merge with `gh pr view`. If the owner decided anything while
reviewing, check that it is in the proposal's Decisions table (dated,
"owner"); if not, the next step's PR adds it, or after the last step a
small PR of its own, which you propose to the owner. Go back to step 2
with the next step, starting from the new `main`.

When the last step is merged, check that the proposal's Status line and the
`design_docs/README.md` entry say Implemented, and that the proposal's
Outcome section compares the result with the measurable goal it set. If
they don't, say so.

## Rules

- Never merge a PR, and never poll for merges or CI. The owner merges and
  tells you.
- Never start two step sessions at once.
- Never edit an accepted ADR's decision, break an invariant listed in a
  component `AGENTS.md`, or mark the proposal's open questions as
  decided. If the work needs any of these, stop and ask.
- If a step session is blocked or asks a question, answer it from the
  proposal if that settles it. Otherwise, ask the owner.
- If a step shows the proposal's goal cannot be met under its invariants
  (an editing step that cannot shorten, a new path that cannot match the reference),
  stop and tell the owner before running further steps.
- A step whose check needs a machine this one is not
  (another GPU, another operating system)
  is handed to the owner with the command to run; it is not reported as
  passed.
