# sally_workflow issues found in dreamfly

- **Status:** Living log, started 2026-12-12 at sally_workflow `5391a60`.

dreamfly is a test bed for sally_workflow (`AGENTS.md`, "Project"). This
log records where a managed file, bibtool, a seeded file or a workflow
stage got in the way, was wrong or missed a case. It reports: the fix, if
any, is decided and made in sally_workflow and reaches dreamfly by sync.
When one is fixed upstream, mark it fixed with the sally_workflow commit
rather than deleting it.

Each entry: what happened, where (file, command, stage), how dreamfly
coped meanwhile, and a possible fix (a suggestion, not a decision).

## Open

### 1. Seeded tex companions mix template content with project content

- **Where:** `tex/STYLE-project.md`, `tex/WORKFLOW-project.md`, as `--init`
  seeds them.
- **What:** both arrive holding the templates' geometry (the
  "Orientation" term and `\orient`; a figure vocabulary of points and
  directed lines) worded as the project's own rules. A new project must
  work out which parts the templates need (`\orient` is used by
  `shards/example/long.tex`) before replacing them.
- **Meanwhile:** dreamfly moved them under "Kept for the templates" /
  "the templates draw…" headings.
- **Possible fix:** seed them with that split already made, or move the
  template's term and vocabulary into the template shard's own header
  comment.

### 2. A new project is not told about the `examples` slots

- **Where:** `sync.py --init`; the seeded `README.md` and `AGENTS.md`.
- **What:** the managed guides' example wording ("a solver, a mesh",
  "a point, an edge, a region") comes from `workflow.json`'s `examples`,
  but nothing seeded in the project says so; it was found by reading
  sally_workflow's `README.md` and the sibling projects' configs. The
  slot names are listed only in `manifest.json`.
- **Meanwhile:** dreamfly set eleven slots and re-synced.
- **Possible fix:** have `--init` print the slots and their defaults
  among its next steps, or put a line about them in the seeded
  `AGENTS.md` beside `workflow.json`.

### 3. The output convention does not cover Cargo's `target/`

- **Where:** seeded `AGENTS.md` ("Conventions") and `.gitignore`;
  managed `tex/AGENTS.md` ("Layout").
- **What:** the seeded convention sends all generated output to
  `build/`, and the seeded `.gitignore` does not list `target/`, while
  the managed `tex/AGENTS.md` already says output goes "never into `tex/`
  or `target/`", assuming a Rust project. A Rust project must decide
  whether Cargo follows `build/` or keeps `target/`.
- **Meanwhile:** the owner chose `target/` (2026-12-12); dreamfly's
  `AGENTS.md` names the exception and `.gitignore` lists `/target/`.
- **Possible fix:** say in the seeded convention that a language's own
  build directory may be kept, or seed `/target/` when the project is
  Rust (`--init` cannot tell today).

### 4. `acmtog` is untested, and a vertical overfull box has no location

- **Where:** `tex/Makefile` `check-doc`, `tex/overfull.awk`; the
  templates.
- **What:** the templates build only under `article` and `sigconf`.
  Under `[acmtog,nonacm]` (the SIGGRAPH journal format dreamfly's report
  uses) the template document passes, including `arxiv-smoke`, but warns
  `docs/<doc>/main.tex:?: Overfull box (1.37589pt too high)`: a
  vertical overfull box, which the check reports with no line. With
  `STRICT=1` it would fail and the message would not say where to look.
  The same shards under `sigconf` give no warning.
- **Meanwhile:** recorded in `tex/WORKFLOW-project.md`; not fixed.
- **Possible fix:** have `overfull.awk` give the page for a vertical
  box; consider an `acmtog` build of the templates in `make check`.

### 5. Local CI is not run unless someone remembers to

- **Where:** `tools/workflow/ci.py`; the seeded files.
- **What:** `ci.py` runs the checks locally and `--status` posts them to
  a PR, but nothing runs it on its own, and a project that, like
  dreamfly, wants local testing only (no hosted CI) must write its own
  hook. ernst had a GitHub Actions workflow instead (paused).
- **Meanwhile:** dreamfly added `tools/hooks/pre-push` (runs `ci.py`,
  stops a failing push) and `tools/install-hooks.sh`
  (`core.hooksPath`), with a `hooks` CI job that checks their syntax.
- **Possible fix:** ship the hook and installer as managed files (with
  the process component), or have `--init` offer them.

## Expected, not yet met

- **Sources without DOIs.** Shader art's sources are often articles on
  personal sites, Shadertoy shaders, conference talks (slides, video),
  books and book chapters without a DOI. `bibtool` fetches DOI, arXiv,
  GitHub, GitLab and PMLR, and its manual entries cover only
  `@inproceedings`, `@phdthesis` and `@mastersthesis` with a local PDF.
  The first related-work topic will meet this; each case goes here as it
  is met (`tex/WORKFLOW.md`, "Known open items", already lists books
  without a DOI).

## Fixed

None yet.
