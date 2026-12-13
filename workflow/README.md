<!-- Managed by sally_workflow (https://github.com/SallySoul/sally_workflow): do not edit it here; change it there and run tools/workflow/sync.py. -->
# The workflow: a cheat sheet

This page is a cheat sheet for working in dreamfly with Claude Code. The
rules themselves are in [AGENTS.md](../AGENTS.md),
[workflow/AGENTS.md](AGENTS.md), [tex/WORKFLOW.md](../tex/WORKFLOW.md) and
the two skills in `.claude/skills/`; where this page and they disagree,
they are right.

## The loop

```text
request ──> proposal ──> owner accepts ──> steps, one PR each ──> Implemented
(prompt or   (Draft,       (Accepted)      (each ends at a gate)   (Outcome
 interview)   Proposed)                                             filled in)
```

1. **Request.** Write a file in `prompts/`, or have a session interview
   you. Say what result you want and how it will be measured; list what is
   already decided and what must stay open. Leave the procedure to the
   proposal.
2. **Proposal.** A session drafts it from the template for its kind
   (below) and adds it to `design_docs/README.md`. Open questions stay
   open until you decide them.
3. **Accept.** You read it and decide. Work is not started from a Draft.
4. **Steps.** `/implement-proposal <path>` (or `/tex-topic` for a writing
   topic) runs one step at a time, each in a fresh session and worktree,
   each ending in a PR and a gate.
5. **Done.** The last step sets Status to Implemented and fills in
   Outcome: each goal against what was measured.

## Kinds of proposal

| Kind | Use it for | Template | Ends in | Run with |
|---|---|---|---|---|
| Design | Something to build: a render pass, a terrain model, a tool | `_template.md` | Code and tests | `/implement-proposal` |
| Investigation | A question to answer before a design can be written | `_investigation-template.md` | A finding, a recommendation, your decision (often an ADR) | One session |
| Plan | Ordering work over things that exist: a refactoring, editing or migration pass, a roadmap | `_plan-template.md` | A measured target met | `/implement-proposal` |
| Design write-up | LaTeX text about our own design | `_writing-template.md` | Long and short forms | `/tex-topic` |
| Related work | A literature and software search | `_related-work-template.md` | Reference list, long and short forms, a findings report | `/tex-topic` |

Templates are in `design_docs/`. A decision that binds later work is
recorded as an ADR in `design_docs/decisions/`; ADRs are never edited,
only superseded.

**Statuses:** Draft (being written) → Proposed (ready for you) → Accepted
(agreed) → Implemented. On Hold is a pause; Superseded docs move to
`design_docs/archive/`.

## Inside a proposal

| Section | What it is for |
|---|---|
| Status | One line: the lifecycle value and a date |
| Decisions | Everything you decided, dated, in one table |
| Goals or Target | At least one result that can be measured |
| Invariants | Rules no step may break |
| Implementation steps | A checklist; a step's PR ticks it and adds its number |
| Step notes | What a step found that the diff does not show |
| Outcome | Goals against results, filled in at the end |
| Open questions | Not decided; only you close them |

## Gates: your part

A gate is you reading a step's result. At each one the session gives you,
in its final message:

- what to read (the rendered artifact:
  a PDF and its build command, a screenshot or video of the app, a frame-time table;
  and how to build it) and what it wants you to decide;
- what the deciding check and an independent fresh-context read found;
- what was checked only by machine, and what could not run on this
  machine.

PR descriptions are two or three lines, ending with the summary line of
`python3 tools/workflow/ci.py`; you should not need to open one to review. You
merge; sessions never do. Tell the coordinator when a PR is merged, and it
starts the next step. A merged PR does not by itself count as approval of
a text: say so, and the approval goes in Decisions.

## Commands

```text
/implement-proposal design_docs/proposals/<name>.md
/tex-topic <topic> [scope|refs|long|short|redundancy|report|handover] [<request>]
```

Writing-topic stages, each one PR and one gate: scope → references →
(code) → long form → short form → (redundancy pass) → findings report
(related work only) → hand-over. When several topics start together, one
goes through its long-form gate before the others begin theirs.

## Where things are

| Path | Holds |
|---|---|
| `design_docs/README.md` | Index of every design doc and its status |
| `design_docs/architecture.md` | How the system works today |
| `design_docs/proposals/`, `decisions/` | Proposals; ADRs |
| `design_docs/reports/` | Background and findings reports, indexed in `design_docs/reports/README.md`. Findings reports are never rewritten; corrections are appended with a date |
| `prompts/` | Your original requests |
| `workflow/`, `.claude/skills/`, `design_docs/_*template.md` | The shared workflow, managed by sally_workflow |
| `tools/workflow/` | `sync.py` (keeps the managed files current) and `ci.py` (local CI) |
| `workflow.json`, `workflow.lock` | This project's workflow settings and CI jobs; what the last sync wrote |
| `build/` | All generated output (gitignored) |

## Checks

```sh
# the jobs this branch's changes need
python3 tools/workflow/ci.py
# which jobs those are
python3 tools/workflow/ci.py --list
# every job
python3 tools/workflow/ci.py --all
# run them, post the result on the pushed commit
python3 tools/workflow/ci.py --status
# the managed files are unedited
python3 tools/workflow/sync.py --check
```
