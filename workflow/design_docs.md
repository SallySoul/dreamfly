<!-- Managed by sally_workflow (https://github.com/SallySoul/sally_workflow): do not edit it here; change it there and run tools/workflow/sync.py. -->
# Design docs: statuses, templates and indexes

The rules for `design_docs/` that dreamfly shares with other projects.
The indexes themselves are the project's: `design_docs/README.md` (every
design doc) and `design_docs/reports/README.md` (every report).

## Statuses

`Draft` (being written) · `Proposed` (ready for review) ·
`Accepted` (agreed, not yet fully built) · `On Hold` (paused; the doc's "On
hold" section says where the work is and how to resume) · `Implemented` ·
`Superseded` (moved to `archive/`)

The Status column of an index holds only these lifecycle values, with no
progress notes such as "steps 1–3 of 7 built". Progress lives in each
doc's own Implementation steps, ticked with PR numbers; the doc's Status
line is one line too, and what the owner decided is in its Decisions
table.
This keeps the index stable while work is in flight, so parallel PRs don't
conflict there; edit a row only when a doc is added, renamed or changes
lifecycle status.

## Which template

Start from [_template.md](../design_docs/_template.md) for a design
that builds something,
[_investigation-template.md](../design_docs/_investigation-template.md)
for a question answered with a finding and a recommendation, and
[_plan-template.md](../design_docs/_plan-template.md) for a plan over
existing work
(a refactoring, editing or migration pass, a roadmap);
for a `tex/` writing topic,
from [_writing-template.md](../design_docs/_writing-template.md) (a
write-up of our own design) or
[_related-work-template.md](../design_docs/_related-work-template.md) (a
related-work search ending in a findings report); see `tex/WORKFLOW.md`.

## Decisions (ADRs)

Numbered, append-only, in `design_docs/decisions/`. To change a decision,
write a new ADR that supersedes the old one. Name files
`NNNN-short-title.md`, starting at `0001`.

## Reports

Reports **report**; they do not decide. Designs go in proposals. Every
report has a row in `design_docs/reports/README.md`, added in the same
change as the report; the sections of that index are the project's.

Findings reports of related-work topics (`tex/WORKFLOW.md`, stage 6) hold
techniques relevant to dreamfly, software worth looking at, open
questions and gaps, each written from the topic's approved long form. **A
findings report's text is not rewritten after it merges**; corrections
are appended as dated lines, so their rows carry no status. A later
finding goes in a new report that links the old one, with its own row.

## Archive

Superseded docs live in `design_docs/archive/`. They are not listed in
the index.
