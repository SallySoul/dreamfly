# dreamfly

Replace this paragraph with what the project is.

How to work here with Claude Code: the cheat sheet
[workflow/README.md](workflow/README.md). Rules: [AGENTS.md](AGENTS.md)
and [workflow/AGENTS.md](workflow/AGENTS.md).

## Checks

```sh
python3 tools/workflow/ci.py --all
```

The common jobs come from sally_workflow. The project's own (its tests,
linters, builds) go in `workflow.json` under `"ci": {"jobs": [...]}`;
`python3 tools/workflow/ci.py --help` gives the format.
