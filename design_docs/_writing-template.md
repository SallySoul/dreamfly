# Writing up <subject>

<!-- This template is managed by sally_workflow
(https://github.com/SallySoul/sally_workflow): do not edit it here; change
it there and run tools/workflow/sync.py. Delete this comment in a copy. -->

<!-- Template for a tex/ writing topic (tex/WORKFLOW.md, stage 0). Copy to
design_docs/proposals/<topic>-writing.md (links below are written for that
folder). Delete these comments and any
section marked optional that does not apply. -->

- **Status:** Draft <!-- one line: the lifecycle value and a date; progress goes in Implementation steps -->
- **Author(s):** Russell Bentley (owner); first draft by Claude
- **Created:** YYYY-MM-DD
- **Last updated:** YYYY-MM-DD
- **Related:** the design docs being written up;
  [tex/WORKFLOW.md](../../tex/WORKFLOW.md), [tex/AGENTS.md](../../tex/AGENTS.md),
  [tex/STYLE.md](../../tex/STYLE.md), [tex/REFERENCES.md](../../tex/REFERENCES.md);
  original request: [prompts/<file>.md](../../prompts/)

## Decisions

<!-- Everything the owner has decided, in one place, so a later session
need not search the document. Add a row when an open question is decided
or a gate is passed; never add a row the owner did not decide. -->

| Date | Decision | Where it applies |
|---|---|---|

## Summary

Two or three sentences: the topic `<topic>`, what it covers, for whom, and
which existing topics it relates to.

## Context and motivation

What exists today (design docs, code, other topics) and why this writing
is needed.

**Owner constraints** (answers to the scoping questions, YYYY-MM-DD):

- **Topic name.** New topic `<topic>`, or rename of ...
- **Audience.** Who reads it; what may be assumed.
- **Literature breadth.** In scope; excluded.
- **Short form.** Target length.
- **Relation to other topics.** What is `\shardref`ed; whether a
  redundancy pass (§6) moves definitions here.
- **Code.** None, or what is built between the reference list and the
  long form.

## Goals

- `tex/shards/<topic>/references.tex`: an annotated reference list.
- `tex/shards/<topic>/long.tex`: the long form, with figure placeholders.
- `tex/shards/<topic>/short.tex`: the short form, about <length>.

## Non-goals

- Code, unless listed under Owner constraints. An inconsistency found
  between writing and code is reported, not fixed here; a `bibtool`
  change becomes its own step.
- Real figures or figure tooling (placeholders only).
- Performance claims without measurements.

## Design

### 1. Topic layout

Directory `tex/shards/<topic>/`; files `references.tex`, `long.tex`,
`short.tex`, each starting with `\shardtopic{<topic>}`. Labels
`<topic>:<kind>:<name>` in the long form and reference list,
`<topic>:short:<kind>:<name>` in the short form. What else changes (a
rename touches directories, labels, `\shardref`s and docs: list them).

### 2. Terms to cover (optional)

<!-- For a topic that writes up existing work or text: every term it uses
without defining, read line by line. The long form's minimum content. -->

| Term | Where it is used | Covered in §4 by |
|---|---|---|

### 3. Reference list

Grouped under the long form's headings; each entry says what the work is
(from its abstract, never beyond it) and why this topic cites it
(`tex/REFERENCES.md`).

**Reuse these keys** (already in `tex/bib/dreamfly.bib`): ...

**Seed sources** (from the owner; not a limit): ...

**Candidates** (provisional; kept or dropped in step 1): ...

### 4. Long form

Planned subsections, in order, with what each states and the sources it
needs. Then the **figure placeholders**: each with the caption and label
the real figure will have, in the shared vocabulary (`tex/WORKFLOW.md`).

### 5. Short form

What it keeps from the approved long form; target length. Its figures,
if any, each with caption and label (`<topic>:short:fig:…`); they are
floats in `short.tex`, except a teaser (`<topic>:short:fig:teaser`), which
is in the document's `main.tex` (`tex/AGENTS.md`, "Topic files"). Stands alone: no `\shardref` to its own long form.

### 6. Redundancy pass (optional)

Sites in other topics whose definitions become `\shardref`s to this topic,
long→long and short→short. No claim changes.

### Invariants

- Every `tex/bib/dreamfly.bib` entry is fetched by `bibtool`; none is written by hand.
- No sentence describes another work beyond what was read from it.
- Every result in the long form cites where it is proved.
- The short form is written only from the approved long form.
- Every shard file passes `check-shard`; `make -C tex check selftest
  arxiv-smoke` stays green.

## Alternatives considered

| Option | Pros | Cons | Why not chosen |
|---|---|---|---|

## Validation

- Each step: `check-shard` on its files; `make -C tex check selftest
  arxiv-smoke`; the STYLE.md cutting pass.
- Step 1: every annotation traceable to its abstract or description;
  failed fetches listed under Step notes.
- Step 3: the §2 checklist in the hand-over; every result cited.
- Step 5: the diff touches only definitions; the owner reviews it.

## Implementation steps

Each step is one PR and ends at an owner gate (`tex/WORKFLOW.md`,
"Gates"): the owner reads the rendered PDF, and the approval is recorded
under Decisions. The step's own PR ticks it and adds its PR number.
Numbers follow the workflow's stages; a design write-up has no stage 6.

- [ ] **Step 1: Reference list.** §3; add the topic to `architecture.md`
  ("Writing"). **Owner review.**
- [ ] **Step 2: Code** (optional; delete if none). **Review.**
- [ ] **Step 3: Long form.** §4, citing only approved keys; independent
  read before hand-over. **Owner review.**
- [ ] **Step 4: Short form.** §5, from the approved long form;
  independent read. **Owner review.**
- [ ] **Step 5: Redundancy pass** (optional). §6. **Owner reviews the
  diff.**
- [ ] **Step 7: Hand-over.** Status Implemented; update the index.

## Step notes

<!-- What a step found that a later reader needs and the diff does not
show: works left out and why, failed fetches, values checked by hand and
against what, claims not verified, a place where the plan turned out
wrong, known leftovers. One dated entry per step, added in that step's
PR; a few lines each. This replaces long PR descriptions
(workflow/AGENTS.md, "Pull requests"). -->

## Open questions

- [ ] ...
