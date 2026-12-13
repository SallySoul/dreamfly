# Plan: <what is changed or sequenced>

<!-- This template is managed by sally_workflow
(https://github.com/SallySoul/sally_workflow): do not edit it here; change
it there and run tools/workflow/sync.py. Delete this comment in a copy. -->

<!-- Template for a plan: a proposal that designs nothing new but orders
work over things that exist or are already designed. Two uses so far: a
pass over existing artifacts
(a refactoring, editing or migration pass, a rename),
and a roadmap that sequences other proposals. Copy to
design_docs/proposals/<name>.md. Delete these comments and the sections
marked for the other use. -->

- **Status:** Draft | Proposed | Accepted | On Hold | Implemented | Superseded by [link]
  <!-- one line: the lifecycle value and a date; progress goes in Steps.
  A roadmap is Accepted once the owner agrees to the plan and stays
  Accepted while work is in flight; work is not started from a Draft -->
- **Kind:** Plan (pass | roadmap)
- **Author(s):** Russell Bentley (owner); first draft by Claude
- **Created:** YYYY-MM-DD
- **Last updated:** YYYY-MM-DD
- **Related:** the documents and artifacts the plan covers; the original
  request (a file in `prompts/`, or "interview, YYYY-MM-DD")

## Decisions

<!-- Everything the owner has decided, in one place. Add a row when an
open question is decided or the scope changes after acceptance; never add
a row the owner did not decide. -->

| Date | Decision | Where it applies |
|---|---|---|

## Summary

Two or three sentences: what is changed or sequenced, and why now.

## Target

<!-- The result, stated so that it can be measured when the work is done,
with today's value beside it:
"no module outside the core uses the old API (today 14 uses)", "every milestone maps to a step".
A plan with no target cannot fail, so it cannot be reviewed. If the
owner has not set one, ask; do not start steps without it. -->

| Measure | Today | Target | How it is measured |
|---|---|---|---|

## Context

What exists today and the main alternative to this plan, in a sentence.

## Scope and non-goals

What the plan covers; what it leaves alone.

## Inventory

<!-- A pass: one row per thing changed, with where it is and what happens
to it; this is what the owner reviews most closely. A roadmap: the items,
by step, each with what it settles or builds, what it needs and what it
serves. -->

| # | Item | Where | What happens | Why |
|---|---|---|---|---|

## Invariants

Rules every step keeps.

<!-- Check them against the Target before the plan is proposed. If the
invariants together make the target unreachable (for example
"change no public API" with "remove the old interface"),
list the conflict under Open questions with options; the owner chooses
which gives way. -->

## Pilot

<!-- A pass over several like things: the first step does one of them end
to end. Its result is compared with the Target, and the owner decides
whether the remaining steps run as planned, are merged, or change. Delete
for a roadmap. -->

## Steps

<!-- One PR each. For every step: what done means, the command that
decides it where one exists, and what the owner reads at its gate (a
rendered document, figure or table rather than a diff, where there is
one). Merge steps
that a command alone decides, so each gate is one the owner has time to
read. The step's own PR ticks it and adds its PR number. -->

- [ ] **1. ...** *Done:* ... *Check:* `...` *Owner reads:* ...

## Keeping it current

<!-- A roadmap: who updates it and when. Delete for a pass. -->

## Outcome

<!-- Filled in by the last step: the Target table with a "Result" column,
and what was left undone. A roadmap fills it in per milestone. -->

## Step notes

<!-- What a step found that a later reader needs and the diff does not
show: works left out and why, failed fetches, values checked by hand and
against what, claims not verified, a check that could not run here and
why, a place where the plan turned out wrong, known leftovers. One dated entry per step, added in that step's
PR; a few lines each. This replaces long PR descriptions
(workflow/AGENTS.md, "Pull requests"). -->

## Open questions

- [ ] ...

## Changes

<!-- Dated one-line records of changes to the plan after acceptance. -->
