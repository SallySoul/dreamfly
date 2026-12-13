# Citing web pages, shaders, talks and pinned software with `bibtool`

- **Status:** Proposed (2026-12-13)
- **Author(s):** Russell Bentley (owner); first draft by Claude
- **Created:** 2026-12-13
- **Last updated:** 2026-12-13
- **Related:** item 2.1 of [mvp-roadmap.md](mvp-roadmap.md), which it
  answers; built by item 3.1 (in sally_workflow, then a sync here);
  findings in
  [reference-sources-investigation.md](reference-sources-investigation.md)
  (item 1.1); [sally_workflow-issues.md](../reports/sally_workflow-issues.md)
  (issues 6, 7, 11–16); the managed `tools/bibtool/bibtool.py`,
  `tex/REFERENCES.md`, `tex/AGENTS.md` ("Bibliography"), `tex/Makefile`,
  `tex/bib/workflow-plainnat.bst`; original request:
  [prompts/mvp.md](../../prompts/mvp.md) and the owner's decisions of
  2026-12-13 (below)

## Decisions

Copied from the roadmap's Decisions table (the owner's words), plus the
one recorded with this proposal. Nothing below them is decided.

| Date | Decision | Where it applies |
|---|---|---|
| 2026-12-12 | The report is set as a SIGGRAPH paper (`acmart`, `acmtog`). | Entry fields must print under `ACM-Reference-Format` as well as `workflow-plainnat` |
| 2026-12-13 | Primary sources first: "A priority when building references is that we have a primary source that's available." A web page is cited from a PDF of it that the owner saves, used as the entry's `--pdf` copy. Confirmed by the owner, 2026-12-13: "Those decisions make sense to me." | Web pages, shaders, talks |
| 2026-12-13 | Talks and slides are cited when they are a primary source; videos are not cited as primary sources. The owner leans towards noting a relevant video in a footnote ("Maybe we can note relevant videos in a footnote?"); how is a question for 2.1. The footnote stays a leaning. | Talks; videos |
| 2026-12-13 | Software is cited by its GitHub or GitLab repository by preference, crates.io only where no repository serves ("a rule of thumb more than an absolute"). | Software |
| 2026-12-13 | "You have my permission to download pdfs, or ask for it when you need it." (owner). | Trials (Validation) |
| 2026-12-13 | Where item 2.1's proposal lives: "Let's handle those proposals here in dreamfly." (owner). Recorded in the roadmap's Decisions. | This document's home; its code is made in sally_workflow (roadmap, item 3.1) |

## Summary

`bibtool` cannot add dreamfly's core sources: iquilezles.org articles,
Shadertoy shaders and talks (investigation, "Findings table"). This
proposal adds three manual kinds to `bibtool add`, `webpage`, `shader`
and `talk`, each a `@misc` entry built from the owner's saved PDF, with a
fixed `howpublished` that names the kind, an access date, and a URL check
that falls back to the Internet Archive when the site refuses scripts.
It pins software to a release tag, proposes a footnote form for videos
outside the bibliography, and names the smaller fixes (books, Eurographics
DOIs, the unknown-host message, a scratch `BIB=`). The code is item 3.1,
in sally_workflow.

## Context and motivation

What `bibtool` does today (sally_workflow `5391a60`, `workflow.lock`),
from its code in `tools/bibtool/bibtool.py`:

- **Sources.** `cmd_add` takes exactly one of `--doi`, `--arxiv` and
  `--url`, or hands `--manual` to `cmd_add_manual`. A fetched `--url` is a PMLR page (`is_pmlr_url`) or a forge
  repository (`parse_forge_url`); any other host raises `unknown host …:
  bibtool fetches software entries from GitHub and from these GitLab
  instances only …`, which names adding a GitLab host as the remedy.
