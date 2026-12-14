# Related work: <subject>

<!-- This template is managed by sally_workflow
(https://github.com/SallySoul/sally_workflow): do not edit it here; change
it there and run tools/workflow/sync.py. Delete this comment in a copy. -->

<!-- Template for a related-work tex/ topic (tex/WORKFLOW.md, stage 0).
A related-work topic gathers what the literature and existing software do
on a subject and what of it is relevant to dreamfly; a topic that writes up
our own design uses _writing-template.md instead. Copy to
design_docs/proposals/<topic>-writing.md (links below are written for that
folder). Fill every section; leave a question the owner has not answered
under Open questions, never decide it. Delete these comments and any
section marked optional that does not apply. -->

- **Status:** Draft <!-- one line: the lifecycle value and a date; progress goes in Implementation steps -->
- **Kind:** Related work
- **Author(s):** Russell Bentley (owner); first draft by Claude
- **Created:** YYYY-MM-DD
- **Last updated:** YYYY-MM-DD
- **Related:** [architecture.md](../architecture.md), the proposals the
  search may inform;
  [tex/WORKFLOW.md](../../tex/WORKFLOW.md), [tex/AGENTS.md](../../tex/AGENTS.md),
  [tex/STYLE.md](../../tex/STYLE.md), [tex/REFERENCES.md](../../tex/REFERENCES.md);
  original request: [prompts/<file>.md](../../prompts/) or the
  `/tex-topic` line, quoted

## Decisions

<!-- Everything the owner has decided, in one place, so a later session
need not search the document. Add a row when an open question is decided
or a gate is passed; never add a row the owner did not decide. -->

| Date | Decision | Where it applies |
|---|---|---|

## Summary

Two or three sentences: the topic `<topic>`, the subject searched, and
which parts of dreamfly
(a render pass, a technique, later work)
it may inform.

## Context and motivation

What dreamfly does or plans on this subject (`architecture.md`, the
proposals, the background reports), what is already known from other
topics or reports, and the questions the search should answer. A
related-work topic states no result of ours: nothing here compares the
literature with our own results or claims.

**Owner constraints** (answers to the scoping questions, YYYY-MM-DD):

- **Topic name.** New topic `<topic>`, or rename of ...
- **Audience.** Default: readers of a conference paper in the field
  for the short form; later agent sessions for the findings report.
- **Short form.** Target length (e.g. half a column of `acmart`).
- **Relation to other topics.** Topics whose keys or text overlap; what
  is `\shardref`ed; whether a redundancy pass (§6) applies.

**Search setup** (from the owner; YYYY-MM-DD):

- **Seeds.** Starting papers (DOI or key), authors and groups.
- **Method.** Citation chasing: backward (each seed's references, from
  Crossref's `reference` field) and forward (works citing it), and how
  many levels; any keyword searches.
- **In scope.** Date range, fields, kinds of work (papers, software,
  theses).
- **Out of scope.** What is excluded, and why.
- **Stopping criterion.** When the search ends (a number of works, a
  chasing depth, no new technique in the last N works), or "open": then
  it is listed under Open questions, not decided here.

## Goals

- `tex/shards/<topic>/references.tex`: an annotated reference list of
  papers and software.
- `tex/shards/<topic>/long.tex`: a survey by technique, with what each
  technique might mean for dreamfly.
- `tex/shards/<topic>/short.tex`: a related-work section for an ACM
  conference paper, about <length>; it seeds a publication later and is
  not final text.
- `design_docs/reports/<topic>.md`: a findings report for later agent
  sessions.

## Non-goals

- Code. A related-work topic has no code stage. A `bibtool` change it
  needs becomes its own task (§3).
- Comparisons with dreamfly's own results or claims (see Context).
- Real figures or figure tooling (placeholders only).
- Final paper text.

## Design

### 1. Topic layout

Directory `tex/shards/<topic>/`; files `references.tex`, `long.tex`,
`short.tex`, each starting with `\shardtopic{<topic>}`. Labels
`<topic>:<kind>:<name>` in the long form and reference list,
`<topic>:short:<kind>:<name>` in the short form. The findings report is
`design_docs/reports/<topic>.md`. What else changes (a rename touches
directories, labels, `\shardref`s and docs: list them).

### 2. Search plan

How the search setup above is carried out in step 1:

- **Seeds resolved:** each seed with its DOI (or GitHub URL) and, if it
  is already in `tex/bib/dreamfly.bib`, its key.
- **Chasing:** which seeds are chased in which direction, to what depth
  (`tex/REFERENCES.md` §3 names the sources).
- **Selection:** a work is kept when its abstract shows it fits the
  scope above; prefer the version of record (a DOI).
- **Software:** repositories that implement a technique in scope are
  wanted too; ones on GitHub or an allowed GitLab host go in with
  `bib-add URL=…`.
- **Search log:** step 1 records under Step notes the seeds, which works were
  chased in which direction, and what was dropped and why.

### 3. Reference list

Grouped under the long form's technique headings; each entry says what
the work is (from its abstract or the repository's description, never
beyond it) and why this topic cites it (`tex/REFERENCES.md`).

**Reuse these keys** (already in `tex/bib/dreamfly.bib`; topics overlap, so check
with `grep` before adding): ...

**Seed sources** (from the owner; not a limit): ...

**Candidates** (provisional; kept or dropped in step 1): ...

**Sources `bibtool` cannot add** (software outside GitHub and the
allowed GitLab hosts, a book or
report without a DOI, a dataset): never written by hand or worked around.
Each is listed under Step notes in step 1 with what it is and why it matters, and a
separate task is proposed to extend `bibtool` and update
`tex/REFERENCES.md` and `tex/AGENTS.md`. The topic goes on without it;
it is added once that task lands.

### 4. Long form

A survey **by technique, not paper by paper**. Planned subsections, in
order (provisional until step 1 shows what the literature holds), each
with:

- the technique, its key results and the works that state them;
- the software that implements it;
- what it might mean for dreamfly: which part
  (a render pass, a technique, later work),
  in terms the design docs use, and nothing they do not say we do or
  plan.

Then the **figure placeholders**, if any: caption and label the real
figure will have, in the shared vocabulary (`tex/WORKFLOW.md`).

### 5. Short form

A related-work section for an ACM conference paper (`acmart`, two
columns), written from the approved long form; target length <length>.
What it keeps and how it is ordered. Its figures, if any (a related-work
section rarely needs one), each with caption and label
(`<topic>:short:fig:…`); they are floats in `short.tex`. Stands alone: no
`\shardref` to its own long form.

### 6. Redundancy pass (optional)

Sites in other topics whose descriptions of the same works become
`\shardref`s to this topic, long→long and short→short. No claim changes.

### 7. Findings report

`design_docs/reports/<topic>.md`, written from the approved long form
with no new sources, mostly for later agent sessions. Concise; keys, not
prose summaries of papers. Its sections:

- **Techniques relevant to dreamfly:** each with its keys and where in
  dreamfly it might apply.
- **Software worth looking at:** each with its key or URL and why.
- **Open questions** found during the search.
- **Gaps:** what the literature does not seem to cover.

The report links this proposal and the topic's shards, and gets a row in
`design_docs/reports/README.md` ("Related work"). Once merged its text is
not rewritten; a correction is appended as a dated line (`tex/WORKFLOW.md`
stage 6), and a later finding goes in a new report that links this one.

### Invariants

- Every `tex/bib/dreamfly.bib` entry is fetched by `bibtool`; none is written by hand.
- No sentence describes another work beyond what was read from it.
- Every result in the long form cites where it is proved.
- Remarks on dreamfly match `architecture.md` and the design docs.
- The short form and the findings report are written only from the
  approved long form.
- The findings report's text is not rewritten after it merges;
  corrections are appended, dated (`tex/WORKFLOW.md` stage 6).
- Every shard file passes `check-shard`; `make -C tex check selftest
  arxiv-smoke` stays green.

## Alternatives considered (optional)

| Option | Pros | Cons | Why not chosen |
|---|---|---|---|

## Validation

- Each step: `check-shard` on its files; `make -C tex check selftest
  arxiv-smoke`; the STYLE.md cutting pass.
- Step 1: every annotation traceable to its abstract or description; the
  search log, failed fetches and sources `bibtool` cannot add listed under
  Step notes.
- Step 3: every technique heading has its remark on dreamfly; every result
  cited.
- Step 4: measured length in `acmart` columns under Step notes.
- Step 6: the report cites only keys in `references.tex` and adds no
  source.

## Implementation steps

Each step is one PR and ends at an owner gate (`tex/WORKFLOW.md`,
"Gates"): the owner reads the rendered PDF, and the approval is recorded
under Decisions. The step's own PR ticks it and adds its PR number.
Numbers follow the workflow's stages; a related-work topic has no stage 2.

- [ ] **Step 1: Reference list.** §2–3; search log under Step notes; add the
  topic to `architecture.md` ("Writing"). **Owner review.**
- [ ] **Step 3: Long form.** §4, citing only approved keys; independent
  read before hand-over. **Owner review.**
- [ ] **Step 4: Short form.** §5, from the approved long form;
  independent read. **Owner review.**
- [ ] **Step 5: Redundancy pass** (optional; delete if none). §6. **Owner
  reviews the diff.**
- [ ] **Step 6: Findings report.** §7, from the approved long form; add
  its row to `design_docs/reports/README.md`; independent read. **Owner
  review.**
- [ ] **Step 7: Hand-over.** Status Implemented; update the index.

## Step notes

<!-- What a step found that a later reader needs and the diff does not
show: works left out and why, failed fetches, values checked by hand and
against what, claims not verified, a place where the plan turned out
wrong, known leftovers. One dated entry per step, added in that step's
PR; a few lines each. This replaces long PR descriptions
(workflow/AGENTS.md, "Pull requests"). -->

## Open questions

- [ ] Stopping criterion (if the owner left it open).
- [ ] ...
