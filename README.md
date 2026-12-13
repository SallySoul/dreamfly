# dreamfly

A research project, and a test bed for sally_workflow, on the state of the
art in shader art and procedural generation, with two deliverables: a
native, real-time application in Rust + wgpu for flying through procedural
landscapes built from implicit geometry and fragment-shader techniques,
and a short report (under 8 pages, citations not counted, set as a
SIGGRAPH paper) on how it was built and on the sources it draws on. What
the project is and values: [AGENTS.md](AGENTS.md), "Project"; what exists
today: [design_docs/architecture.md](design_docs/architecture.md).

How to work here with Claude Code: the cheat sheet
[workflow/README.md](workflow/README.md). Rules: [AGENTS.md](AGENTS.md)
and [workflow/AGENTS.md](workflow/AGENTS.md).

## Checks

```sh
python3 tools/workflow/ci.py --all
```

Testing is local only: run this by hand before opening a PR, whose
description ends with its summary line. There are no git hooks and no
hosted CI.

The common jobs come from sally_workflow. The project's own (its tests,
linters, builds) go in `workflow.json` under `"ci": {"jobs": [...]}`;
`python3 tools/workflow/ci.py --help` gives the format.