- **Manual entries.** `manual_entry` accepts only `MANUAL_TYPES`
  (`inproceedings`, `phdthesis`, `mastersthesis`), requires `--pdf`, and
  checks the URL with `check_manual_url`: a handle through the Handle
  System's API, anything else through `probe`, a GET that must answer 2xx.
  iquilezles.org answers scripts 404 (investigation, "Measured: reading
  the text"; re-checked 2026-12-13 for `…/articles/fbm/` with
  `workflow.json`'s user agent: 404), so a manual entry for one of its
  pages fails there even when it gets past the type.
- **Software.** `fetch_url` → `_github_repo` / `_gitlab_repo` pins the
  head of the default branch; `software_entry` writes `@misc` with
  `note = {Commit <sha>, <date>}`. There is no way to pin a tag.
- **Check.** `check_bib` is offline. A manual entry is one with
  `pdfsource` and no `doi`, `eprint` or PMLR `url` (`is_manual`);
  `manual_problems` requires one of `MANUAL_TYPES` with exactly its
  fields. Software entries' `note` is not checked.
- **Corrections.** `apply_corrections` applies the project's table
  (`tex/bib/corrections.json`, empty today) to a DOI entry before its key
  is derived (`_prepare` runs before `derive_key` in `add_entry`); a row
  with `"fetched": null` adds a missing field. Each row needs the owner's
  agreement (`tex/AGENTS.md`).
- **Styles.** Shards build with `workflow-plainnat`, whose `misc`
  prints author, title, `howpublished`, date, ISSN, URL and `note`, and
  ignores `journal`. The report (`acmtog`) uses TeX Live's
  `ACM-Reference-Format.bst`, whose `misc` prints author, year, title,
  `howpublished`, URL (with `lastaccessed` as "Retrieved … from", if
  given) and `note`. Neither prints `urldate`. So a field meant for the
  reader must be one both print: `howpublished`, `url`, `note`.

What fails, by kind, with counts (investigation, "Findings table"):
iquilezles.org articles (12–17 likely cited) and Shadertoy shaders (3–6)
cannot be added at all; talks (1–3) only as a false `@inproceedings`;
GitHub software (6–7) is pinned to an unreleased commit; books, chapters
(1–3 each) and Eurographics papers (1–3) arrive with faults.

New in this proposal (measured 2026-12-13 with `curl` and `workflow.json`'s
user agent): the Internet Archive's availability API,
`https://archive.org/wayback/available?url=<url>`, answers scripts with
a snapshot of status 200 for `https://iquilezles.org/articles/fbm/`
(2026-12-07), `…/articles/morenoise/` (2026-12-07) and
`https://www.shadertoy.com/view/4ttSWf` (2025-08-30), and an empty
`archived_snapshots` for a made-up page on iquilezles.org. That gives a
URL check that does not need the site to answer a script.

## Goals

- **G1.** `make -C tex bib-add MANUAL=webpage PDF=<owner's saved fbm.pdf>
  AUTHOR=… TITLE=… YEAR=2019 ACCESSED=… URL=https://iquilezles.org/articles/fbm/`
  adds an entry to a scratch `.bib` under `build/`, and `bibtool check`
  passes on it, while iquilezles.org still answers scripts 404.
- **G2.** The same for a Shadertoy shader (`MANUAL=shader`, `4ttSWf`)
  from the owner's saved PDF of its page, while Shadertoy answers 403.
- **G3.** iq's NVSCENE 2008 slides added as `MANUAL=talk`, printed in
  both styles with words that say it is a talk's slides.
- **G4.** `bib-add URL=https://github.com/gfx-rs/wgpu TAG=v31.0.1` pins
  commit `c1581b3…` (the tag the investigation found for wgpu 31.0.1).
- **G5.** `bib-add DOI=10.2312/stag.20141233` writes `@inproceedings`
  with the venue as `booktitle`, printed by both styles.
- **G6.** Each fix has unit tests in sally_workflow that run offline
  (fixtures), and `python3 tools/workflow/ci.py` passes here after the
  sync.

## Non-goals

- Citing videos as primary sources (owner, 2026-12-13).
- crates.io as a source of entries: the repository is preferred (owner);
  crates.io may only be read to find a repository or a tag (option S3).
- Reading Shadertoy, Bilibili or any site past its bot check, by script
  or browser; the owner's own browser and saved copy stand in.
- A general web-page fetcher: nothing is scraped from a page to fill a
  field; every field of a manual kind is read from the owner's PDF (or a
  named page), as for today's manual entries.
- Archiving pages (submitting them to the Internet Archive): `bibtool`
  only asks whether a snapshot exists.
- The edits themselves to managed files: they are item 3.1's, made in
  sally_workflow (Invariants).

## Design

### Overview

| Kind | How it is added | Type | Kind marker (`howpublished`) | URL check | Stands in for the abstract (`REFERENCES.md` §1) |
|---|---|---|---|---|---|
| Web page | `MANUAL=webpage` + saved PDF | `@misc` | `Web page` | GET, then the Internet Archive | The page's own text, in the saved PDF |
| Shadertoy shader | `MANUAL=shader` + saved PDF of its page | `@misc` | `Shadertoy shader` | Shape `www.shadertoy.com/view/<id>`; GET, then the Internet Archive | The shader's description and code comments, in the owner's copy |
| Talk, slides | `MANUAL=talk` + slides PDF | `@misc` | `Slides of a talk at <event>` | GET, then the Internet Archive | The slides |
| Video | Not an entry: a footnote (options V1–V4) | — | — | — | Not annotated |
| Software | `URL=<repository> TAG=<tag>` | `@misc` | — (unchanged) | The forge's API resolves the tag | The README at the tag |
| Online chapter without DOI | `MANUAL=incollection` + saved PDF | `@incollection` | — | GET, then the Internet Archive | The chapter's introduction |
| Book, chapter with DOI | `DOI=` + corrections table rows | `@book`, `@incollection` | — | — | Publisher's description and contents; a chapter's introduction when at hand |
| Eurographics (DataCite) | `DOI=`, mapped | `@inproceedings` | — | — | The abstract on the diglib page (unchanged) |

### W. A web page from the owner's saved PDF

**Command** (new Make variables `ACCESSED=`, `EVENT=`, `TAG=`; the rest
exist):

