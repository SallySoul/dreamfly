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
- **2026-12-13:** dreamfly's report now uses `sigconf` (owner;
  `mvp-roadmap.md`, Decisions), which the templates already build, so
  this no longer blocks dreamfly. Kept open for sally_workflow.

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
- **Met again** (2026-12-13, roadmap item 3.3,
  `proposals/procedural-landscape-writing.md`): the writing template's
  "Step 2: Code" is a checkbox the writing proposal cannot tick by its
  own work, and `tex/WORKFLOW.md` stage 2 ("whatever the proposal
  names", "that code's own review") does not say that the code may be
  another proposal's steps, whose PRs tick it, nor what the long form
  needs from that code (benchmarks, screenshots, `Source:` comments).
  Meanwhile the writing proposal has a "The code stage" paragraph under
  Context saying so, and ticks its Step 2 when app-mvp.md's step 3 merges.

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
- **Found by item 1.1 (2026-12-13,
  `proposals/reference-sources-investigation.md`):** iquilezles.org
  answered every script request for an HTML page that was tried with
  **404** and its "page not found" page. Four pages were tried: the fbm
  and morenoise articles, the article index and the home page
  (`https://iquilezles.org/articles/fbm` redirects to `…/articles/fbm/`,
  which answers 404 to curl, Python's urllib and `bibtool`'s user agent),
  while the browser pane reads `https://iquilezles.org/articles/fbm/`
  (200). The one PDF tried on the site (the NVSCENE 2008 slides) is
  served to scripts. A refusal that looks like a
  missing page defeats a check "by fetching": with the owner's decision
  of 2026-12-13 that a web page is cited from a PDF of it the owner
  saves, `MANUAL=misc PDF=… URL=https://iquilezles.org/articles/fbm/` is
  refused for its type, and the same entry forced to `inproceedings`
  reaches the URL check and fails with `error: fetching
  https://iquilezles.org/articles/fbm/ failed: HTTP 404 Not Found`.
  Shadertoy still answers 403 to scripts, its API and the browser pane.
  **The unknown-host refusal** (kept here; issues 11, 12 and 14 point to
  it): `bib-add URL=` on any host that is not a forge or PMLR
  (iquilezles.org, Shadertoy, YouTube, `youtu.be`, Bilibili, crates.io,
  `developer.nvidia.com`) fails with
  `error: unknown host iquilezles.org: bibtool fetches software entries
  from GitHub and from these GitLab instances only: … (GITLAB_HOSTS; a
  new GitLab instance is added to bibtool.gitlab_hosts in workflow.json,
  with the owner's agreement)`, naming the wrong remedy for a web page;
  and `--manual` refuses `misc` and `incollection` (`error: --manual
  takes one of inproceedings, mastersthesis, phdthesis …`). A credit with
  no link (`tcS3WD`'s "the method of @nimitz") cannot even be resolved to
  a shader while Shadertoy refuses. The topic likely needs 12–17 of
  iq's articles (17 candidates in its index) and 3–6 shaders.
- **Fixed** in sally_workflow `88b6f59` (#6), synced by dreamfly #9 (2026-12-13): `MANUAL=webpage` from the owner's saved PDF, Shadertoy pages from the owner's `NOTES.md` (`NOTES=`), a URL check that falls back to the Internet Archive, and an unknown-host message that says what to do by host. Trial G1 added iq's fbm article from the owner's saved PDF while iquilezles.org answered 404, and G2 added `4ttSWf` while Shadertoy answered 403 (`citing-web-sources.md`, Step notes). Shadertoy itself stays unreadable to scripts; the owner's copy stands in, by design.

### 7. sally_workflow has nowhere to put its own proposals

- **Where:** the sally_workflow repository (no `design_docs/`).
- **What:** a change to `bibtool` or the guides is made in sally_workflow,
  but sally_workflow has no design docs of its own, so a proposal for
  such a change (the roadmap's item 2.1) has no obvious home: here, where
  the need was found, or there, where the code changes.
- **Meanwhile:** the owner decided (2026-12-13, `mvp-roadmap.md`,
  Decisions): "Let's handle those proposals here in dreamfly.", and
  confirmed: "Yes, let's handle changes to sally_workflow here where the
  context lives." Item 2.1's
  proposal, and by those words proposals of this kind found here, live
  in dreamfly's `design_docs/proposals/`
  (`proposals/citing-web-sources.md`); the code change is made in
  sally_workflow (item 3.1) and reaches dreamfly by sync. The
  sally_workflow PR links the dreamfly proposal; a project without
  dreamfly's design docs would still have nowhere to put one.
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

### 11. Talks are added only as conference papers, videos not at all, and Bilibili refuses scripts

- **Where:** `tools/bibtool/` (`bib-add URL=`, `--manual`),
  `tex/REFERENCES.md` §1 and §3.
- **What:** the owner decided (2026-12-13) that talks and slides are
  cited when they are a primary source, and videos are not cited as
  primary sources (perhaps noted in a footnote). A talk has no type: iq's
  NVSCENE 2008 slides, downloaded as a PDF, were added only as
  `MANUAL=inproceedings PDF=rwwtt.pdf … BOOKTITLE='NVSCENE 08'`
  (`quilez2008rendering`), which the style prints as a conference paper
  ("In NVSCENE 08"), with nothing saying it is a talk; the three-line
  title slide had to be joined into one title by hand. Videos (the
  Rainforest making-of on YouTube `BFld4EBO2RE` and Bilibili
  `BV1Da4y1q78H`; `tcS3WD`'s Bilibili recording) get the unknown-host
  refusal (issue 6). YouTube is readable by script (oEmbed: title and
  channel; the page's JSON: upload date, description); Bilibili's page
  and `api.bilibili.com` answer scripts **412**, while the browser pane
  reads them, and its title is in Chinese (用数学画风景), which pdfLaTeX
  cannot set. `REFERENCES.md` §1 asks for the abstract, which neither a
  talk nor a video has.
- **Meanwhile:** item 1.1's findings; nothing cited.
- **Possible fix:** a talk type (`@misc` with event, date and
  `howpublished = {Slides}`, or similar) under `--manual` with the slides
  PDF; a §1 rule that the slides stand in for an abstract; a footnote
  form for a video (title, channel, platform, date, URL) that is not a
  bibliography entry, if the owner keeps that leaning.
- **Fixed** in sally_workflow `88b6f59` (#6): `MANUAL=talk` writes `@misc` with `howpublished = {Slides of a talk at <event>}`, and `REFERENCES.md` §1 says the slides stand in for an abstract and that a video is never an entry. The video footnote is dreamfly's own rule, in `tex/STYLE-project.md` (#9). Trial G3 printed "Slides of a talk at NVSCENE 08" in both styles. Bilibili still refuses scripts (read in the owner's browser).

### 12. Book and chapter records arrive incomplete, and a book has no abstract

- **Where:** `tools/bibtool/` (DOI source, `--surname`, `--author`,
  `--pdf`), `tex/REFERENCES.md` §1 and §4.
- **What:** `bib-add DOI=10.1201/9781315365459` (Real-Time Rendering)
  writes `@book` with `title = {Real-Time Rendering}` and no `edition`
  (Crossref has none), so editions differ only by year; `DOI=10.1201/b10644`
  keeps the edition in the title. The 2019 (fourth edition) record has
  three authors, as Routledge's byline does, while Routledge's author
  notes for the same book cover six (adding Pesce, Iwanicki and
  Hillaire): the record may be incomplete, and only the book itself
  settles it. The chapter
  `DOI=10.1016/b978-155860848-1/50045-0` (Musgrave, "Procedural fractal
  terrains") is written `author = {Kenton Musgrave, F.}`, key
  `kentonmusgrave2003procedural`, `booktitle = {Texturing and Modeling}`
  without subtitle, edition or editors. `SURNAME=musgrave` would fix the
  key only; `AUTHOR=` with a DOI needs `PDF=`, a copy of a book the
  project rarely has. A chapter online without a DOI (GPU Gems 3 on
  `developer.nvidia.com`) gets the unknown-host refusal (issue 6), and
  `--manual` has no `incollection`. No source (Crossref, the publisher) gives a
  book or chapter abstract, which `REFERENCES.md` §1 requires.
- **Meanwhile:** item 1.1's findings; nothing cited.
- **Possible fix:** let `AUTHOR=`/`edition`/`editor` be supplied from a
  named non-PDF source (the publisher's page, the book's front matter
  read by the owner) for book records; `--manual incollection`; a §1
  rule for what a book's annotation is read from (publisher's
  description, table of contents, the chapter itself).
- **Partly fixed (guide)** in sally_workflow `a9952fa` (#8): `MANUAL=incollection` adds a chapter online without a DOI, `REFERENCES.md` §1 says what stands in for a book's abstract, and the guide sends a book's missing `edition` or a wrongly split name to the corrections table. Remaining: the tool itself still writes `Kenton Musgrave, F.` and an edition-less Real-Time Rendering; each needs a corrections row, with the owner's agreement, when the book is cited. Not exercised here (no book cited yet). Real-Time Rendering's author count stays the owner's question.

### 13. Eurographics (DataCite) DOIs arrive as `@misc` and lose their venue

- **Where:** `tools/bibtool/` (DOI source), `tex/bib/workflow-plainnat.bst`.
- **What:** `bib-add DOI=10.2312/stag.20141233` (Keinert et al., Enhanced
  Sphere Tracing, a conference paper) writes `@misc{keinert2014enhanced`
  with `journal = {Smart Tools and Apps for Graphics - Eurographics
  Italian Chapter Conference}`, a `keywords` and a `language` field, an
  upper-case `doi`, and no pages. The style's `misc` never prints
  `journal`, so the reference list loses the venue; `bib-add` prints no
  conversion and `bib-check` passes. The Eurographics Digital Library
  registers this DOI with DataCite (bibtool reached it through doi.org;
  Crossref's API has no record of it), and holds the Eurographics
  conferences and workshops this topic may draw on.
- **Meanwhile:** item 1.1's findings; nothing cited.
- **Possible fix:** map DataCite's resource type and container for
  `diglib.eg.org` records to `@inproceedings` with `booktitle` (and
  pages from the handle's `…001-008` suffix or the page), or refuse
  `@misc` with a `journal` and say why.
- **Fixed** in sally_workflow `a9952fa` (#8): the record becomes `@inproceedings` with the venue as `booktitle` and `pages = {1--8}` from the handle, each conversion printed, and `check` refuses a `@misc` with a `journal`. Trial G5 confirmed it in both styles (#9).

### 14. Software is pinned to the default branch's head, not to the version the build uses

- **Where:** `tools/bibtool/` (`bib-add URL=` for GitHub), `tex/AGENTS.md`
  ("Bibliography").
- **What:** `bib-add URL=https://github.com/gfx-rs/wgpu` pins `commit
  f872ef5…, 2026-12-12, the head of its default branch trunk`, while the
  build will use a released crate (crates.io's latest is 31.0.1, tag
  `v31.0.1`, commit `c1581b3`); there is no option to pin a tag. The
  key's year is the commit's (`rustgraphicsmages2026wgpu`). None of the
  six crates tried has a `CITATION.cff`, so authors are organisation names
  (`{Rust Graphics Mages}`, `{Rust Windowing}`) or one maintainer, and
  each needs `AUTHOR=` from the owner. `URL=https://crates.io/crates/wgpu`
  gets the unknown-host refusal (issue 6), though its API is readable
  (version, repository, licence); the owner prefers the repository over
  crates.io anyway (2026-12-13), so the gap that matters is the tag.
- **Meanwhile:** item 1.1's findings; nothing cited.
- **Possible fix:** a `TAG=` (or `VERSION=`) option that pins a release
  tag; or read the version from crates.io only to find the repository's
  tag, and cite the repository.
- **Fixed** in sally_workflow `da8a549` (#7): `TAG=` pins a release tag, authors come from `Cargo.toml` (`CARGO_TOML=`) before the forge's owner. Trial G4 pinned `v30.0.2`, the version dreamfly's `Cargo.lock` names, to `2b38d99…` (#9). Remaining by design: when `Cargo.toml` gives no authors or a doubtful one the owner gives `AUTHOR=` (for wgpu, `{gfx-rs contributors}`); and `check` does not compare pins with `Cargo.lock` (Q9b, later work).

### 15. Pointing `bib-add` at a scratch bibliography is not documented

- **Where:** `tex/Makefile` (`BIB` "is overridden only by `selftest`"),
  `tex/AGENTS.md` ("Bibliography").
- **What:** item 1.1 had to try `bib-add` without changing
  `dreamfly.bib`. `make -C tex bib-add BIB=<absolute path> …` and
  `bibtool.py add --bib …` both work, but the Makefile comment says the
  override is only for the self-test and `tex/AGENTS.md` does not mention
  it, so a session must read the Makefile to find it (and a relative
  `BIB=` is taken from `tex/`).
- **Meanwhile:** used `BIB="$PWD/build/refs/scratch.bib"`.
- **Possible fix:** document a trial run (`BIB=` with a copy under
  `build/`) in `tex/AGENTS.md`, or a `bib-try` target that copies the
  bibliography to `build/` and adds there.
- **Fixed** in sally_workflow `88b6f59` (#6): `tex/AGENTS.md` "Trying an entry" and the Makefile's `BIB` comment. Followed as written for the trials (#9).

### 16. One `.bib`, two styles that print different fields

- **Where:** `tex/AGENTS.md` ("Bibliography": `workflow-plainnat` for
  shards, `ACM-Reference-Format` under `acmart`), `tools/bibtool/`
  (`check`), `tex/bib/workflow-plainnat.bst`.
- **What:** found while designing item 2.1
  (`proposals/citing-web-sources.md`, 2026-12-13). A shard is built with
  `workflow-plainnat` and dreamfly's report with TeX Live's
  `ACM-Reference-Format` (`acmtog`), and the two print different fields
  of `@misc`: ACM's prints `lastaccessed` ("Retrieved … from"),
  `workflow-plainnat` ignores it; neither prints `urldate` or `journal`.
  Nothing in the guides or `bibtool check` says which fields an entry
  must use to print in both, so an entry can look right in a shard's PDF
  and lose a field in the report (or the reverse). Issue 13's lost venue
  is one case.
- **Meanwhile:** the proposal for item 2.1 keeps to fields both styles print
  (`howpublished`, `url`, `note`); nothing cited yet.
- **Possible fix:** a table in `tex/AGENTS.md` of the fields each type
  prints under both styles; `check` refusing fields that neither prints
  (`journal` in `@misc`); or an `acmart` build of the templates' entries
  (see issue 4).
- **Partly fixed** in sally_workflow `88b6f59` and `a9952fa` (#6, #8): the new kinds use only fields both styles print, and `check` refuses `journal` on a `@misc`. Remaining: no table of what each type prints under both styles, and the styles still differ in how they print a `note` after a URL (issue 22).

### 17. Stage 0 hands over at Draft, though its gate is a review

- **Where:** `tex/WORKFLOW.md` stage 0, step 4 ("Draft the proposal …,
  status Draft"); `workflow/design_docs.md`, "Statuses" (`Proposed`:
  ready for review).
- **What:** met at roadmap item 3.3 (2026-12-13). The scope stage ends
  at the owner's gate, a review of the proposal, which the statuses call
  Proposed, but stage 0 says to write it at Draft, and no stage says
  when it moves to Proposed. (Separately, dreamfly's coordinator set-up,
  issue 9, means a step session cannot ask the owner mid-task, so the
  draft went out with its scoping questions as Open questions with
  options and leans; that is dreamfly's set-up, not a sally_workflow
  rule.)
- **Meanwhile:** `procedural-landscape-writing.md` was handed over at
  Proposed.
- **Possible fix:** stage 0 hands over at Proposed (or says which status
  the scope PR uses).

### 18. A short form has no figures, but a conference paper does

- **Where:** `tex/AGENTS.md` ("Topic files": a short form has no
  figures), `tex/WORKFLOW.md` stage 4 ("It stands alone: no figures").
- **What:** met at roadmap item 3.3 (2026-12-13). In dreamfly the short
  form *is* the report's body (one topic, a SIGGRAPH-style paper), and
  such a paper has a teaser figure and usually more. Nothing says where
  a document's figures live when its shards may not hold them: in the
  document's `main.tex`, in a figures shard, or as an exception in the
  short form.
- **Owner's position** (2026-12-13, the wanted fix): "This sounds like
  sally_workflow feedback, short form can have figures, dreamfly
  shouldn't be an exception."
- **Meanwhile:** `procedural-landscape-writing.md` (§5) plans the
  report's figures in the short form, under `:short:` labels, and its
  step 4 waits for this fix to be synced before adding them.
- **Fix wanted:** allow figures in a short form (`tex/AGENTS.md`, "Topic
  files"; `tex/WORKFLOW.md` stage 4), with `<topic>:short:fig:…` labels.
- **Fixed** in sally_workflow `b6f4ed0` (#10), synced by dreamfly #20 (2026-12-14): a short form may have figures, floats in its `short.tex` labelled `<topic>:short:fig:…`; there is no figures shard, and a document's `main.tex` holds one figure only, its `acmart` teaser, before `\maketitle`, labelled `<topic>:short:fig:teaser` and not `\ref`'d by the short form (owner, 2026-12-14). `selftest/teaser` builds a placeholder teaser in an `acmart` document.

### 19. `bib-add PDF=` is read relative to `tex/`

- **Where:** `tex/Makefile` (`bib-add`, `bib-refresh`: `PDF=` passed
  through as given), `tex/AGENTS.md` ("Bibliography").
- **What:** reported by the session building item 3.1 of the roadmap
  (sally_workflow#6), 2026-12-13; not reproduced here. Make runs in
  `tex/` (`make -C tex`), so a repository-relative path such as
  `PDF=build/refs/pdf/x.pdf` is looked up as `tex/build/refs/pdf/x.pdf`
  and not found. Same cause as the relative `BIB=` of issue 15.
- **Meanwhile:** that session's guide change says to give an absolute
  path; the tool is unchanged.
- **Possible fix:** resolve `PDF=` (and `BIB=`, `NOTES=`) against the
  directory Make was called from, or refuse a relative path with a
  message naming the absolute one.
- **Partly fixed** in sally_workflow `88b6f59` (#6): `tex/AGENTS.md` says `PDF=` is read from `tex/` and to give an absolute path; the trials did (#9). Remaining: the tool still takes a relative `PDF=` (and `BIB=`) from `tex/`, while `NOTES=` is a path from the project root, so the three path options read differently.

### 20. A scratch `BIB=` copy needs `grandfathered-keys.txt` beside it

- **Where:** `tools/bibtool/` (`check`, and the checks `add` runs),
  `tex/bib/grandfathered-keys.txt`; issue 15.
- **What:** reported by the session building item 3.1 (sally_workflow#6),
  2026-12-13; not reproduced here. `bibtool` reads
  `grandfathered-keys.txt` from the `.bib`'s own folder, so a scratch
  copy under `build/` (issue 15's trial set-up) fails or differs from the
  real check unless the list is copied beside it.
- **Meanwhile:** copy `grandfathered-keys.txt` (when there is one) next
  to the scratch `.bib`.
- **Possible fix:** read the list from the project's `tex/bib/` (or a
  `workflow.json` setting) whatever `--bib` is, or document the copy
  with issue 15's trial run.
- **Partly fixed** in sally_workflow `88b6f59` (#6): the "Trying an entry" paragraph says to copy `grandfathered-keys.txt` beside the scratch copy. Remaining: the tool still reads it beside the `.bib`. Not exercised here: dreamfly has no such list.

### 21. A proposal can be merged at Proposed, and nothing asks for acceptance first

- **Where:** `workflow/design_docs.md` ("Statuses"), `workflow/AGENTS.md`
  ("Pull requests"), `.claude/skills/implement-proposal/SKILL.md` (§3,
  the hand-over; §1 stops when a proposal is not Accepted, but only
  before steps start), `tools/workflow/ci.py`.
- **What:** met with PR #6 (2026-12-13): the owner merged
  `procedural-landscape-writing.md` at Proposed, and asked afterwards
  said: "Ah, I keep forgetting to accept proposals prior to merging. But
  both are merged, looks good." Nothing in the workflow asks the owner to
  accept a proposal before its PR merges, and nothing catches a merged
  proposal still at Proposed: the status is fixed only if a later session
  happens to notice it.
- **Meanwhile:** the acceptance was recorded after the merge, in the next
  PR (app-mvp.md step 1): Status `Accepted (2026-12-13, owner)`, a
  Decisions row quoting the owner, the index row.
- **Possible fix:** the coordinator or step session asks for acceptance
  in the hand-over and marks it in the PR before the owner merges; or
  `ci.py` warns when a proposal whose step a merged PR ticks is still
  Proposed (or when `main` holds a proposal at Proposed that other
  proposals' steps depend on).

### 22. ACM's reference format runs a `note` straight after the URL

- **Where:** `tex/AGENTS.md` ("Manual entries", the `note` of web pages,
  talks and software), TeX Live's `ACM-Reference-Format.bst`;
  issue 16.
- **What:** met at the sync of item 3.1 (2026-12-13, #9, two-style
  build under `sigconf`). `ACM-Reference-Format` prints a `@misc`'s URL
  with no final punctuation and then its `note`, so the report reads
  "…/view/4ttSWf Accessed 2026-12-12." and "…/gfx-rs/wgpu Version
  v31.0.1, commit …". `workflow-plainnat` puts the note in its own block
  after "URL …." and reads well. Every web page, talk and software entry
  is affected.
- **Meanwhile:** recorded in `citing-web-sources.md` (Step notes, step 4);
  nothing cited yet.
- **Possible fix:** say in `tex/AGENTS.md` how a project using `acmart`
  separates them (for example a `\showURL` that adds a full stop, in the
  project's preamble), or start the `note` with a word that reads after a
  URL; decided upstream.

### 23. The owner's `NOTES.md` has no date read, which `NOTES=` needs

- **Where:** `tex/AGENTS.md` ("Manual entries": `ACCESSED=` is "the day
  the owner saved or read it"; `NOTES=`).
- **What:** met at the sync of item 3.1 (2026-12-13, #9, trial G2).
  A Shadertoy entry from `NOTES=` needs `ACCESSED=`, but nothing tells
  the owner to record the day they read the page in the notes file, and
  dreamfly's `prompts/example_2/NOTES.md` has none. The trial used the
  day the file was committed as a stand-in.
- **Meanwhile:** the owner confirmed the date for Rainforest
  (2026-12-12); for later shaders the owner gives it when asked.
- **Possible fix:** say in `tex/AGENTS.md` that an owner's notes file for
  `NOTES=` records the date read (a "Read on:" line), and have `bib-add`
  print where `ACCESSED=` came from.

### 24. A sync PR may hold only sync output, but a proposal's sync step needs more

- **Where:** sally_workflow's convention that a project's sync PR holds
  only `sync.py` output; the "sync and trial here" step of a proposal
  made in a project (`proposals/citing-web-sources.md`, step 4).
- **What:** met at the sync of item 3.1 (2026-12-13, #9). The accepted
  step asks for the sync, the project's own companion rules
  (`tex/STYLE-project.md`), the trials and the doc updates in one PR,
  which the convention forbids. Nothing says which wins, or that a
  proposal's step should name two PRs.
- **Meanwhile:** one PR, with the sync output alone in its first commit
  and everything else in later commits; said in the proposal's Step
  notes and the PR.
- **Possible fix:** let a sync PR carry the project's own follow-up
  changes in later commits, or have proposals that change managed files
  plan the sync PR and the trial PR as two steps.

### 25. DataCite `keywords` arrive split wrongly

- **Where:** `tools/bibtool/` (DOI source; DataCite records).
- **What:** met at trial G5 (2026-12-13, #9). Keinert et al.'s record
  is written with `keywords = {I.3.5 [Computer Graphics], Curve,
  surface, solid, and object representations, …, Three, Dimensional
  Graphics and Realism, …}`: the ACM classes' own commas and the
  hyphen of "Three-Dimensional" become separators, so the list cannot be
  read back into its terms. Neither style prints `keywords`, so the
  reference list is not affected.
- **Meanwhile:** left as fetched (`bibtool` keeps `keywords`, as the
  proposal designed); nothing cited yet.
- **Possible fix:** drop `keywords` from DataCite records (as `abstract`
  is dropped from PMLR's), or keep them only when they parse cleanly.

### 26. A step session may start sessions of its own, unseen by the coordinator

- **Where:** `.claude/skills/implement-proposal/SKILL.md` (it says
  nothing on a step session starting other sessions); related to
  issue 9 (parallel sessions).
- **What:** met at app-mvp step 3a (2026-12-13, #10). The owner, talking
  to the step session directly after its hand-over, asked it to start
  sessions to investigate the remaining optimisations, and it started
  three (PRs #11, #12, #13), each cut from the step's unmerged branch.
  The coordinator running `/implement-proposal` could not see or brief
  them, their PRs are stacked on the step's PR, and the owner ended up
  talking to one of them directly. The skill's model (one coordinator,
  one step session at a time, reports flowing to the coordinator) has
  no place for sessions a step session starts.
- **Meanwhile:** the coordinator took the three PRs into its plan
  afterwards (their order, which to park) and asked that they be rebased
  once the step's PR merges.
- **Possible fix:** say in the skill whether a step session may start
  sessions; if it may, that it reports them to the coordinator (names,
  branches, what each is for) and that their PRs wait on the step's.
  Otherwise a step session asked for one should hand the request back to
  the coordinator.

### 27. No template fits a design proposal whose case rests on prototypes measured before acceptance

- **Where:** `design_docs/_template.md` and
  `design_docs/_investigation-template.md`; `workflow/design_docs.md`
  (the choice of template).
- **What:** met at `proposals/cheaper-lattice.md` (2026-12-13). The task
  was both an investigation (which lattice, measured) and a design (a new
  binding between Rust and WGSL). `_template.md` has Design and
  Invariants but its only place for results is the Step notes, which are
  per implementation step, after acceptance; the investigation template
  has Method and Findings but no Design or Invariants.
- **Meanwhile:** `_template.md`, with the measurements under Alternatives
  and Performance and a "Prototype (before acceptance)" Step notes entry.
- **Met again** at `proposals/march-start-bounds.md` (2026-12-13), which
  answers the owner's question ("could a CPU-generated coarse mesh
  help?") by building and measuring two candidates before acceptance:
  half investigation (a question, candidates, measured evidence, a
  recommendation), half design (a pass to build, invariants, a step).
  `_template.md`'s header comment sends an investigation to the other
  template. Same coping: `_template.md`, with a "Prototype" Step notes
  entry.
- **Possible fix:** let `_template.md` carry an optional "Prototype and
  measurements" section, or say in `workflow/design_docs.md` which to use
  when an investigation ends in a design.

### 28. Parallel sessions share one GPU, and nothing says how to benchmark

- **Where:** the workflow's side sessions (several sessions started from
  one, in parallel), with a project whose checks include timing on the
  owner's machine (dreamfly's `--bench`); related to issues 9 and 26
  (parallel sessions).
- **What:** met on 2026-12-13 by cheaper-lattice, march-start-bounds and
  reprojection: three sessions ran `--bench --headless` at once, the
  timestamps measured each other's work (a build read 23 ms in one round,
  61 ms in the next) and a full A/B was lost. The sessions agreed a lock
  file in their shared notes folder (`lockf -k`/`flock`) only after the
  fact.
- **Meanwhile:** that ad hoc lock; only rounds run under it are quoted.
- **Possible fix:** a convention in the workflow for shared resources
  between parallel sessions (a lock file in the shared notes folder,
  named in the brief), or a project setting that marks benchmarks as
  exclusive.

### 29. Springer now refuses scripts, and `REFERENCES.md` says it does not

- **Where:** `tex/REFERENCES.md` §3, the "Springer" row ("Can be fetched
  directly; the abstract is in `id="Abs1-content"`").
- **What:** met on 2026-12-13 by `procedural-landscape` step 1 (roadmap
  4.1): `link.springer.com/article/10.1007/s003710050084` (Hart 1996,
  "Sphere tracing", the paper behind every ray-marching technique in the
  topic) answered a script with a "Client Challenge" page (a bot check)
  where item 1.1 had read the abstract the day before. Crossref has no
  abstract for it, and ADS (`scixplorer.org`) has no record. So the
  topic's central paper has no readable abstract and is left out.
- **Meanwhile:** listed as waiting for the owner (an abstract read in
  their browser, or a PDF of the paper). The owner then saved the paper's
  PDF (2026-12-13); added by `bib-add DOI=` (Crossref's record serves
  the fields) and annotated from the abstract in that PDF.
- **Possible fix:** mark Springer in §3 as refusing scripts (like
  ScienceDirect and ACM DL), and say what stands in when no listed source
  serves an abstract: the owner reads it in their browser and supplies
  it, recorded as the owner's.

### 30. A journal article without a DOI cannot be added

- **Where:** `bibtool` (`MANUAL=` kinds; `URL=` hosts), `tex/AGENTS.md`
  ("Manual entries").
- **What:** met on 2026-12-13 by `procedural-landscape` step 1: Jarzynski
  and Olano, "Hash Functions for GPU Rendering", JCGT 9(3), 2020, the
  source of dreamfly's PCG hash (`terrain.rs`). JCGT registers no DOIs.
  Its page serves the abstract (`paper.json`) and its own BibTeX
  (`bibtex.bib`) to scripts, but `URL=https://jcgt.org/…` is refused as
  an unknown host, and there is no `MANUAL=article` (the kinds are
  `inproceedings`, `phdthesis`, `mastersthesis`, `webpage`, `talk`,
  `incollection`); the refusal's message suggests only those.
- **Meanwhile:** listed as waiting; not worked around (it is not a web
  page).
- **Possible fix:** `MANUAL=article` (`JOURNAL=`, `VOLUME=`, `NUMBER=`,
  `PAGES=`) from the paper's PDF, or a JCGT source for `URL=` that reads
  `paper.json` as PMLR's page is read. (JCGT's BibTeX gives pages
  `20--38`, its `paper.json` `21-38`: a source would need a rule for
  which wins.)

### 31. A crate with no release tag cannot be pinned to the version the build uses

- **Where:** `bibtool` `URL=` with `TAG=`; `tex/AGENTS.md` ("A crate the
  build uses is pinned to its release").
- **What:** met on 2026-12-13 by `procedural-landscape` step 1:
  `pollster` 1.0.3 (`zesterer/pollster` has no tags at all) and `png`
  0.18.1 (`image-rs/image-png` tags stop at `v0.18.0-rc.3`). Without
  `TAG=`, `bib-add` pins the default branch's head (a commit that is not
  the built version) and prints the reminder to pin the release, which
  cannot be followed. There is no `COMMIT=` to pin the commit a release
  was cut from.
- **Meanwhile:** both left out and listed at first; the owner then chose
  not to cite them (2026-12-13), so nothing in dreamfly is blocked now.
  The gap stands for any crate cited later.
- **Possible fix:** `COMMIT=<sha>` with a note `Version <crate version>,
  commit <sha>, <date>` when the version comes from `Cargo.lock` and the
  commit from the crate's published `.cargo_vcs_info.json` (crates.io
  records the commit each release was packaged from).

### 32. A web page that serves scripts still waits for the owner to save it

- **Where:** `tex/AGENTS.md` ("Manual entries": "only with a local PDF
  of it (for a web page, one the owner saved from their browser)").
- **What:** met on 2026-12-13 by `procedural-landscape` step 1:
  Narkowicz's tone-mapping post (`knarkowicz.wordpress.com`), the GPU
  Gems 2 chapters on `developer.nvidia.com` and the WGSL specification
  on `w3.org` all answer scripts with 200, yet each entry must wait for
  the owner to save a PDF. The owner-saved PDF was designed for sites
  that refuse scripts (iquilezles.org, Shadertoy); applied to every page
  it makes the owner's list long (15 pages in this step, besides
  Bilodeau's slides) and leaves readable sources out of a reference
  list.
- **Meanwhile:** listed for the owner at first. **Decided in dreamfly**
  (owner, 2026-12-13: "Yes, if you can get a pdf from the page then we
  can use that."): a session may save the PDF of a page that answers
  scripts and whose `robots.txt` allows it, never for iquilezles.org or
  Shadertoy; recorded as dreamfly's own rule in `tex/WORKFLOW-project.md`
  ("Saving web pages as PDFs"), since the managed `tex/AGENTS.md` still
  says only the owner saves pages. The four pages above were then saved
  by the session (headless Chrome) and added. sally_workflow should
  offer the same rule to every project.
- **Possible fix:** for a page that answers scripts, let the session save
  the PDF itself (a headless print, kept under `build/`), named in the
  hand-over; keep the owner's copy for sites that refuse scripts.

### 33. Keys of organisation authors keep "The", and a title word stops at `_`

- **Where:** `bibtool`'s key derivation for a braced organisation author
  and for a title with an underscore.
- **What:** met on 2026-12-13 by `procedural-landscape` step 1:
  `thewinitcontributors2026winit` (`{The winit contributors}`),
  `therustprojectdevelopers2026log`, and `rustcliwg2026env` for
  `env\_logger` (the title word is cut at the escaped underscore). The
  keys follow the convention as written, but read poorly and are long;
  the rule for a title word skips leading articles, the rule for an
  organisation does not.
- **Meanwhile:** kept as derived.
- **Possible fix:** drop a leading article from an organisation's name
  in the key, and keep a title word whole across `\_`.

### 34. No rule for an author known by a handle outside Shadertoy

- **Where:** `tex/AGENTS.md` ("Manual entries": `AUTHOR=` as the page or
  slides show it) and the project's `STYLE-project.md` (a rule for
  Shadertoy user names only).
- **What:** met on 2026-12-13 by `procedural-landscape` step 1: the
  cone-marching slides (Revision 2012, the source of dreamfly's cone
  pre-pass) print their author only as `Seven/Fulcrum`, a demoscene
  handle and group. Added as `{Seven/Fulcrum}`, braced like a Shadertoy
  name; the key is `sevenfulcrum2012rendering`. The same slides are "the
  longer version of the presentation given at Revision 2012", which
  `howpublished = {Slides of a talk at …}` cannot say.
- **Meanwhile:** as above, named in the hand-over for the owner.
  **dreamfly's side closed** (owner, 2026-12-13: "Sounds good."):
  `tex/STYLE-project.md` ("Demoscene authors") cites a demoscene author
  by the handle the work shows, braced. The general rule, and the
  extended-slides wording, remain for sally_workflow.
- **Possible fix:** a sentence in AGENTS.md extending the braced-handle
  rule to any author the source names only by a handle, and an optional
  `howpublished` suffix for extended slides.

### 35. A reference list has no form for works it is waiting on

- **Where:** `tex/REFERENCES.md` §5 (the entry format) and §6, and
  `tex/WORKFLOW.md` stage 1 (failed fetches go in the hand-over and Step
  notes).
- **What:** met on 2026-12-13 by `procedural-landscape` step 1: about
  twenty works the topic needs wait on the owner's PDFs, an abstract or a
  `bibtool` change. The owner reviews the rendered PDF, where they do not
  appear, and a shard can cite only keys in the `.bib`. This list ends
  with a plain `description` of them (title and URL, no annotation).
- **Meanwhile:** that list, plus the hand-over and Step notes.
- **Possible fix:** a sanctioned "Works not yet added" subsection in §5,
  naming each work and what it waits for, never describing it.

### 36. `NOTES=` records the owner's notes but not the copy of the code read

- **Where:** `tex/REFERENCES.md` §1 (a shader's stand-in is "its
  description and code comments in the owner's copy") and `bibtool`'s
  `notessource`.
- **What:** met on 2026-12-13 by `procedural-landscape` step 1: the
  annotation of `lerrain2025cloudy` rests partly on the header comment of
  the owner's copy of its code (`prompts/example_1/source_code.txt`,
  gitignored), which the entry cannot record. The two also disagree: the
  page title in `NOTES.md` is "Cloudy Sunrise on Alps Lake", the code's
  header "Clouds over the Sea and Snowy Peaks".
- **Meanwhile:** named in the annotation and the hand-over; the entry
  uses the page title.
- **Possible fix:** say in §1 which copy is the entry's source and how
  the hand-over names the other.

### 37. `bib-add` fails at the first HTTP 429

- **Where:** `bibtool`'s fetch from doi.org.
- **What:** met on 2026-12-13 by `procedural-landscape` step 1: six
  `bib-add DOI=` in a row; the fourth (`10.1145/325165.325247`) failed
  with "HTTP 429 Too Many Requests" and succeeded when run again a few
  minutes later. A session that follows "if a fetch fails, record it and
  move on" literally drops the work.
- **Meanwhile:** run again by hand.
- **Possible fix:** honour `Retry-After` once, or say in the error that
  a 429 is a rate limit to retry, not a failed fetch.

### 38. A manual entry cannot be corrected or removed

- **Where:** `bibtool` (`bib-refresh` refuses manual entries; there is
  no remove command) and `tex/AGENTS.md` ("Never edit an entry by
  hand").
- **What:** met on 2026-12-13 by `procedural-landscape` step 1's review:
  the owner dropped `env_logger` from the citations, and a manual
  entry's field may need a fix once the owner answers (a talk title's
  case, `tcS3WD`'s access date). No tool removes an entry or rewrites a
  manual one, and editing `dreamfly.bib` by hand is forbidden.
- **Meanwhile:** the entries existed only in the open PR, so
  `dreamfly.bib` was reset to `main`'s and every kept entry added again
  with `bib-add` (Step notes). Once an entry is on `main`, there is no
  way.
- **Possible fix:** `bib-remove KEY=…` (refused while a shard cites the
  key) and `bib-refresh` for manual entries, taking the same arguments
  as `bib-add MANUAL=…` and printing what changes.

### 39. An Internet Archive timeout reads as "no snapshot"

- **Where:** `bibtool`'s URL check for manual entries (the Internet
  Archive's availability API).
- **What:** met on 2026-12-13 when `procedural-landscape` step 1 re-added
  Rainforest (`4ttSWf`): Shadertoy answered 403, and the availability API
  answered `"archived_snapshots": {}` with `"error": {"code":
  "timeout"}` several times over some minutes; `bibtool` reported "no
  snapshot with status 200" and refused, although the same call had found
  a 2025-08-30 snapshot hours before.
- **Meanwhile:** retried until the API answered (Step notes say how it
  ended).
- **Possible fix:** treat an `error` in the API's answer as "could not
  check", say so, and retry once, rather than as no snapshot.

### 40. A page printed by script keeps its cookie banner

- **Where:** dreamfly's rule for saving pages (`tex/WORKFLOW-project.md`)
  and, once offered upstream, sally_workflow's.
- **What:** met on 2026-12-13 by `procedural-landscape` step 1: NVIDIA's
  GPU Gems pages print with their cookie-consent banner over every page;
  the chapter's text is all there but interleaved with the banner's, and
  accepting cookies to hide it would go against the privacy default.
  SlideShare, the only host of Bilodeau's slides, answers scripts with a
  "Client Challenge" bot check, so those stay with the owner.
- **Meanwhile:** the PDFs kept as printed; fields read from their text.
- **Possible fix:** a print stylesheet or reader-mode step that hides
  fixed overlays, documented with the rule, without accepting anything.

### 41. A web page that shows several years has no rule for `YEAR=`

- **Where:** `tex/AGENTS.md` ("Manual entries": "`YEAR=` the year the
  page or slides show").
- **What:** met on 2026-12-13 by `procedural-landscape` step 1: iq's
  "domain repetition" article is headed "2008, 2013, 2023", a page first
  written and twice revised. `YEAR=` takes one year and no rule says
  which; the same step met a page showing none ("distance functions",
  which takes the access year, 2026, by the rule for that case).
- **Meanwhile:** `quilez2023domain` takes the latest year, the one the
  saved PDF's text dates from; named in the hand-over for the owner.
- **Possible fix:** a rule: the latest year a page shows, the version
  read; optionally a `note` for "first published <year>".

### 42. A video on a members-only host has no field rule

- **Where:** `tex/REFERENCES.md` §3 (the hosts table: YouTube and
  Bilibili only) and dreamfly's video footnote form
  (`tex/STYLE-project.md`: title, channel, platform, upload year, URL).
- **What:** met on 2026-12-14 by the step that names the code's sources
  by key (roadmap step 4's tick): Bilodeau's GDC 2014 talk is a recording
  on GDC Vault, members-only. Its page answers a script (HTTP 200, with
  a "logged out" notice) and shows title, speaker and company, and the
  event in its tags, but no channel and no upload date, so the
  footnote's "channel" and "upload year" fields have no source there.
- **Meanwhile:** the code's comments give what the page shows (title,
  speaker, AMD, GDC Vault, GDC 2014); the long form's footnote will
  need the owner's word on the fields.
- **Possible fix:** a row for conference vaults (GDC Vault, SIGGRAPH's
  on-demand pages) in §3, and a footnote form for a talk recording:
  speaker, event and year in place of channel and upload year.
- **Met again** (2026-12-14, the long form of `procedural-landscape`):
  the footnote is written with what the page shows (title, speaker,
  AMD, GDC Vault, GDC 2014, URL; re-read by script that day), and its
  missing fields are put to the owner in the hand-over.

### 43. chktex's warning 12 fires on a sentence that starts with a command

- **Where:** `tex/.chktexrc` (managed) and `make check-shard`, at the
  long form of `procedural-landscape` (2026-12-14, roadmap item 5.1).
- **What:** chktex reports "Interword spacing (`\ `) should perhaps be
  used" (warning 12) after a full stop followed on the same line by a
  sentence that opens with a command (`\citet{…}`, `\emph{…}`) or a
  lower-case word (a name such as "dreamfly"): it takes the full stop
  for an abbreviation's. Six such sentences in one long form; none is an
  abbreviation. `tex/STYLE.md` §8 lists the idioms chktex catches but not
  this false positive, and a `% chktex 12` per line would be noise.
- **Meanwhile:** each such sentence starts on a new line of the source,
  which chktex does not flag and LaTeX sets the same.
- **Possible fix:** a line in STYLE.md §8 ("start a sentence that opens
  with a command or a lower-case word on a new line"), or tune warning
  12 in `.chktexrc`.

### 44. No form for citing where a number of our own was measured

- **Where:** `tex/STYLE.md` §6 ("No performance claims or numbers that
  were not measured") and `tex/WORKFLOW.md` stage 3, at the long form of
  `procedural-landscape` (2026-12-14).
- **What:** a design write-up's numbers are measured by the project
  (frame times, test counts), and recorded in a proposal's Step notes,
  not in any work the bibliography can hold. Nothing says how a shard
  names where each was measured, so a reviewer can check it, while the
  reader of the paper sees only the measurement's conditions.
- **Meanwhile:** each number's paragraph states its conditions (machine,
  headless or windowed, paired runs) in prose, and a `%` comment beside
  it names the proposal and Step note it comes from; the shard's header
  comment says so.
- **Possible fix:** make that the rule in STYLE.md §6 (a `%` comment
  naming the design doc and section for each measured number), and have
  the independent read check it.

### 45. `check-shard` passes prose deleted by a `%` on its line

- **Where:** `make check-shard` (managed `tex/Makefile`), at the long
  form of `procedural-landscape` (2026-12-14, PR #18's review).
- **What:** a `%` comment added at the end of a prose line, with the
  rest of that line's prose after it, silently removes that prose from
  the PDF. The shard still compiles, chktex is silent and no reference
  breaks, so three sentence fragments went missing in one long form and
  only a reader comparing the PDF with the source caught them.
- **Meanwhile:** every comment sits on a line of its own; a grep for an
  unescaped `%` after text on a line lists the rest (here, one
  intentional `% chktex 8`).
- **Possible fix:** a check-shard lint that flags an unescaped `%`
  after non-blank text unless what follows is `% chktex N`, or a
  STYLE.md rule that comments go on their own lines.

## Expected, not yet met

None now: the talks, videos and books expected here were met by item 1.1
of `mvp-roadmap.md` (2026-12-13; a talk tried with its slides PDF) and
are issues 11 and 12.

## Fixed

Marked in place above, each with its sally_workflow commit:

- Fixed: 6, 11, 13, 14, 15 (sally_workflow `88b6f59`, `da8a549`,
  `a9952fa`; synced by dreamfly #9, 2026-12-13); 18 (sally_workflow
  `b6f4ed0`; synced by dreamfly #20, 2026-12-14).
- Partly fixed: 12 (guide only), 16, 19, 20 (what remains is said in
  each).

## Met at the short form of `procedural-landscape` (2026-12-14)

Appended at the end, not among the numbered issues above, because a
sync session edits this file at the same time; move them up when the
two merge.

### 46. `arxiv-smoke` and the `tex` CI job cover only the template document

- **Where:** `tex/Makefile` (`ARXIV_DOC := example-acm`) and the common
  `tex` job of `tools/workflow/ci.py` (both managed), at the report
  document `tex/docs/report/` (roadmap item 6.1).
- **What:** `make check` finds every `docs/*/main.tex`, but `make
  arxiv-smoke`, which `ci.py` runs, flattens only `example-acm`. A
  project's real document, the one that will be bundled, is smoke-tested
  only when someone runs `make arxiv-smoke/<document>` by hand. Nothing
  says where a project registers its documents, because there is no such
  place.
- **Meanwhile:** the step session ran `make -C tex arxiv-smoke/report` by
  hand and says so in its hand-over.
- **Possible fix:** `arxiv-smoke` runs every non-template document (or a
  list in `workflow.json`), and `tex/AGENTS.md` says so.

### 47. The short form's length has no stated measure

- **Where:** `tex/WORKFLOW.md` stage 4 ("state the measured length
  (columns of `acmart`)"), at the short form of `procedural-landscape`.
- **What:** the owner's target is in pages (6–7, under 8 without
  citations), the guide's measure is columns, and neither says whether
  figures, floats and the reference list count, nor how to measure while
  figures are still missing. A session can report "6 pages" for a text
  that is 5 pages of prose plus references.
- **Meanwhile:** the hand-over gives the page and column where the text
  ends (references not counted), the total with references, and an
  estimate of what the planned figures add.
- **Possible fix:** stage 4 names the measure: pages of the built
  document from the first page to the end of the text, citations not
  counted, with figure placeholders at their planned size.

### 48. An overfull box without a location

- **Where:** `tex/overfull.awk` (managed), at `check-doc DOC=report`.
- **What:** `Overfull \vbox (1.152pt too high) has occurred while
  \output is active` is listed as `?:?:`, with no file or line, so a
  `STRICT=1` build would fail on a box nobody can find from the report.
- **Meanwhile:** left as it is; it passes without `STRICT=1`.
- **Possible fix:** for a box met in the output routine, name the page
  (`[<n>]` in the log) instead of `?:?`.

Met again: issue 43 (chktex warning 12, five sentences of the short form
that start with a command or "dreamfly"; each now starts its own source
line).

### 49. The teaser's template is named but not there

**Resolved here** (2026-12-14, PR #21; owner: "I approve your
recomemdations for the questions."): dreamfly's own
`tex/docs/example-acm/main.tex` now has the commented teaser block of
sally_workflow's seed (`seed/tex/docs/example-acm/main.tex` at
`b6f4ed0`), between the abstract and `\maketitle`. For sally_workflow:
the seed places it after the abstract, but `tex/AGENTS.md` says only
"before `\maketitle`"; the guide could say "after the abstract and
keywords" too, and projects seeded before `b6f4ed0` keep a template
without the block until they copy it, as dreamfly did.

- **Where:** `tex/AGENTS.md` ("Topic files", the teaser: "`docs/example-acm/main.tex`
  shows where it goes"), at the report's figures (2026-12-14, after the
  sync of issue 18 by dreamfly PR #20).
- **What:** `docs/example-acm/main.tex` has no `teaserfigure`, so it shows
  nothing about where a teaser goes. The template is the project's own,
  not managed, so a sync cannot add one; and nothing says whether the
  teaser goes before or after the abstract and keywords (`acmart` sets it
  under the authors either way).
- **Meanwhile:** the report puts its teaser after the keywords and just
  before `\maketitle`, with a comment naming the topic.
- **Possible fix:** sally_workflow's seeded `example-acm` gains a
  placeholder teaser (labelled for the `example` topic), and the guide
  says "after the abstract and keywords, before `\maketitle`"; dreamfly's
  copy is then updated to match.

## Met at the report's figures proposal (2026-12-14)

Appended at the end, as the section above is; move them up with it.

### 50. No figure pipeline: where generated figures live, and how they are checked

- **Where:** `tex/AGENTS.md` ("Figure placeholders", "arXiv smoke
  test"), `preamble/dreamfly.sty` (`\figureplaceholder`, "until a figure
  pipeline exists"), and the seeded root `AGENTS.md` ("generated output
  goes to the repo-root `build/`"), at
  `design_docs/proposals/report-figures.md`.
- **What:** the guides say how a figure is a placeholder, but nothing
  about how it stops being one. Two rules meet with nothing between them:
  generated output goes to `build/`, and a document's graphics must be
  inside `tex/` for `arxiv-smoke`. A figure generated from the project's
  code (data, a plot, a rendered frame) is both. Nothing says whether it
  is committed, where under `tex/` it goes, how its provenance is
  recorded, whether a non-shard `.tex` file (a drawing `\input` by both
  forms) may live under `tex/`, or how a check proves a committed figure
  still matches the code.
- **Meanwhile:** report-figures.md proposes, for dreamfly only, generated
  files committed under `tex/figures/<topic>/` with a `manifest.json`,
  hand-written drawing files beside them, and a project CI job that
  regenerates the derived ones and compares; it asks the owner (its
  Open question 2).
- **Possible fix:** a "Figures" section in `tex/AGENTS.md`: a
  `tex/figures/<topic>/` directory, generated files committed with a
  header naming their command, a provenance file, and a project CI job
  for regeneration; the root `AGENTS.md` seed names the exception.

### 51. `arxiv-smoke` copies only `\includegraphics` files

- **Where:** `tex/Makefile`, `arxiv-smoke` (`latexpand --show-graphics`),
  at report-figures.md.
- **What:** the bundle gets the flattened `main.tex`, the preamble's
  `.sty` files and the graphics latexpand lists. A file read any other
  way, such as a pgfplots `\addplot table {figures/x.csv}` or
  `\pgfplotstableread{file}`, is not copied, so the bundle's compile
  fails on a missing file that `check-doc` found. Nothing in the guide
  says so.
- **Meanwhile:** report-figures.md writes pgfplots data inline, as
  `\pgfplotstableread{…}` inside generated `.tex` files that are
  `\input` (and so flattened).
- **Possible fix:** say in `tex/AGENTS.md` that data a figure reads must
  be `\input` or inline; or have `arxiv-smoke` also copy the files the
  log's `(./…)` lines show were opened under `tex/`.

### 52. A `.tex` file outside `shards/` and `docs/` is never linted

- **Where:** `tex/Makefile` (`SHARDS` is `shards/*/*.tex`; `check-shard`
  and `check-doc` run `chktex -I0`, which does not follow `\input`), at
  report-figures.md step 1 (2026-12-14).
- **What:** a figure's hand-written drawing file,
  `tex/figures/<topic>/<name>.tex`, is `\input` by shards and compiled
  by every check, but no check runs `chktex` on it: `-I0` stops at the
  shard's `\input`, and the file is neither a shard nor a document. A
  chktex warning in it would pass every check.
- **Meanwhile:** run by hand at step 1 (`cd tex && chktex -q -I0 -l
  .chktexrc figures/procedural-landscape/octaves.tex`: nothing reported).
  The generated `-data.tex` files are numbers only and need no lint.
- **Possible fix:** with issue 50's "Figures" section, have `make check`
  lint the hand-written files under `tex/figures/` (all but
  `*-data.tex`), as it lints shards.

### 53. `ci.py` shows nothing of a passing job's warnings

- **Where:** `tools/workflow/ci.py` (`run_job` writes a job's output to
  `build/ci/<job>.log`; the summary prints only `pass` or `FAIL` and, on
  failure, the log's tail), at report-figures.md step 4 (2026-12-14).
- **What:** a project job may need to warn without failing. dreamfly's
  `figures` job reports the rendered teaser **stale** when its inputs
  changed since its commit, a warning and not a failure by the owner's
  decision (report-figures.md, Decisions, Q6), and the hand-over is to
  say so. Under `ci.py` the warning goes only to
  `build/ci/figures.log`: the run prints `figures pass`, and nothing
  tells the session or the owner to look.
- **Meanwhile:** the `figures` job prints `warning: … is stale` on
  stderr; a session that changes the renderer reads
  `build/ci/figures.log` (or runs `cargo run --release -- --figures
  --check tex/figures` itself) and names a stale figure in its
  hand-over. `crates/dreamfly/AGENTS.md` and `tex/WORKFLOW-project.md`
  say so.
- **Possible fix:** `ci.py` greps a passing job's log for lines that
  start with `warning:` and prints them under the job's `pass` line (and
  counts them in the summary line), so a warning reaches the PR's
  summary line too.
