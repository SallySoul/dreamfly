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

Testing is local only: there is no hosted CI. Once per clone, run
`sh tools/install-hooks.sh`; its `pre-push` hook runs `ci.py` and stops a
push that fails (`git push --no-verify` skips it once). After a push,
`python3 tools/workflow/ci.py --status` shows the result on the PR.

The common jobs come from sally_workflow. The project's own (its tests,
linters, builds) go in `workflow.json` under `"ci": {"jobs": [...]}`;
`python3 tools/workflow/ci.py --help` gives the format.