```sh
make -C tex bib-add MANUAL=webpage PDF=<saved page.pdf> \
  AUTHOR='Quilez, Inigo' TITLE='{fBM}' YEAR=2019 ACCESSED=2026-12-13 \
  URL=https://iquilezles.org/articles/fbm/
```

**Entry written** (illustrative values):

```bibtex
@misc{quilez2019fbm,
  author       = {Quilez, Inigo},
  title        = {{fBM}},
  pdfsource    = {fbm.pdf},
  howpublished = {Web page},
  year         = {2019},
  url          = {https://iquilezles.org/articles/fbm/},
  note         = {Accessed 2026-12-13},
}
```

**Fields and where each comes from.**

- `author`: as the page shows it, read from the saved PDF; if the PDF does
  not print one, from a page the PR names (the site's about or home
  page), as today's manual entries allow (`tex/AGENTS.md`, "Manual
  entries"). A site with no personal author takes a braced organisation
  name (`{The Khronos Group}`), as software entries do. The investigation
  found iquilezles.org's articles show "no author line besides the site"
  (Findings, "Read"); the browser pane read `meta author` = Inigo Quilez.
  Whether a `<meta>` tag counts as "a page the PR names" is open
  question Q4.
- `title`, `year`: as the page's heading shows them ("fBM - 2019"). The
  year is the page's own; a page with none is refused (there is no
  undated form, so the key stays `<surname><year><word>`). Q5 asks
  whether the access year may stand in.
- `howpublished`: fixed `Web page`, written by `bibtool`, never given.
  It is the kind marker: it prints in both styles and is what `check`
  reads (below).
- `url`: the page's canonical URL as the browser showed it when saved
  (`…/fbm/`, with its trailing slash: `/articles/fbm` redirects there).
- `note`: `Accessed YYYY-MM-DD`, from `ACCESSED=`: the day the owner
  saved the PDF. Options for this field are A1–A3 below.
- `pdfsource`: the PDF's basename, as for every manual entry (`check_pdf`).
  The PDF itself stays out of git (in `build/refs/pdf/` or the owner's own
  folder).

**The URL check** (`check_manual_url`, changed). Options:

| Option | How | For | Against |
|---|---|---|---|
| U1 | GET as today; refuse on failure | No change | Refuses every iquilezles.org page (404) and every shader (403): the kinds this proposal exists for |
| **U2 (recommended)** | GET first; if it fails with an HTTP status (not a network error), ask the Internet Archive's availability API; accept a snapshot with status 200, print its date and address; refuse otherwise, saying both answers | Works for both sites today (measured above); a page that never existed has no snapshot; one more host, read-only, no key; testable with a stub fetcher | A third party; a snapshot proves the URL existed, not that the saved PDF matches it (the PDF and the owner's reading do that, as for every manual entry); sends cited, public URLs to archive.org |
| U3 | Read the URL from the saved PDF's text (browsers print it in the page footer) | Ties the PDF to the URL | `bibtool` is standard library only and cannot read PDF text without `pdftotext`; browsers' footers are optional and differ |
| U4 | An owner flag, `URL_SEEN=1`, records that the owner opened it in a browser | No network | No check at all; reads as a workaround (roadmap invariant: "no source is worked around") |

With U2, a refusal says what the owner can do: open the page in a
browser, and if it exists but has no snapshot, save it with the Internet
Archive's "Save Page Now" by hand (a human action, not `bibtool`'s), then
run `bib-add` again. The archive's answer is printed, not written into
the entry (option A3 would write it).

**The access date.** Options:

| Option | Field | Prints in `workflow-plainnat` | Prints in `ACM-Reference-Format` |
|---|---|---|---|
| **A1 (recommended)** | `note = {Accessed 2026-12-13}` | Yes | Yes |
| A2 | `lastaccessed = {2026-12-13}` (acmart's field) | Only after a change to the managed `.bst` | Yes, as "Retrieved 2026-12-13 from <url>" |
| A3 | A1, plus the snapshot's address: `note = {Accessed 2026-12-13; archived at <snapshot url>}` | Yes | Yes |

A1 needs no style change and `check` can verify its form. A2 is the more
semantic field but makes the two styles disagree until the `.bst` follows.
A3 gives a reader a copy that does not change, at the cost of a long
note; the owner may prefer it for pages that are revised (iq updates his
articles).

### S. A Shadertoy shader from the owner's copy

The owner's browser can read Shadertoy (the owner read both reference
shaders, `prompts/example_*/NOTES.md`); scripts, the API and the browser
pane cannot (403, issue 6). So the owner's saved copy is the source.

```sh
make -C tex bib-add MANUAL=shader PDF=<saved 4ttSWf page.pdf> \
  AUTHOR='Quilez, Inigo' TITLE='Rainforest' YEAR=<year the page shows> \
  ACCESSED=2026-12-13 URL=https://www.shadertoy.com/view/4ttSWf
```

writes `@misc` with `howpublished = {Shadertoy shader}` and the same
fields as a web page. Differences:

- `url` must have the shape `https://www.shadertoy.com/view/<id>` (an id
  of letters and digits); `bibtool` rewrites `shadertoy.com` without
  `www.` and refuses any other path, so duplicates are caught by `check`'s
  existing URL comparison.
