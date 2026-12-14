---
name: tex-topic
description: Run one stage of the tex/ writing workflow for a topic (scope proposal, annotated reference list, long form, short form, redundancy pass, findings report, hand-over), for a design write-up or a related-work topic. Use when the owner asks to start, continue or resume writing a tex/ topic, a literature review or related-work search for one, its long or short form, or its findings report.
argument-hint: <topic> [scope|refs|long|short|redundancy|report|handover] [<request>]
---

<!-- Managed by sally_workflow (https://github.com/SallySoul/sally_workflow): do not edit it here; change it there and run tools/workflow/sync.py. -->
# /tex-topic

Runs **one stage** of the workflow in `tex/WORKFLOW.md` for
`tex/shards/<topic>/`, then stops at that stage's owner gate.

Text after the stage is the owner's request for that stage, e.g.
`/tex-topic example-topic scope (related work: seed papers X and Y,
authors Z)`. Treat it as the request file would be treated.

## 1. Read

Always: `tex/WORKFLOW.md`, `tex/AGENTS.md`, `tex/STYLE.md`, the project's
companions `tex/WORKFLOW-project.md` and `tex/STYLE-project.md` if they
exist (its figure vocabulary, open items, terms and any reading it adds),
and the topic's
proposal `design_docs/proposals/<topic>-writing.md` if it exists. For
`refs`, also `tex/REFERENCES.md`. For `scope`, also the owner's request
(the text after the stage, or a file in `prompts/`), the template for the
topic's kind (`design_docs/_writing-template.md` or
`design_docs/_related-work-template.md`; "Kinds of topic" in
`tex/WORKFLOW.md`), the design docs the topic writes about and the
relevant background in `design_docs/reports/` (for related work:
`architecture.md` and the reports index). For
`long`, `short` and `report`, also the topic's existing shard files; for
`report`, also `design_docs/reports/README.md`.

## 2. Pick the stage

If the arguments name a stage, use it. Otherwise work it out ("Where a
topic is" in `tex/WORKFLOW.md`: the proposal's ticked Implementation
steps; files present; open
PRs; for a related-work topic, whether its findings report exists) and
**confirm with the owner before starting**. If there is no proposal, the
stage is `scope`. If the topic is Implemented, say so and stop.

The proposal's **Kind** line gives the kind (none: a design write-up). A
design write-up has no `report` stage; a related-work topic has no code
stage. At `scope`, choose the kind from the request and ask if unclear.
Ask the owner only the scoping questions the request leaves open (for
related work, the search setup: seeds, method, in and out of scope,
stopping criterion); then fill every section of the proposal. A stopping
criterion left open goes under Open questions.

Check the previous stage's gate passed (the owner approved it; its PR is
merged or the owner says to go on). If not, ask. If the approval is not
yet in the proposal's Decisions table, this stage's PR adds the row.

## 3. Do that stage only

Follow its section in `tex/WORKFLOW.md`. Track the work with the session's
task list. Run the "Every stage" checks before handing over, including the
independent read for `long`, `short` and `report` ("Gates" in
`tex/WORKFLOW.md`): a subagent with a fresh context, given the files and
`references.tex` but not this session's reasoning.

## 4. Stop at the gate

End with the stage's hand-over list (as `tex/WORKFLOW.md` gives it), in
full in the session's final message, not in the PR description: the
checks that ran, what the independent read found, and what the owner needs
to decide. Say **what the owner should read**: the path of the rendered
PDF and the command that builds it, not only the diff. Do not start the
next stage.

## Rules that are easy to break

- Never write or edit a `tex/bib/dreamfly.bib` entry by hand or from memory: only
  `make -C tex bib-add` / `bib-refresh`. A failed fetch is recorded and
  skipped.
- Never describe a work beyond what was read from it (abstract,
  publisher's description, or an owner-supplied PDF).
- Never try to get past a bot check or paywall; record the work as not read.
- Never fill `TITLE=` or `AUTHOR=` from memory: ask the owner, or read the
  PDF.
- Never mark an open question decided unless the owner decided it; ask.
- A source `bibtool` cannot add is listed in the hand-over and Step
  notes, and a separate task
  is proposed to extend `bibtool`; never work around the tool.
- A findings report is written from the approved long form and adds no
  source. Once merged its findings are not rewritten; a correction is
  appended as a dated line (`tex/WORKFLOW.md` stage 6).
- The short form comes only from the approved long form. It may have
  figures, as floats in `short.tex` labelled `<topic>:short:fig:…`; an
  `acmart` teaser is in the document's `main.tex` instead (`tex/AGENTS.md`,
  "Topic files").
- Long forms `\shardref` long forms only; short forms short forms only.
- Writing does not change code; report inconsistencies instead.
- A gate is passed only when the owner says so. A merged PR with no word
  from the owner is not an approval of its text; ask.
- Commit, push or open a PR only when the owner asks. The PR description
  is two or three lines (workflow/AGENTS.md, "Pull requests"); what a later session
  needs goes in the proposal's Step notes in the same PR.
