# Title

<!-- This template is managed by sally_workflow
(https://github.com/SallySoul/sally_workflow): do not edit it here; change
it there and run tools/workflow/sync.py. Delete this comment in a copy. -->

<!-- Template for a proposal that designs and builds something. For an
investigation (a question answered with a recommendation) use
_investigation-template.md; for a plan over work that already exists (a
roadmap,
a refactoring, editing or migration pass)
use _plan-template.md; for a tex/ topic, _writing-template.md or
_related-work-template.md. Delete these comments. -->

- **Status:** Draft | Proposed | Accepted | On Hold | Implemented | Superseded by [link]
  <!-- one line: the lifecycle value and a date; progress goes in
  Implementation steps -->
- **Author(s):** Russell Bentley (owner); first draft by Claude
- **Created:** YYYY-MM-DD
- **Last updated:** YYYY-MM-DD
- **Related:** links to ADRs, proposals, components; the original
  request (a file in `prompts/`, or "interview, YYYY-MM-DD")

## Decisions

<!-- Everything the owner has decided, in one place, so a later session
need not search the document. Add a row when an open question is decided;
never add a row the owner did not decide. -->

| Date | Decision | Where it applies |
|---|---|---|

## Summary

Two or three sentences: what this is and why it matters.

## Context and motivation

What problem are we solving? What constraints apply
(target GPUs and backends (Metal, Vulkan), frame budget, WGSL limits, precision far from the origin, dependencies)?
What exists today?

## Goals

<!-- At least one goal is an outcome someone can measure or run when the
work is done
("a 1080p frame renders in under 16 ms on the owner's laptop", "the camera flies 100 km without visible jitter"),
not a description of the work. -->

- ...

## Non-goals

- Things explicitly out of scope, so nobody (human or agent) drifts into them.

## Design

The proposal itself. Data structures, algorithms, invariants, interfaces.
Prefer small code sketches over prose where they're clearer.

### Invariants

Properties that must always hold. These are the things an agent must not break.

<!-- Check each invariant against the goals: if together they rule the
goal out, say so under Open questions rather than leave a step to find
out. -->

## Alternatives considered

| Option | Pros | Cons | Why not chosen |
|--------|------|------|----------------|

## Performance and scaling considerations

Frame time and its parts (GPU time per pass, march steps per pixel, CPU time per frame), memory and bandwidth; what changes with resolution, view distance and scene detail.

## Validation

How will we know it works?
Tests, reference renders compared by image, frame-time measurements, a CPU reference of a shader function.
Give the commands and the tolerances: `/implement-proposal` runs them at
each step's gate.

## Implementation steps

<!-- One PR each. For every step: what done means, the command that
decides it where one exists, and what the owner reads at its gate (a
figure, a results table, the rendered docs, rather than only a diff).
Merge steps that a command alone decides. The step's own PR ticks it and adds
its PR number. -->

- [ ] **1. ...** *Done:* ... *Check:* `...` *Owner reads:* ...

## Outcome

<!-- Filled in by the last step: each measurable goal against what was
measured, and what was left undone. -->

## Step notes

<!-- What a step found that a later reader needs and the diff does not
show: works left out and why, failed fetches, values checked by hand and
against what, claims not verified, a check that could not run here and
why, a place where the plan turned out wrong, known leftovers. One dated entry per step, added in that step's
PR; a few lines each. This replaces long PR descriptions
(workflow/AGENTS.md, "Pull requests"). -->

## Open questions

- [ ] ...