- `year`: the date the page shows for the shader. **Not verified here**
  which date Shadertoy shows (created or last edited); item 3.1 reads it
  from the owner's copy and the guide says which one.
- `author`: Shadertoy shows a user name (`iq`). Options: (a) the user
  name, braced (`{iq}`, key `iq<year><word>`); (b) **recommended**: the
  person's name when a page the PR names ties the account to them (iq's
  own site links his Shadertoy profile, to be confirmed at 3.1), else
  (a). Q6.
- **The owner's copy.** A PDF of the shader's page saved from the owner's
  browser (title, author, date, tags, description, the code panel), used
  as `--pdf`. The `prompts/example_*/NOTES.md` form (title, author, date,
  licence, description, in the owner's words) is a companion, not a
  substitute: `--pdf` needs a PDF, and Q7 asks whether a notes file may
  back an entry instead.

**Licence decides what is committed.** The roadmap's invariant stands:
"No code from the reference shaders, or from any shader whose license we
do not hold, enters the repository". By default:

| Thing | Committed? |
|---|---|
| The `.bib` entry (bibliographic facts) | Yes |
| The owner's notes (`NOTES.md` form: facts and the owner's own words, short quotes at most) | Yes |
| The saved PDF of the page | Never: `build/` or the owner's folder, like every PDF (`pdfsource` keeps only the basename) |
| The shader's code, its frames, a recording | Only if its stated licence lets a public repository redistribute it **and** the owner agrees for that shader; otherwise never (`.gitignore` already keeps `prompts/example_*/*.txt` and `*.png` out) |

`bibtool` does not record the licence: it is not citation data. The
annotation's hand-over (`REFERENCES.md` §6) names it, and the notes file
holds it. A shader that states no licence is treated as one we do not
hold (what Shadertoy's terms say by default was not checked here).

**nimitz's cloud method** cannot be identified while Shadertoy refuses
(investigation, "Inferred"); clouds are outside the MVP, so nothing here
depends on it.

### T. A talk, from its slides

```sh
make -C tex bib-add MANUAL=talk PDF=build/refs/pdf/rwwtt.pdf \
  AUTHOR='Quilez, Iñigo' \
  TITLE='Rendering Worlds with Two Triangles with Raytracing on the {GPU} in 4096 Bytes' \
  EVENT='NVSCENE 08' YEAR=2008 ACCESSED=2026-12-13 \
  URL=https://iquilezles.org/articles/nvscene2008/rwwtt.pdf
```

writes `@misc` with `howpublished = {Slides of a talk at NVSCENE 08}`
(from `EVENT=`), optional `month` (`MONTH=aug`, a BibTeX macro, checked
as today), `url` (the slides, or the event's page for them), `note`
(access date), `pdfsource`. Under `workflow-plainnat` it prints roughly
"Iñigo Quilez. Rendering Worlds with Two Triangles … Slides of a talk at
NVSCENE 08, 2008. URL …. Accessed 2026-12-13." (not built here; item 3.1
builds it, Validation).

- A talk is cited from its slides (or published notes) only: those are
  the primary source (owner, 2026-12-13). A talk known only as a
  recording is a video (V below).
- A talk with a DOI (some SIGGRAPH courses) goes through `DOI=` as today.
- A title spread over several lines of the title slide is joined, as the
  investigation did by hand; the guide says so, and that the words and
  their order stay the slide's.
- Options for the type: **T1 (recommended)** `@misc` + `howpublished`, as
  above, which both styles print; T2 `@unpublished` + `note`, which both
  styles have but which reads as "not published" for public slides; T3
  biblatex's `@online` / acmart's `@presentation`-like types, which
  `workflow-plainnat` would print as `misc` (its `default.type`) and
  `ACM-Reference-Format` as `manual`, so the two styles differ.

### V. Videos in a footnote (options; the owner's leaning, not decided)

Videos are not cited as primary sources (owner). The owner leans towards
noting a relevant video in a footnote. Ways to do it:

| Option | What the text holds | Fields from | Checked by | Cost |
|---|---|---|---|---|
| V1 | Nothing: mention the video only in the hand-over or the notes | — | — | None; the reader never sees it |
| **V2 (recommended for the MVP)** | A hand-written footnote: `\footnote{Video: \emph{I painted a Landscape with Mathematics}, Inigo Quilez on YouTube, 2022, \url{https://www.youtube.com/watch?v=BFld4EBO2RE}.}` | The video's page, read when it is written (YouTube's oEmbed and page JSON are readable by script, investigation); the shard's hand-over names what was read, as `REFERENCES.md` §5 does for reading past an abstract | The owner's review; chktex as for any text | No tool change; one or two videos (investigation: 1–2) |
| V3 | A macro in the managed `dreamfly.sty`, `\videonote{title}{channel}{platform}{date}{url}`, so every video footnote has one form | As V2 | A lint could find footnotes with a video URL not written through it | A managed-file change for 1–2 uses |
| V4 | A second data file of videos (`tex/bib/videos.json`), filled by a new `bibtool video add URL=` from YouTube's oEmbed, printed by `\videonote{key}` | Fetched, never from memory | `bibtool check` | The most machinery: a new source, a new file, a new macro |

