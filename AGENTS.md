# AGENTS.md

Guidance for AI coding agents (and humans) working in this repository.
Keep this file short: it is loaded into every agent session.

**Before any work, read `workflow/AGENTS.md`: the workflow rules shared
with other projects** (how to work here, pull requests, managed files).
This file holds what is dreamfly's own.

## Project

Replace this section with what `dreamfly` is, who owns it and what it
values. See `design_docs/architecture.md`.

## Layout

- `design_docs/`: project-wide design. Start at `design_docs/README.md` (index).
  - `architecture.md`: how the system works **today**.
  - `decisions/`: numbered ADRs, append-only.
  - `proposals/`: designs in progress.
  - `archive/`: superseded docs; ignore unless asked.
  - `reports/`: findings and background. They report; they do not decide.
    Index: `design_docs/reports/README.md`.
- `prompts/`: the owner's original requests; background context only.
- `tex/`: LaTeX publications; start at `tex/AGENTS.md`. The shards and
  documents (`tex/shards/`, `tex/docs/`; at first only the templates) are
  this project's; so are `tex/bib/dreamfly.bib`, the one bibliography (entries
  are fetched with `make -C tex bib-add`, never written by hand),
  `tex/bib/corrections.json`, its corrections table, and the companions
  `tex/STYLE-project.md`, `tex/WORKFLOW-project.md` and
  `tex/preamble/dreamfly-local.sty`.
- Managed by sally_workflow, never edited here (`workflow.lock` lists
  them): `workflow/`, `.claude/skills/`, `design_docs/_*template.md`,
  `tools/workflow/`, `tools/bibtool/`, and in `tex/` the guides, the build
  files, `preamble/dreamfly.sty`, `preamble/shard-driver.tex`, `selftest/`
  and `bib/workflow-plainnat.bst`.
- `workflow.json`: this project's settings and CI jobs.

## Conventions

- Generated output goes to the repo-root `build/` (gitignored), never into
  source directories.

## Build, test and lint

```sh
python3 tools/workflow/ci.py          # the jobs this branch's changes need
python3 tools/workflow/ci.py --all    # every job
```

**It passes before a PR is opened, and the PR ends with its summary
line.** The project's own jobs go in `workflow.json` under
`"ci": {"jobs": [...]}` (`python3 tools/workflow/ci.py --help`).
