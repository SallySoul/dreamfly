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

### 5. A roadmap is hard to find, and code and writing do not mix in one proposal

- **Where:** `design_docs/_template.md`, `_writing-template.md`,
  `_plan-template.md`; `workflow/design_docs.md`, "Which template";
  `tex/WORKFLOW.md`, "Where a topic is"; `/tex-topic`.
- **What:** the owner first asked for one proposal covering the
  application and its writing topic. No template holds both:
  `_template.md` has no writing stages, `_writing-template.md` has a code
  stage but no room for a code design, and `/tex-topic` finds a topic's
  state only in `proposals/<topic>-writing.md`. The owner then asked for
  a roadmap like SALTAR's and thought sally_workflow had none: it does,
  as the "roadmap" use of `_plan-template.md` (Kind "Plan (roadmap)"),
  but its name and the one-line description in "Which template" do not
  make that easy to find.
- **Meanwhile:** `proposals/mvp-roadmap.md` (plan template, roadmap)
  sequences `proposals/app-mvp.md` (code) and a later
  `proposals/procedural-landscape-writing.md` (writing), with the code
  stage of the topic pointing at the application's proposal.
- **Possible fix:** a `_roadmap-template.md` (or the plan template
  renamed and described as "a plan or roadmap"); say in
  `_writing-template.md` how a code stage points at a separate code
  proposal.

### 6. The core sources cannot be cited, and Shadertoy cannot be read

- **Where:** `tools/bibtool/`, `tex/REFERENCES.md`, `tex/AGENTS.md`
  ("Bibliography").
- **What:** dreamfly's main sources are web articles (iquilezles.org)
  and Shadertoy shaders. `bibtool` adds DOI, arXiv, GitHub/GitLab and
  PMLR entries, and manual entries only for papers and theses with a PDF,
  so none of them can be added; REFERENCES.md treats such sources as rare
  exceptions to list and move past. Shadertoy also answers scripts, its
  API and the browser pane with HTTP 403 behind a Cloudflare check
  (2026-12-12), so a shader's title, author and description cannot be
  read to annotate it.
- **Meanwhile:** `mvp-roadmap.md` makes this its first two steps (an
  investigation, then a proposal). The owner read both reference shaders
  in a browser and saved notes, code and frames under `prompts/example_*/`.
  The code and frames stay out of git: one shader is "All Rights
  Reserved" and forbids redistribution, the other is CC BY-NC-SA, and the
  repository is public. So an owner-supplied copy can be read but not
  always committed, and an annotation must say what it was read from.
- **Possible fix:** a `bibtool` source for web pages (`@misc` with
  `url`, `urldate` and what the page itself shows, checked by fetching),
  and a way to record what was read from an owner-supplied copy
  (screenshot, saved page) when the site refuses scripts.

### 7. sally_workflow has nowhere to put its own proposals

- **Where:** the sally_workflow repository (no `design_docs/`).
- **What:** a change to `bibtool` or the guides is made in sally_workflow,
  but sally_workflow has no design docs of its own, so a proposal for
  such a change (the roadmap's item 2.1) has no obvious home: here, where
  the need was found, or there, where the code changes.
- **Meanwhile:** an open question in `mvp-roadmap.md`.
- **Possible fix:** give sally_workflow a `design_docs/` (it could use
  its own process component), or state that a project drafts the
  proposal and links it from the sally_workflow PR.

### 8. `/implement-proposal` assumes one PR per step

- **Where:** `.claude/skills/implement-proposal/SKILL.md`, §1–§2
  ("it can be one PR"; one session, one PR, one gate per step).
- **What:** `mvp-roadmap.md` is a roadmap: a step holds several items,
  some with proposals of their own (item 4.2 is `app-mvp.md` steps 2
  and 3), and one (3.1) is code in another repository. Its steps cannot
  each be one PR, so the coordinator had to re-cut them into items
  before it could plan (2026-12-13).
- **Meanwhile:** the owner decided that a step ends in at least one PR
  and may end in more (`mvp-roadmap.md`, Decisions, 2026-12-13); the
  coordinator runs one session per item or per sub-proposal step.
- **Possible fix:** say a step ends in one or more PRs, each with its own
  check and gate, and that the step is done when all are merged; for a
  roadmap, run each item (or each step of an item's own proposal) as the
  unit.

### 9. `/implement-proposal` forbids parallel step sessions

- **Where:** `.claude/skills/implement-proposal/SKILL.md`, "Rules"
  ("Never start two step sessions at once") and §4.
- **What:** a roadmap's items within one step are independent and the
  plan template allows them to run in parallel, but the skill runs one
  session at a time and waits for each merge, so independent items (an
  app skeleton and a writing scope) wait on each other's gates.
- **Meanwhile:** the owner overrode the rule for `mvp-roadmap.md`
  (Decisions, 2026-12-13): items the roadmap marks as parallel run in
  parallel sessions, each in its own worktree.
- **Possible fix (wanted by the owner):** allow parallel step sessions
  when the proposal says its steps or items are independent, each in its
  own worktree and PR; keep one session at a time otherwise. The checks
  of §3 then run per PR.

### 10. A step session may need to work in sally_workflow

- **Where:** `.claude/skills/implement-proposal/SKILL.md`, §2 ("its own
  worktree branched from an up-to-date `main`") and §3.
- **What:** a step that changes a managed file (the roadmap's item 3.1,
  `bibtool`) is code in sally_workflow, but the skill only starts step
  sessions in the project's own repository and checks the project's
  `ci.py`.
- **Meanwhile:** the owner decided that the coordinator starts that
  session in its own worktree of sally_workflow, it opens its PR there,
  and a dreamfly PR syncs it afterwards (`mvp-roadmap.md`, Decisions,
  2026-12-13).
- **Possible fix:** let §2 name the repository a step runs in, with
  that repository's own check in §3, and a follow-up sync PR in the
  project as part of the step.

## Expected, not yet met

- **Talks and books without a DOI** (slides, videos, book chapters):
  beyond issue 6's web pages; item 1.1 of `mvp-roadmap.md` will tell.

## Fixed

None yet.