Platform choice: when a video is on YouTube and Bilibili (the Rainforest
making-of), cite the YouTube one: it is readable by script, and its title
is in English, while Bilibili's (用数学画风景) cannot be set by pdfLaTeX
(investigation; issue 11). A video only on Bilibili would need its title
translated in brackets, read in the owner's browser.

### P. Software pinned to the release the build uses

```sh
make -C tex bib-add URL=https://github.com/gfx-rs/wgpu TAG=v31.0.1 \
  AUTHOR='{The wgpu Developers}'      # AUTHOR= only as today, from the owner
```

- **`TAG=`** (`--tag`): `bibtool` resolves the tag through the forge's API
  (GitHub: `/repos/<owner>/<repo>/commits/<tag>`; GitLab:
  `/projects/<path>/repository/tags/<tag>`), refuses an unknown tag, and
  pins that commit. `note = {Version <tag>, commit <sha>, <date>}`; the
  `year` (and so the key) is the tagged commit's (or `CITATION.cff`'s
  `date-released` at that commit, as today). Without `TAG=` the default
  branch's head is pinned as today, and `add` prints a reminder that a
  crate the build uses should be pinned to its release.
- **Which tag**: the version comes from `Cargo.lock` (the release the
  build uses, once item 3.2 adds it); the tag's name differs by project
  (`v31.0.1`; workspaces often tag `<crate>-v<version>`). Options:
  **S1 (recommended)** the session reads the version in `Cargo.lock`,
  finds the tag in the repository's tag list, and passes `TAG=`; `bibtool`
  checks the tag exists. S2 `CRATE=wgpu` with `Cargo.lock`'s path:
  `bibtool` reads the version, asks crates.io's API for the repository,
  and tries the usual tag names, refusing if none or several match. S3
  as S2, but pins the commit crates.io's package records
  (`.cargo_vcs_info.json` in the published `.crate`), which is exactly
  what was built, even when untagged; needs downloading and unpacking the
  `.crate` (`tarfile`, standard library). S2 and S3 read crates.io only to
  find the repository and commit; the entry still cites the repository
  (owner, 2026-12-13).
- **Keeping it current**: `check` stays offline and cannot see
  `Cargo.lock`. Option: a later `check --cargo-lock` comparing each pinned
  version with the lock file (Q9). Until then, a dependency bump that
  changes a cited crate's version re-adds its entry (a new `bib-add` with
  the new `TAG=`; `bib-refresh` refuses software entries today).
- **Organisation authors** (issue 14): unchanged; the owner gives
  `AUTHOR=` when the forge owner's name is not the authors. Option: read
  the `authors` of `Cargo.toml` at the tag as a fetched source (many crates
  leave it empty). Q8.
- **crates.io-only crates**: the owner's rule of thumb allows crates.io
  where no repository serves; none of the planned crates is such a case
  (investigation). Not designed here; refused with the new message (X).

### B. Books and chapters (issue 12)

- **Missing `edition`, `editor`, a wrongly split name** in a DOI record:
  use the project's **corrections table**, which exists today
  (`apply_corrections`): a row with `"fetched": null` adds `edition`; a
  row on `author` re-splits `Kenton Musgrave, F.` as `Musgrave, F.
  Kenton`, and the key is derived after it. Each row names its source
  (the publisher's page, the book's front matter) and needs the owner's
  agreement. **No code change**, only a guide change (`REFERENCES.md` §4
  points to it for books). Option B2: `EDITION=`/`EDITOR=` overrides on
  `DOI=` book records backed by `PDF=` of the front matter; rejected for
  now (a new override for a case the table covers).
- **Book chapters online without a DOI** (GPU Gems 3 on
  `developer.nvidia.com`): add `incollection` to `MANUAL_TYPES` (author,
  title, booktitle, publisher, year, url; optional editor, chapter,
  pages), from a saved PDF of the chapter's page, with the U2 URL check.
  Needs the owner's agreement (`MANUAL_TYPES`' own rule: "another type
  needs a test and the owner's agreement"): Q2.
- **Real-Time Rendering's author count** stays the investigation's open
  question for the owner, when the book is cited.

### E. Eurographics (DataCite) DOIs (issue 13)

Options: **E1 (recommended)** a conversion in the DOI path: a fetched
`@misc` from DataCite whose `publisher` is `The Eurographics Association`
and which has a `journal` becomes `@inproceedings` with `booktitle` = that
`journal`; pages come from the handle's suffix (`…20141233.001-008` →
`1--8`) when present; `add` prints the conversion as it prints others;
`keywords` and `language` are kept as fetched (neither style prints
them). E2 refuse any fetched `@misc` with a `journal`, naming
`MANUAL=inproceedings`. **And in both**: `check` fails a `@misc` with a
`journal` (neither style prints it), so the fault cannot recur silently.

### X. The unknown-host message (issue 6)

`parse_forge_url`'s refusal is replaced by one that says what `URL=`
takes and what to do instead, by host:

- `www.shadertoy.com` → `MANUAL=shader` with a saved PDF of the page;
- `www.youtube.com`, `youtu.be`, `www.bilibili.com` → videos are not
  cited; see the footnote rule (`REFERENCES.md`);
- `crates.io` → cite the repository (`URL=<repository> TAG=…`); crates.io's
  page names it;
- any other host → `MANUAL=webpage` (or `talk`, `incollection`) with a
  saved PDF; a GitLab instance is added to `bibtool.gitlab_hosts` with the
  owner's agreement.

The host list is a table in `bibtool.py`, tested one row each.

### D. A documented scratch `BIB=` (issue 15)

`tex/AGENTS.md` gains a short "Trying an entry" paragraph:
`mkdir -p build/refs && cp tex/bib/dreamfly.bib build/refs/scratch.bib`,
then `make -C tex bib-add BIB="$PWD/build/refs/scratch.bib" …` (an
absolute path; a relative one is read from `tex/`), and `git diff --quiet
tex/bib/dreamfly.bib` after. The Makefile's comment that `BIB` "is
overridden only by `selftest`" is corrected. Option D2: a `bib-try`
target that makes the copy itself; not recommended (the paragraph is
enough, and a target is one more thing to keep in step).

### C. What `bibtool check` verifies, per kind

`check` stays offline. New rules (in `manual_problems` and `check_bib`):

| Entry | Rule |
|---|---|
| Manual `@misc` (has `pdfsource`, no `doi`/`eprint`/PMLR `url`) | `howpublished` is exactly `Web page`, `Shadertoy shader`, or `Slides of a talk at <event>`; required `author`, `title`, `year`, `url`, `note`; optional `month` (talks); no other fields |
| Its `note` | `Accessed YYYY-MM-DD`, a real date, not after today and not before `year` (with A3, followed by `; archived at <url>` on `web.archive.org`) |
| `Shadertoy shader` | `url` is `https://www.shadertoy.com/view/<id>` |
| Manual `@incollection` (if Q2 agreed) | Its required and optional fields, as `MANUAL_TYPES` lists them |
| Software `@misc` (a forge `url`, no `pdfsource`) | `note` is `Commit <40-hex sha>, <YYYY-MM-DD>` or `Version <tag>, commit <sha>, <date>` |
| Any `@misc` | No `journal` field (E) |

The URL check (U2) and the tag check are at `add` time only, as the URL
check of manual entries is today.

### Changes to the guides (described, not made here)

**`tex/REFERENCES.md`** (sally_workflow `tex/REFERENCES.md`):

- §1: keep the rule; add what stands in for an abstract, per kind: a web
  page's own text in the saved PDF (at least its opening, up to its first
  section); a shader's description and code comments in the owner's copy,
  with the copy named; a talk's slides (at least the title slide and any
  outline or summary slide); a book's publisher description and table of
  contents, a chapter's introduction when a copy is at hand; software's
  README at the pinned tag. The "what it is" sentence says no more than
  that text.
- §2 step 5: add `MANUAL=webpage|shader|talk` and `TAG=`.
- §3: rows for iquilezles.org (HTML pages 404 to scripts, PDFs served;
  read in a browser), Shadertoy (403 everywhere; the owner's saved copy),
  YouTube (oEmbed and page JSON), Bilibili (412 to scripts; browser),
  crates.io's API (repository, versions), the Eurographics diglib
  (abstract on the page), and the Internet Archive's availability API.
- §4: book records through the corrections table (B); the Eurographics
  conversion (E); software `TAG=` (P); the manual kinds.
- A new short section, or §5's end, on videos: the form the owner picks
  from V1–V4, and that a video is never in the bibliography.

**`tex/AGENTS.md`**, "Bibliography" (sally_workflow `tex/AGENTS.md`):
the `bib-add` examples for the new kinds and `TAG=`; "Manual entries"
extended to the three kinds, their fields, the access date and the URL
check with its archive fallback; the `check` rules above; the trial
paragraph (D); the shader licence rule (what is committed).

**`tex/Makefile`** (sally_workflow `tex/Makefile`): pass `ACCESSED=`,
`EVENT=`, `MONTH=` and `TAG=` to `bibtool add`; the usage lines; the
`BIB` comment (D).

**`workflow/README.md`** (sally_workflow `process/workflow/README.md`),
the owner's cheat sheet: one line on the new kinds, if it lists `bib-add`'s
forms (to be checked at 3.1).

### Managed files touched, and tests item 3.1 adds

| Change | sally_workflow file(s) (→ dreamfly path) | Tests to add (offline; stub `fetcher`/`prober` as today's tests do) |
|---|---|---|
| W, S, T manual kinds | `bibtool/bibtool.py` (→ `tools/bibtool/bibtool.py`): `MANUAL_TYPES` becomes kinds mapping to a type and a fixed `howpublished`; `manual_entry`; `cmd_add_manual`; argparse `--accessed`, `--event`, `--month` | One test per kind: entry fields and order; each required option missing; `--event` refused outside `talk`; a bad `--accessed`; a Shadertoy URL of the wrong shape; a page with no year refused |
| U2 URL check | `bibtool/bibtool.py`: `check_manual_url`, a new `archive_snapshot` | 2xx accepted without asking the archive; 404 then a 200 snapshot accepted and printed; 404 and no snapshot refused, the message naming both; a network error not sent to the archive; fixture `wayback-available-*.json` (two: a snapshot, none) |
| C `check` rules | `bibtool/bibtool.py`: `manual_problems`, `check_bib`; new selftest files `tex/selftest/bib/manual-webpage-bad.bib` (and its Make target in `tex/Makefile`) | Each rule passes on a good entry and fails on one bad one; the existing manual and software tests unchanged |
| P `TAG=` | `bibtool/bibtool.py`: `_github_repo`, `_gitlab_repo`, `fetch_url`, `software_entry`; `tex/Makefile` | Tag found (GitHub, GitLab fixtures `github-commit-<repo>-v<tag>.json`, `gitlab-tag-*.json`); unknown tag refused; `note` and `year` from the tagged commit; `CITATION.cff` read at the tag |
| E Eurographics | `bibtool/bibtool.py`: the DOI path (`fetch_doi` or `convert_entry`) and `check_bib` | Fixture `doi-keinert2014enhanced.bib` (DataCite BibTeX as fetched): written as `@inproceedings`, `booktitle`, `pages = {1--8}`, conversion printed; a `@misc` with `journal` fails `check` |
| B `incollection` (if agreed) | `bibtool/bibtool.py`: `MANUAL_TYPES` | As for the other manual types |
| X message | `bibtool/bibtool.py`: `parse_forge_url` | One test per host row, and one for an unlisted host |
| Guides | `tex/REFERENCES.md`, `tex/AGENTS.md`, `tex/Makefile`, maybe `process/workflow/README.md`; the `bibtool.py` docstring | sally_workflow's render tests; `cd example && python3 tools/workflow/ci.py tex` |
| Styles | none with A1 and T1 (`bibtool/workflow-plainnat.bst` changes only with A2) | — |

### Invariants

- Every field of a manual kind is read from the owner's PDF, or from a
  page the PR names; never from memory, and never scraped by `bibtool`.
- A manual kind's entry always has `pdfsource`; the PDF is never
  committed.
- `howpublished` of a manual `@misc` is written by `bibtool`, never
  given, so `check` can rely on it to tell the kinds apart.
- The URL check never gets past a bot check: it asks the site once, then
  the archive's API; nothing else.
- No shader code or frames enter git unless the shader's licence allows it
  and the owner agrees (roadmap invariant).
- Software entries cite the repository; crates.io is read at most to find
  it (owner).
- `check` stays offline.
- Managed files change only in sally_workflow (`workflow/AGENTS.md`, rule
  7); dreamfly gets them by sync.

## Alternatives considered

| Option | Pros | Cons | Why not chosen |
|---|---|---|---|
| One `MANUAL=misc` with a free `HOWPUBLISHED=` | Smallest change | `check` cannot tell a web page from a talk; nothing stops a mislabelled entry; the fault of issue 11 (a talk not saying it is one) returns | Fixed markers per kind are checkable |
| A field only `bibtool` reads (`kind = {webpage}`) instead of `howpublished` | Separates machine and reader | One more field neither style prints; the reader still needs `howpublished` | `howpublished` does both jobs |
| Fetch the page's `<meta>` and `<title>` to fill fields | Fewer owner inputs | iquilezles.org refuses scripts; Shadertoy refuses everything; contradicts "from the owner's saved PDF" (owner, 2026-12-13) | Owner's decision |
| Cite the Internet Archive snapshot instead of the page | A copy that does not change | The page is the primary source; the snapshot is a check (or, with A3, a note) | Owner's decision on primary sources |
| crates.io as the software source | Readable API, versions | Owner prefers the repository | Owner's decision |
| Videos as `@misc` entries with a `Video` marker | One mechanism for everything | Puts a video in the bibliography as a source | Owner: not cited as primary sources |

## Performance and scaling considerations

Not a rendering change. `bib-add` makes at most one extra request (the
archive's API, only after the site refuses); `check` makes none. Each
new rule is per entry, as today's are.

## Validation

In sally_workflow (its `AGENTS.md`, "Checks"):

```sh
/usr/bin/python3 -m unittest discover -v
cd example && python3 tools/workflow/ci.py tex    # TeX Live 2025
```

In dreamfly, after the sync PR:

```sh
python3 tools/workflow/sync.py --check
python3 tools/workflow/ci.py
mkdir -p build/refs && cp tex/bib/dreamfly.bib build/refs/scratch.bib
S="$PWD/build/refs/scratch.bib"
make -C tex bib-add BIB="$S" MANUAL=webpage PDF=<owner's saved fbm.pdf> …     # G1
make -C tex bib-add BIB="$S" MANUAL=shader PDF=<owner's saved 4ttSWf.pdf> …   # G2
make -C tex bib-add BIB="$S" MANUAL=talk PDF=build/refs/pdf/rwwtt.pdf …       # G3
make -C tex bib-add BIB="$S" URL=https://github.com/gfx-rs/wgpu TAG=v31.0.1   # G4
make -C tex bib-add BIB="$S" DOI=10.2312/stag.20141233                         # G5
python3 tools/bibtool/bibtool.py check --bib "$S"
git diff --quiet tex/bib/dreamfly.bib
```

and the scratch entries set in both styles (a throwaway shard citing them
under `build/`, built with `workflow-plainnat` and with `acmart`'s
`ACM-Reference-Format`), with the printed lines quoted in the Step notes.
G1 and G2 need the owner's saved PDFs; the session asks for them.

## Implementation steps

Item 3.1 of the roadmap. Steps 1–3 are PRs in sally_workflow, made by a
session in its own sally_workflow worktree (roadmap, Decisions,
2026-12-13), one after another (all touch `bibtool.py`); step 4 is the
sync PR here. A step may be split into more PRs, or 1–3 joined into one,
as the roadmap allows.

- [ ] **1. Web pages, shaders and talks** (W, S, T, U2, C, X, D, and the
  guides for them). *Done:* the three kinds and the URL check in
  `bibtool.py` with their tests; `check`'s rules and a selftest case;
  `REFERENCES.md`, `tex/AGENTS.md`, `tex/Makefile` updated; the example
  re-rendered. *Check:* sally_workflow's unit tests and `ci.py tex` in
  `example/`. *Owner reads:* the guide sections changed, and the `bib-add`
  output of each kind from the tests.
- [ ] **2. Software pinned to a tag** (P). *Done:* `TAG=` with GitHub and
  GitLab fixtures; guides. *Check:* as step 1. *Owner reads:* the guide
  paragraph and the printed pin.
- [ ] **3. Smaller fixes** (E; B: the corrections-table guidance, and
  `incollection` if the owner agrees, Q2). *Done:* the Eurographics
  conversion and `check` rule with the Keinert fixture; the guide.
  *Check:* as step 1. *Owner reads:* the converted entry.
- [ ] **4. Sync and trial here.** *Done:* `sync.py --from …` PR in
  dreamfly; the Validation trials run against `build/refs/scratch.bib`
  with the owner's saved PDFs; `dreamfly.bib` unchanged; results in this
  proposal's Step notes and new problems in `sally_workflow-issues.md`
  (issues 6, 11–16 marked fixed with the sally_workflow commit where they
  are). *Check:* `python3 tools/workflow/ci.py`; the scratch `check`;
  `git diff --quiet tex/bib/dreamfly.bib`. *Owner reads:* the printed
  entries in both styles.

## Outcome

<!-- Filled in by step 4. -->

## Step notes

- **Proposal** (2026-12-13, roadmap item 2.1): written here by the
  owner's decision ("Let's handle those proposals here in dreamfly.").
  Measured for this design: iquilezles.org still answers `…/articles/fbm/`
  404 to `workflow.json`'s user agent; the Internet Archive's availability
  API answers with 200 snapshots for the fbm and morenoise articles and
  Shadertoy `4ttSWf`, and none for a made-up page; the archived fbm page
  is served to scripts (200). Read, not run: the `misc` functions of
  `workflow-plainnat.bst` and TeX Live 2025's `ACM-Reference-Format.bst`.
  No `bib-add` was run (nothing new can be added before 3.1); `dreamfly.bib`
  unchanged. Roadmap step 2 is done when the owner accepts this.

## Open questions

- [ ] **Q1. The URL check** when the site refuses scripts: U2 (the
  Internet Archive's availability API as a fallback; recommended), U3 or
  U4?
- [ ] **Q2. `MANUAL_TYPES` grows**: the kinds `webpage`, `shader`, `talk`
  (and `incollection` for online chapters) need the owner's agreement, by
  `MANUAL_TYPES`' own rule. Agree to which?
- [ ] **Q3. The access date**: A1 (`note = {Accessed …}`, recommended),
  A2 (`lastaccessed`, with a `.bst` change) or A3 (A1 plus the snapshot's
  address)?
- [ ] **Q4. A web page's author** when the saved PDF prints none: may it
  come from the page's `<meta name="author">` or the site's about page,
  named in the PR?
- [ ] **Q5. A page with no year**: refuse (recommended), or take the
  access year?
- [ ] **Q6. A shader's author**: the Shadertoy user name, or the person's
  name where a named page ties the account to them (recommended)?
- [ ] **Q7. A shader without a saved PDF**: may an owner's notes file
  (`NOTES.md` form) back the entry in place of a PDF?
- [ ] **Q8. Software authors**: keep asking the owner for `AUTHOR=`, or
  read `Cargo.toml`'s `authors` at the tag?
- [ ] **Q9. Which tag** (S1, recommended; S2; S3), and whether a later
  `check --cargo-lock` should compare pinned versions with the build.
- [ ] **Q10. Videos**: V1, V2 (recommended for the MVP), V3 or V4; or no
  footnotes after all?
- [ ] **Q11. Types for talks**: T1 (`@misc`, recommended), T2 or T3?
- [ ] **Q12. Eurographics**: E1 (convert, recommended) or E2 (refuse)?
