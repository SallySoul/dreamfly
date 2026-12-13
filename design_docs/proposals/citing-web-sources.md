# Citing web pages, shaders, talks and pinned software with `bibtool`

- **Status:** Implemented (2026-12-13)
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

The first rows are copied from the roadmap's Decisions table, and the PDF
permission row from the investigation's; the rows after them are the
owner's answers to this proposal's open questions (2026-12-13).

| Date | Decision | Where it applies |
|---|---|---|
| 2026-12-12 | The report is set as a SIGGRAPH paper (`acmart`, `acmtog`). | Item 6.1 |
| 2026-12-13 | Primary sources first: "A priority when building references is that we have a primary source that's available." A web page is cited from a PDF of it that the owner saves, used as the entry's `--pdf` copy. Confirmed by the owner, 2026-12-13: "Those decisions make sense to me." | Web pages, Shadertoy pages, talks |
| 2026-12-13 | Talks and slides are cited when they are a primary source; videos are not cited as primary sources. The owner leans towards noting a relevant video in a footnote ("Maybe we can note relevant videos in a footnote?"); how is a question for 2.1. Confirmed by the owner, 2026-12-13: "Those decisions make sense to me." The footnote stays a leaning. | Talks; videos |
| 2026-12-13 | Software is cited by its GitHub or GitLab repository by preference, crates.io only where no repository serves ("a rule of thumb more than an absolute"). | Software |
| 2026-12-13 | "You have my permission to download pdfs, or ask for it when you need it." (owner; from the investigation's Decisions). | Trials (Validation) |
| 2026-12-13 | Where item 2.1's proposal lives: "Let's handle those proposals here in dreamfly." Confirmed: "Yes, let's handle changes to sally_workflow here where the context lives." (owner). Recorded in the roadmap's Decisions. | This document's home; its code is made in sally_workflow (roadmap, item 3.1) |
| 2026-12-13 | Q1, the URL check: "I agree, if you can use internet archive that's fine. If not let me know and I can save a pdf for sites that you can't visit. Please don't try to subvert sites that don't want robots or agents visiting." (owner). The Internet Archive is the fallback; failing that, the owner is told and saves a PDF; no site's refusal of robots or agents is ever got around. | U; Invariants |
| 2026-12-13 | Q2, a shader kind: "I don't think we need a separate shader citation type? Couldn't we use a webpage citation for shadertoy examples? Or a github if the source lives there?" (owner). No `shader` kind: a Shadertoy shader is cited as a web page, or as software from GitHub when its source lives there. | S |
| 2026-12-13 | Q3, the access date: "Yes, lets add the note field." (owner): `note = {Accessed …}`. | W, T |
| 2026-12-13 | Q4, a web page's author the saved PDF does not print: "Yes about page is preferable, if available." (owner). | W |
| 2026-12-13 | Q5, a page with no year: "Year accessed, we should decide by source if its good to pull in as a primary source or not." (owner). Such a page takes the access year; whether it is fit to cite as a primary source is decided per source. | W |
| 2026-12-13 | Q6, a shader's author: "Shader author, prefer shadertoy author in most examples. Really only iq I think we should tie to his real name." (owner). | S |
| 2026-12-13 | Q7, a shader without a saved PDF: "Yes, we can use a NOTES.md entry from me." (owner). | S |
| 2026-12-13 | Q8, software authors: "This feels like a case by case basis. Maybe we start with the Cargo.toml file, but you can ask me to followup?" (owner). | P |
| 2026-12-13 | Q9, which tag: "Let's go with your recommendation." (owner): S1, the session finds the tag from `Cargo.lock` and passes `TAG=`. The `check --cargo-lock` part was not answered (Open questions). | P |
| 2026-12-13 | Q10, videos: "A footnote bypassing bibtool is fine, at least for this project." (owner): a hand-written footnote (V2), as dreamfly's own choice. | V |
| 2026-12-13 | Q11, the type of a talk: "Lets go with misc." (owner). | T |
| 2026-12-13 | Q12, Eurographics (DataCite) records: "Also let's go with inproceedings." (owner). | E |
| 2026-12-13 | Q2b, the new entry types: "Yes I agree to the new entry types." (owner). `MANUAL_TYPES` grows to `webpage`, `talk` and `incollection`. | W, T, B; C |
| 2026-12-13 | Q13, a URL neither the site nor the Internet Archive confirms: "Yes that recommended approach sounds good." (owner). The owner saves a PDF of it, and the session may add the entry with `OWNER_CHECKED=1`, which `add` prints and the PR names. | U |
| 2026-12-13 | The proposal is accepted (owner). | Whole proposal |
| 2026-12-13 | The report's format: "Let's lockin `sigconf`." (owner; roadmap, Decisions), superseding the `acmtog` of the first row. | Validation; item 6.1 |
| 2026-12-13 | G1's PDF: "I added the pdf here, collected today `prompts/web_pdfs/iquilezles_fbm.pdf`" (owner). Not committed. | G1 |
| 2026-12-13 | wgpu's author: "Let's go with "gfx-rs contributors" as you suggest." (owner): `AUTHOR='{gfx-rs contributors}'`, with `TAG=v30.0.2` from `Cargo.lock` (Q9). | G4; item 4.1 |
| 2026-12-13 | iq's name: "Let's use his own spelling." (owner): `Quilez, Iñigo` on every iq entry (`tex/STYLE-project.md`). | S, W, T |
| 2026-12-13 | Rainforest's date read: "The stand-in date is correct." (owner): `ACCESSED=2026-12-12`. | G2 |

## Summary

`bibtool` cannot add dreamfly's core sources: iquilezles.org articles,
Shadertoy shaders and talks (investigation, "Findings table"). This
proposal adds two manual kinds to `bibtool add`, `webpage` (which also
serves Shadertoy pages) and `talk`, each a `@misc` entry built from the
owner's saved PDF (or, for a Shadertoy page, the owner's `NOTES.md`),
with a fixed `howpublished` that names the kind, an access date in
`note`, and a URL check that falls back to the Internet Archive when the
site refuses scripts. It pins software to a release tag, takes its
authors from `Cargo.toml`, leaves videos to hand-written footnotes, and
names the smaller fixes (books, Eurographics DOIs, the unknown-host
message, a scratch `BIB=`). The code is item 3.1, in sally_workflow.

## Context and motivation

What `bibtool` does today (sally_workflow `5391a60`, `workflow.lock`),
from its code in `tools/bibtool/bibtool.py`:

- **Sources.** `cmd_add` takes exactly one of `--doi`, `--arxiv` and
  `--url`, or hands `--manual` to `cmd_add_manual`. A fetched `--url` is
  a PMLR page (`is_pmlr_url`) or a forge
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
  `refresh_entry` re-fetches nothing for a software entry: it only drops
  a legacy `howpublished = {\url{…}}`, and refuses any other.
- **Check.** `check_bib` is offline. A manual entry is one with
  `pdfsource` and no `doi`, `eprint` or PMLR `url` (`is_manual`);
  `manual_problems` requires one of `MANUAL_TYPES` with exactly its
  fields. Software entries' `note` is not checked. `add_entry` runs
  `check_bib` on the file before inserting (`_require_clean`), not on the
  new entry, so a rule `check` holds could be broken by what `add`
  writes.
- **Corrections.** `apply_corrections` applies the project's table
  (`tex/bib/corrections.json`, empty today) to a DOI entry before its key
  is derived (`_prepare` runs before `derive_key` in `add_entry`); a row
  with `"fetched": null` adds a missing field. Each row needs the owner's
  agreement (`tex/AGENTS.md`).
- **Styles.** Shards build with `workflow-plainnat`, whose `misc`
  prints author, title, `howpublished`, date, ISSN, URL and `note`, and
  ignores `journal`. The report (`acmtog`, owner, 2026-12-12) uses TeX
  Live's `ACM-Reference-Format.bst`, whose `misc` prints author, year,
  title, `howpublished`, URL (with `lastaccessed` as "Retrieved … from",
  if given) and `note`. Neither prints `urldate`. Both fall back to `misc`
  for a type they do not know (`default.type`). So a field meant for the
  reader must be one both print: `howpublished`, `url`, `note`
  (issue 16).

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
- **G2.** Shadertoy `4ttSWf` added as a web page from the owner's
  `prompts/example_2/NOTES.md` (Q7), while Shadertoy answers 403.
- **G3.** iq's NVSCENE 2008 slides added as `MANUAL=talk`, and the
  `.bbl` of both styles (the throwaway build in Validation) holds
  "Slides of a talk at NVSCENE 08" and "Accessed …" for it.
- **G4.** `bib-add URL=https://github.com/gfx-rs/wgpu TAG=v31.0.1` pins
  commit `c1581b3…` (the tag the investigation found for wgpu 31.0.1).
- **G5.** `bib-add DOI=10.2312/stag.20141233` writes `@inproceedings`
  with the venue as `booktitle`, printed by both styles.
- **G6.** Each fix has unit tests in sally_workflow that run offline
  (fixtures), and `python3 tools/workflow/ci.py` passes here after the
  sync.

## Non-goals

- Citing videos as primary sources (owner, 2026-12-13), or videos in
  `bibtool` at all (Q10).
- crates.io as a source of entries or of tags: the repository is
  preferred (owner), and the tag is found by the session from
  `Cargo.lock` and the repository (S1, Q9).
- Reading Shadertoy, Bilibili or any site past its bot check, by script
  or browser (owner, Q1); the owner's own browser and saved copy stand
  in.
- A general web-page fetcher: nothing is scraped from a page to fill a
  field.
- Archiving pages (submitting them to the Internet Archive): `bibtool`
  only asks whether a snapshot exists.
- The edits themselves to managed files: they are item 3.1's, made in
  sally_workflow (Invariants).

## Design

### Overview

| Kind | How it is added | Type | Kind marker (`howpublished`) | URL check | Stands in for the abstract (`REFERENCES.md` §1) |
|---|---|---|---|---|---|
| Web page | `MANUAL=webpage` + saved PDF | `@misc` | `Web page` | GET, then the Internet Archive, then the owner (U) | The page's own text, in the saved PDF |
| Shadertoy shader | As a web page: `MANUAL=webpage` + saved PDF, or the owner's `NOTES.md` (Q7); as software (`URL=`) when its source lives on GitHub (Q2) | `@misc` | `Web page` | As a web page; URL shape `www.shadertoy.com/view/<id>` | The shader's description and code comments, in the owner's copy |
| Talk, slides | `MANUAL=talk` + slides PDF | `@misc` (Q11) | `Slides of a talk at <event>` | As a web page | The slides |
| Video | Not an entry: a hand-written footnote (Q10) | — | — | — | Not annotated |
| Software | `URL=<repository> TAG=<tag>` | `@misc` | — (unchanged) | The forge's API resolves the tag | The README at the tag |
| Online chapter without DOI | `MANUAL=incollection` + saved PDF | `@incollection` | — | As a web page | The chapter's introduction |
| Book, chapter with DOI | `DOI=` + corrections table rows | `@book`, `@incollection` | — | — | Publisher's description and contents; a chapter's introduction when at hand |
| Eurographics (DataCite) | `DOI=`, converted (Q12) | `@inproceedings` | — | — | The abstract on the diglib page (unchanged) |

Every kind keeps to fields that both of the project's styles print
(`howpublished`, `url`, `note`), because shards build with
`workflow-plainnat` and the report with `ACM-Reference-Format` (Context,
"Styles"; issue 16).

### W. A web page from the owner's saved PDF

**Command.** New Make variables `ACCESSED=`, `EVENT=`, `MONTH=`, `TAG=`
and `NOTES=` (with `bibtool add` options `--accessed`, `--event`,
`--month`, `--tag`, `--notes`); the rest exist:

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

- `author`: as the page shows it, read from the saved PDF. If the PDF
  does not print one, from the site's about page, which is preferred when
  there is one (Q4), else the page's `<meta name="author">`; the PR names
  the page read. A site with no personal author takes a braced
  organisation name (`{The Khronos Group}`), as software entries do. The
  investigation found iquilezles.org's articles show "no author line
  besides the site" (Findings, "Read"); the browser pane read `meta
  author` = Inigo Quilez.
- `title`: as the page's heading shows it ("fBM").
- `year`: the page's own year ("fBM - 2019"). A page that shows none
  takes the access year, from `ACCESSED=` (Q5), and `add` prints that it
  did; whether such a page is fit to cite as a primary source is decided
  for each source by the owner, at the reference list (Q5), so the
  hand-over of item 4.1 names every entry whose year is the access year.
- `howpublished`: fixed `Web page`, written by `bibtool`, never given.
  It is the kind marker: it prints in both styles and is what `check`
  reads.
- `url`: the page's canonical URL as the browser showed it when saved
  (`…/fbm/`, with its trailing slash: `/articles/fbm` redirects there).
- `note`: `Accessed YYYY-MM-DD` (Q3), from `ACCESSED=`: the day the owner
  saved the PDF. This departs from the investigation's recommendation of
  a `urldate` field (Recommendation 1): neither style prints `urldate`,
  and acmart's `lastaccessed` prints only in the report.
- `pdfsource`: the PDF's basename, as for every manual entry (`check_pdf`).
  The PDF itself stays out of git (in `build/refs/pdf/` or the owner's own
  folder).

**U. The URL check** (`check_manual_url`, changed; Q1). In order:

1. GET the URL, as today. A 2xx answer is accepted.
2. If the site answers with an HTTP error status (not a network error),
   ask the Internet Archive's availability API. A snapshot with status
   200 is accepted, and `add` prints its date and address. This proves
   only that the archive once received the URL with status 200, not that
   the page exists now; the owner's saved PDF, and the owner's reading of
   it, tie the entry to the page, as for every manual entry. The API may
   also miss pages the archive holds (not measured here); then step 3
   applies.
3. Otherwise `add` refuses, printing both answers, and says what to do,
   as the owner asked (Q1): tell the owner, who opens the URL in their
   own browser and saves a PDF of it (if not already done); the session
   then adds the entry with `OWNER_CHECKED=1` (`--owner-checked`), which
   `add` prints and the PR names (owner, Q13).

The check never sends anything to get past a site's refusal of robots
or agents (owner, Q1): one request to the site, one to the archive's
API. It sends cited, public URLs to archive.org, nothing else.

### S. A Shadertoy shader, as a web page (Q2)

There is no shader kind (Q2). A Shadertoy shader is cited one of two
ways:

- **As a web page**, `MANUAL=webpage`, with the same fields as W.
  `howpublished` stays `Web page`; the URL names Shadertoy. For a URL on
  `shadertoy.com`, `bibtool` requires the shape
  `https://www.shadertoy.com/view/<id>` (letters and digits; `www.`
  added when missing, any other path refused), so `check`'s duplicate-URL
  rule catches the same shader added twice.
- **As software**, `URL=<repository>` with `TAG=` or the default branch,
  when the shader's source lives on GitHub (or an allowed GitLab host)
  (Q2), as section P describes.

**The owner's copy.** The owner's browser can read Shadertoy (the owner
read both reference shaders, `prompts/example_*/NOTES.md`); scripts, the
API and the browser pane cannot (403, issue 6). So the source is one of:

- a PDF of the shader's page saved from the owner's browser, used as
  `PDF=`; or
- the owner's `NOTES.md` for the shader (Q7), used as `NOTES=<path>`
  (`--notes`) in place of `PDF=`, for a Shadertoy URL only. The entry
  records the file's path from the project root in a `notessource` field
  (BibTeX ignores it); unlike a PDF, the notes file is committed, so its
  path is kept. The owner's two notes files give a title, "Created by:",
  "Created on:" and a licence: `4ttSWf`, Rainforest, `iq`, 2016-12-22,
  "(COPYRIGHT)"; `tcS3WD`, Cloudy Sunrise on Alps Lake, `lerrain`,
  2025-02-20, "(CC-BY-NC-SA-4.0)".

```sh
make -C tex bib-add MANUAL=webpage NOTES=prompts/example_2/NOTES.md \
  AUTHOR='Quilez, Inigo' TITLE='Rainforest' YEAR=2016 ACCESSED=<date> \
  URL=https://www.shadertoy.com/view/4ttSWf
```

- `year`: the "Created on:" date the page (or the owner's notes) shows.
- `author` (Q6): the Shadertoy user name in most cases, braced so BibTeX
  keeps it whole (`{lerrain}`, key `lerrain<year><word>`); for iq, his
  real name, `Quilez, Inigo` (as on his site's about page, Q4), so his
  shaders and his articles share one author. Another user is tied to a
  real name only if the owner says so.
- `ACCESSED=`: the day the owner read the page, from the notes or the
  owner.

**Licence decides what is committed**, within the roadmap's invariant:
"No code from the reference shaders, or from any shader whose license we
do not hold, enters the repository".

| Thing | Committed? |
|---|---|
| The `.bib` entry (bibliographic facts) | Yes |
| The owner's notes (`NOTES.md` form: facts and the owner's own words, short quotes at most) | Yes |
| The saved PDF of the page | Never: `build/` or the owner's folder, like every PDF (`pdfsource` keeps only the basename) |
| The reference shaders' code and frames (`tcS3WD`, `4ttSWf`) | **Never, whatever the licence** (roadmap invariant; `.gitignore` keeps `prompts/example_*/*.txt` and `*.png` out) |
| Any other shader's code, frames or recording | Only if its stated licence lets a public repository redistribute it **and** the owner agrees for that shader; otherwise never |

`bibtool` does not record the licence: it is not citation data. The
notes file holds it, and the annotation's hand-over (`REFERENCES.md` §6)
names it. A shader that states no licence is treated as one we do not
hold (Shadertoy's default terms were not checked here).

**nimitz's cloud method** cannot be identified while Shadertoy refuses
(investigation, "Inferred"); clouds are outside the MVP, so nothing here
depends on it.

### T. A talk, from its slides

```sh
make -C tex bib-add MANUAL=talk PDF=build/refs/pdf/rwwtt.pdf \
  AUTHOR='Quilez, Iñigo' \
  TITLE='Rendering Worlds with Two Triangles with Raytracing on the {GPU} in 4096 Bytes' \
  EVENT='NVSCENE 08' YEAR=2008 MONTH=aug ACCESSED=2026-12-13 \
  URL=https://iquilezles.org/articles/nvscene2008/rwwtt.pdf
```

writes `@misc` (Q11) with `howpublished = {Slides of a talk at NVSCENE
08}` (from `EVENT=`), an optional `month` (`MONTH=`, one of BibTeX's
macros, checked as today), `url` (the slides, or the event's page for
them), `note = {Accessed …}` and `pdfsource`. The URL check is U.

- A talk is cited from its slides (or published notes) only: those are
  the primary source (owner, 2026-12-13). A talk known only as a
  recording is a video (V).
- A talk with a DOI (some SIGGRAPH courses) goes through `DOI=` as today.
- A title spread over several lines of the title slide is joined, as the
  investigation did by hand; the guide says so, and that the words and
  their order stay the slide's.

### V. Videos: a hand-written footnote (Q10)

Videos are not cited as primary sources and are not in the bibliography
(owner). A relevant video is noted in a footnote written by hand, outside
`bibtool`, as dreamfly's own choice (Q10: "at least for this project"):

```latex
\footnote{Video: \emph{I painted a Landscape with Mathematics}, Inigo
  Quilez on YouTube, 2022,
  \url{https://www.youtube.com/watch?v=BFld4EBO2RE}.}
```

- Its fields are read from the video's page when it is written (YouTube's
  oEmbed and page JSON are readable by script, investigation), never from
  memory; the shard's hand-over names what was read, as `REFERENCES.md`
  §5 does for reading past an abstract.
- When a video is on YouTube and Bilibili (the Rainforest making-of),
  the YouTube one is noted: readable by script, and its title is in
  English, while Bilibili's (用数学画风景) cannot be set by pdfLaTeX
  (investigation; issue 11). A video only on Bilibili needs its title
  translated in brackets, read in the owner's browser.
- Because it is this project's choice, the rule goes in dreamfly's own
  `tex/STYLE-project.md` (not managed), in the sync PR (step 4). The
  managed `REFERENCES.md` says only that a video is never a bibliography
  entry and that a project's companion says how, if at all, it is noted.

### P. Software pinned to the release the build uses

```sh
make -C tex bib-add URL=https://github.com/gfx-rs/wgpu TAG=v31.0.1
```

- **`TAG=`** (`--tag`): `bibtool` resolves the tag through the forge's API
  (GitHub: `/repos/<owner>/<repo>/commits/<tag>`; GitLab:
  `/projects/<path>/repository/tags/<tag>`), refuses an unknown tag, and
  pins that commit. `note = {Version <tag>, commit <sha>, <date>}`; the
  `year` (and so the key) is the tagged commit's (or `CITATION.cff`'s
  `date-released` at that commit, as today). Without `TAG=` the default
  branch's head is pinned as today, and `add` prints a reminder that a
  crate the build uses should be pinned to its release.
- **Which tag** (S1, Q9): the session reads the crate's version in
  `Cargo.lock` (the release the build uses, once item 3.2 adds it),
  finds the matching tag in the repository's tag list (`v31.0.1`;
  workspaces often tag `<crate>-v<version>`), and passes `TAG=`;
  `bibtool` checks the tag exists.
- **Authors** (Q8). Source order at the pinned commit: the repository's
  `CITATION.cff` (as today); then the `authors` of the crate's
  `Cargo.toml` (new; `CARGO_TOML=<path in the repository>`, default
  `Cargo.toml`, following `authors.workspace = true` to the root's
  `[workspace.package]`); then the forge owner's name (as today). From
  `Cargo.toml`, each author is written as given with its `<email>`
  dropped, joined by `and`; a name with "developers", "contributors",
  "team", "authors" or "project" in it is braced as an organisation.
  `add` prints which source it used. When `Cargo.toml` has no authors, or
  what it gives is doubtful (a single maintainer for a large project, an
  organisation for a personal crate), the session asks the owner for
  `AUTHOR=` (Q8: "you can ask me to followup"). `Cargo.toml` is TOML,
  which Python 3.9's standard library cannot read (`tomllib` is 3.11+),
  so `bibtool` reads only the `authors` array of `[package]` and
  `[workspace.package]`, as `parse_cff` reads a subset of YAML, and
  refuses anything else rather than guess.
- **Keeping it current**: `check` stays offline and cannot see
  `Cargo.lock`. A later `check --cargo-lock` comparing each pinned
  version with the lock file is an open question (Q9's second part).
  Until then, a dependency bump that changes a cited crate's version
  means a new `bib-add` with the new `TAG=` (`bib-refresh` re-fetches no
  software entry).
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
  points to it for books). Rejected alternative: `EDITION=`/`EDITOR=`
  overrides on `DOI=` book records backed by `PDF=` of the front matter
  (a new override for a case the table covers).
- **Book chapters online without a DOI** (GPU Gems 3 on
  `developer.nvidia.com`): add `incollection` to `MANUAL_TYPES` (author,
  title, booktitle, publisher, year, url; optional editor, chapter,
  pages), from a saved PDF of the chapter's page, with the U URL check
  (owner, Q2b).
- **Real-Time Rendering's author count** stays the investigation's open
  question for the owner, when the book is cited.

### E. Eurographics (DataCite) DOIs (issue 13; Q12)

A conversion in the DOI path: a fetched `@misc` from DataCite whose
`publisher` is `The Eurographics Association` and which has a `journal`
becomes `@inproceedings` with `booktitle` = that `journal`; pages come
from the handle's suffix (`…20141233.001-008` → `1--8`) when present;
`add` prints the conversion as it prints others; `keywords` and
`language` are kept as fetched (neither style prints them). And `check`
fails any `@misc` with a `journal` (neither style prints it), so the
fault cannot recur silently from another publisher.

### X. The unknown-host message (issue 6)

`parse_forge_url`'s refusal is replaced by one that says what `URL=`
takes and what to do instead, by host:

- `www.shadertoy.com` → `MANUAL=webpage` with a saved PDF of the page or
  the owner's `NOTES.md`; or the repository, if the shader's source lives
  on GitHub;
- `www.youtube.com`, `youtu.be`, `www.bilibili.com` → videos are not
  cited; see the project's footnote rule;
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
overridden only by `selftest`" is corrected. Rejected alternative: a
`bib-try` target that makes the copy itself (one more thing to keep in
step; the paragraph is enough).

### C. What `bibtool check` verifies, per kind, and `add` checks the same

`check` stays offline. New rules (in `manual_problems` and `check_bib`):

| Entry | Rule |
|---|---|
| Manual entry | `pdfsource` or `notessource` (exactly one) and no `doi`, `eprint` or PMLR `url` (`is_manual` extended) |
| Manual `@misc` | `howpublished` is exactly `Web page` or `Slides of a talk at <event>`; required `author`, `title`, `year`, `url`, `note`; optional `month` (talks); no other fields |
| Its `note` | `Accessed YYYY-MM-DD`, a real date, not after today, and not before `year` |
| `notessource` | A path from the project root to an existing file named `NOTES.md`; only on a `Web page` whose `url` is on `www.shadertoy.com` |
| A `url` on `shadertoy.com` | `https://www.shadertoy.com/view/<id>` |
| Manual `@incollection` | Its required and optional fields, as `MANUAL_TYPES` lists them |
| Software `@misc` (a forge `url`, no `pdfsource`) | `note` is `Commit <40-hex sha>, <YYYY-MM-DD>` or `Version <tag>, commit <sha>, <date>` |
| Any `@misc` | No `journal` field (E) |

**`add` checks the entry it writes.** Today `add_entry` checks the file
only before inserting (`_require_clean`). It will also run `check_bib` on
the file with the new entry inserted, before writing, and refuse (leaving
the file unchanged) on any problem the new entry brings, so `add` can
never write what the next `check` rejects. `refresh_entry` gets the same.
A test feeds `add` an entry that passes today's checks but breaks a new
rule (a manual `@misc` whose `note` is not `Accessed …`, built by a stub)
and expects the refusal and an unchanged file.

The URL check (U) and the tag check (P) run at `add` time only, as the
URL check of manual entries does today.

### Changes to the guides (described, not made here)

**`tex/REFERENCES.md`** (sally_workflow `tex/REFERENCES.md`):

- §1: keep the rule; add what stands in for an abstract, per kind: a web
  page's own text in the saved PDF (at least its opening, up to its first
  section); a Shadertoy shader's description and code comments in the
  owner's copy (saved PDF or notes), with the copy named; a talk's slides
  (at least the title slide and any outline or summary slide); a book's
  publisher description and table of contents, a chapter's introduction
  when a copy is at hand; software's README at the pinned tag. The "what
  it is" sentence says no more than that text.
- §2 step 5: add `MANUAL=webpage|talk|incollection`, `NOTES=` and `TAG=`.
- §3: rows for iquilezles.org (HTML pages 404 to scripts, PDFs served;
  read in a browser), Shadertoy (403 everywhere; the owner's saved copy or
  notes), YouTube (oEmbed and page JSON), Bilibili (412 to scripts;
  browser), crates.io's API (repository, versions), the Eurographics
  diglib (abstract on the page), and the Internet Archive's availability
  API (a URL check only).
- §4: book records through the corrections table (B); the Eurographics
  conversion (E); software `TAG=` and authors (P); the manual kinds; a
  page whose year is the access year is named in the hand-over (Q5).
- A line that a video is never a bibliography entry, and that the
  project's companion says how one is noted, if at all (V).

**`tex/AGENTS.md`**, "Bibliography" (sally_workflow `tex/AGENTS.md`):
the `bib-add` examples for the new kinds, `NOTES=` and `TAG=`; "Manual
entries" extended to the kinds, their fields, the access date and the URL
check with its archive fallback and the owner's step; the `check` rules
above and that `add` applies them; the trial paragraph (D); the licence
rule for what is committed.

**`tex/Makefile`** (sally_workflow `tex/Makefile`): pass `ACCESSED=`,
`EVENT=`, `MONTH=`, `NOTES=`, `TAG=`, `CARGO_TOML=` and `OWNER_CHECKED=`
to `bibtool add`; the usage lines; the `BIB` comment (D); a target for
the new selftest case.

**`workflow/README.md`** (sally_workflow `process/workflow/README.md`),
the owner's cheat sheet: one line on the new kinds, if it lists `bib-add`'s
forms (to be checked at 3.1).

**dreamfly's own** (not managed; step 4): `tex/STYLE-project.md`, the
video footnote rule (V).

### Managed files touched, and tests item 3.1 adds

Every new file that sync writes (a fixture, a selftest `.bib`) also needs
its entry in sally_workflow's `manifest.json` (`{"src": …, "dest": …}`,
as `bibtool/fixtures/*` and `tex/selftest/bib/*` have today), or it never
reaches a project; `workflow.lock` then lists it after the sync.

| Change | sally_workflow file(s) (→ dreamfly path) | Tests to add (offline; stub `fetcher`/`prober` as today's tests do) |
|---|---|---|
| W, T, S manual kinds and `--notes` | `bibtool/bibtool.py` (→ `tools/bibtool/bibtool.py`): `MANUAL_TYPES` becomes kinds mapping to a type and a fixed `howpublished`; `manual_entry`; `cmd_add_manual`; `is_manual`; argparse `--accessed`, `--event`, `--month`, `--notes` | One test per kind: entry fields and order; each required option missing; `--event` refused outside `talk`; a bad `--accessed`; a page with no year takes the access year and says so; `--notes` refused off Shadertoy and with `--pdf`; a Shadertoy URL of the wrong shape |
| U URL check | `bibtool/bibtool.py`: `check_manual_url`, a new `archive_snapshot`, `--owner-checked` | 2xx accepted without asking the archive; 404 then a 200 snapshot accepted and printed; 404 and no snapshot refused, the message naming both answers and the owner's step; `--owner-checked` accepted after that and printed; a network error not sent to the archive; fixtures `wayback-available-*.json` (a snapshot, none) |
| C `check` rules; `add` checks what it writes | `bibtool/bibtool.py`: `manual_problems`, `check_bib`, `add_entry`, `refresh_entry`; new `tex/selftest/bib/manual-webpage-bad.bib` and its target in `tex/Makefile` | Each rule passes on a good entry and fails on one bad one; `add` refuses an entry that breaks a rule and leaves the file unchanged; the existing manual and software tests unchanged |
| P `TAG=` and `Cargo.toml` authors | `bibtool/bibtool.py`: `_github_repo`, `_gitlab_repo`, `fetch_url`, `software_entry`, a new reader of `Cargo.toml`'s `authors`; `tex/Makefile` | Tag found (GitHub, GitLab fixtures `github-commit-<repo>-<tag>.json`, `gitlab-tag-*.json`); unknown tag refused; `note` and `year` from the tagged commit; `CITATION.cff` read at the tag; `Cargo.toml` authors (plain, with emails, `workspace = true`, an organisation braced, none, a form it refuses; fixtures `cargo-*.toml`) |
| E Eurographics | `bibtool/bibtool.py`: the DOI path (`fetch_doi` or `convert_entry`) and `check_bib` | Fixture `doi-keinert2014enhanced.bib` (DataCite BibTeX as fetched): written as `@inproceedings`, `booktitle`, `pages = {1--8}`, conversion printed; a `@misc` with `journal` fails `check` |
| B `incollection` | `bibtool/bibtool.py`: `MANUAL_TYPES` | As for the other manual types |
| X message | `bibtool/bibtool.py`: `parse_forge_url` | One test per host row, and one for an unlisted host |
| New fixtures and selftest files | `manifest.json` | sally_workflow's sync tests (a file missing from the manifest is not rendered into `example/`) |
| Guides | `tex/REFERENCES.md`, `tex/AGENTS.md`, `tex/Makefile`, maybe `process/workflow/README.md`; the `bibtool.py` docstring | sally_workflow's render tests; `cd example && python3 tools/workflow/ci.py tex` |
| Styles | none (`note`, `howpublished`, `@misc` print in both) | — |

### Invariants

- Every field of a manual kind is read from the owner's PDF, the owner's
  `NOTES.md` (Shadertoy only), or a page the PR names; never from
  memory, and never scraped by `bibtool`. Two fields are not read from
  the source: `ACCESSED=`, the day the owner saved or read it, and
  `howpublished`, which `bibtool` writes.
- A manual kind's entry always has `pdfsource` or `notessource`; the PDF
  is never committed.
- `howpublished` of a manual `@misc` is written by `bibtool`, never
  given, so `check` can rely on it to tell the kinds apart.
- `add` never writes an entry that `check` would reject.
- No site's refusal of robots or agents is got around (owner, Q1): the
  URL check asks the site once, then the archive's API; otherwise the
  owner is told.
- The reference shaders' code and frames never enter git, whatever their
  licence; another shader's only when its licence allows and the owner
  agrees (roadmap invariant).
- Software entries cite the repository (owner).
- `check` stays offline.
- Managed files change only in sally_workflow (`workflow/AGENTS.md`, rule
  7); dreamfly gets them by sync.

## Alternatives considered

| Option | Pros | Cons | Why not chosen |
|---|---|---|---|
| A `shader` kind with its own marker | The reader sees "Shadertoy shader" | One more kind for what is a web page | Owner, Q2 |
| One `MANUAL=misc` with a free `HOWPUBLISHED=` | Smallest change | `check` cannot tell a web page from a talk; the fault of issue 11 (a talk not saying it is one) returns | Fixed markers per kind are checkable |
| A field only `bibtool` reads (`kind = {webpage}`) instead of `howpublished` | Separates machine and reader | One more field neither style prints; the reader still needs `howpublished` | `howpublished` does both jobs |
| `urldate` (the investigation's suggestion) or `lastaccessed` for the access date | Named fields | Neither style prints `urldate`; only ACM's prints `lastaccessed` | Owner, Q3: `note` |
| `@unpublished` for a talk, or another type name | — | `@unpublished` reads as "not published" for public slides; a type neither style knows falls back to `misc` (`default.type`) and only adds a name | Owner, Q11 |
| Read the URL from the saved PDF's text | Ties the PDF to the URL | `bibtool` is standard library only and cannot read PDF text; browsers' footers are optional | Archive fallback chosen (Q1) |
| Fetch the page's `<meta>` and `<title>` to fill fields | Fewer owner inputs | iquilezles.org refuses scripts; Shadertoy refuses everything; contradicts "from the owner's saved PDF" | Owner's decision |
| Cite the Internet Archive snapshot instead of the page | A copy that does not change | The page is the primary source; the snapshot is a check | Owner's decision on primary sources |
| Find the tag through crates.io (S2), or pin the commit its `.crate` records (S3) | Less work for the session | crates.io is read; more code | Owner, Q9: S1 |
| A video macro, or a video data file filled by `bibtool` | One form, fetched fields | A managed change for 1–2 videos | Owner, Q10 |
| Videos as `@misc` entries with a `Video` marker | One mechanism for everything | Puts a video in the bibliography as a source | Owner: not cited as primary sources |

## Performance and scaling considerations

Not a rendering change. `bib-add` makes at most one extra request (the
archive's API, only after the site refuses); `check` makes none; `add`'s
new check of the file after insertion is the same work `check` does.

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
make -C tex bib-add BIB="$S" MANUAL=webpage PDF=<owner's saved fbm.pdf> …        # G1
make -C tex bib-add BIB="$S" MANUAL=webpage NOTES=prompts/example_2/NOTES.md …  # G2
make -C tex bib-add BIB="$S" MANUAL=talk PDF=build/refs/pdf/rwwtt.pdf …          # G3
make -C tex bib-add BIB="$S" URL=https://github.com/gfx-rs/wgpu TAG=v31.0.1      # G4
make -C tex bib-add BIB="$S" DOI=10.2312/stag.20141233                            # G5
python3 tools/bibtool/bibtool.py check --bib "$S"
git diff --quiet tex/bib/dreamfly.bib
```

**Both styles** (G3, G5): a throwaway build under `build/` that cites
every scratch entry with each style and keeps the `.bbl` files. Tried on
2026-12-13 with a copy of today's `dreamfly.bib`: both documents and both
BibTeX runs succeed.

```sh
R="$PWD"; mkdir -p build/refs/print && cd build/refs/print
cp "$R/build/refs/scratch.bib" refs.bib && cp "$R/tex/bib/workflow-plainnat.bst" .
printf '%s\n' '\documentclass{article}' '\usepackage[numbers]{natbib}' '\usepackage{url}' \
  '\begin{document}' '\nocite{*}' '\bibliographystyle{workflow-plainnat}' \
  '\bibliography{refs}' '\end{document}' > plain.tex
printf '%s\n' '\documentclass[acmtog,nonacm]{acmart}' '\title{Trial}' '\begin{document}' \
  '\maketitle' '\nocite{*}' '\bibliographystyle{ACM-Reference-Format}' \
  '\bibliography{refs}' '\end{document}' > acm.tex
for d in plain acm; do pdflatex -interaction=nonstopmode -halt-on-error $d && bibtex $d; done
grep -A8 'quilez2008rendering' plain.bbl acm.bbl     # and each other trial key
```

**What step 4 asserts** (each from `bib-add`'s output and the scratch
file; a mismatch is a finding, recorded in Step notes):

| Trial | Key | Fields |
|---|---|---|
| G1 fbm | `quilez2019fbm` | `@misc`, `howpublished = {Web page}`, `year = {2019}`, `url = {https://iquilezles.org/articles/fbm/}`, `note = {Accessed <date>}`, `pdfsource`; `add` printed the archive's snapshot (the site 404) |
| G2 `4ttSWf` | `quilez2016rainforest` | `@misc`, `Web page`, `year = {2016}`, `url = {https://www.shadertoy.com/view/4ttSWf}`, `notessource = {prompts/example_2/NOTES.md}` |
| G3 slides | `quilez2008rendering` | `@misc`, `howpublished = {Slides of a talk at NVSCENE 08}`, `month = aug`; both `.bbl` files hold "Slides of a talk at NVSCENE 08" and "Accessed" |
| G4 wgpu | `<author>2026wgpu` (the tag's commit year; author from `Cargo.toml` or the owner) | `note = {Version v31.0.1, commit c1581b3…, <date>}`, the full sha beginning `c1581b3` |
| G5 Keinert | `keinert2014enhanced` | `@inproceedings`, `booktitle = {Smart Tools and Apps for Graphics - Eurographics Italian Chapter Conference}` (as fetched, then the usual venue case), `pages = {1--8}`; both `.bbl` files print the venue |

G1 needs the owner's saved PDF of the fbm article; the session asks for
it.

## Implementation steps

Item 3.1 of the roadmap. Steps 1–3 are PRs in sally_workflow, made by a
session in its own sally_workflow worktree (roadmap, Decisions,
2026-12-13), one after another (all touch `bibtool.py`); their ticks name
that repository's PRs (`SallySoul/sally_workflow#n`). Step 4 is the sync
PR here. A step may be split into more PRs, or 1–3 joined into one, as
the roadmap allows.

- [x] **1. Web pages (Shadertoy included) and talks** (W, S, T, U, C, X,
  D, and the guides for them). *Done:* the two kinds, `--notes` and the
  URL check in `bibtool.py` with their tests; `check`'s rules, applied by
  `add` too, and a selftest case; `manifest.json` entries for every new
  file; `REFERENCES.md`, `tex/AGENTS.md`, `tex/Makefile` updated; the
  example re-rendered. *Check:* sally_workflow's unit tests and `ci.py
  tex` in `example/`. *Owner reads:* the guide sections changed, and the
  `bib-add` output of each kind from the tests.
  (SallySoul/sally_workflow#6, merged as `88b6f59`.)
- [x] **2. Software pinned to a tag, authors from `Cargo.toml`** (P).
  *Done:* `TAG=` and the `Cargo.toml` reader with GitHub and GitLab
  fixtures; guides; manifest entries. *Check:* as step 1. *Owner reads:*
  the guide paragraph and the printed pin and author source.
  (SallySoul/sally_workflow#7, merged as `da8a549`.)
- [x] **3. Smaller fixes** (E; B: the corrections-table guidance and
  `incollection`). *Done:* the Eurographics conversion and `check` rule
  with the Keinert fixture; the guide. *Check:* as step 1. *Owner reads:*
  the converted entry. (SallySoul/sally_workflow#8, `a9952fa`.)
- [x] **4. Sync and trial here.** *Done:* `sync.py --from …` PR in
  dreamfly; the video footnote rule in `tex/STYLE-project.md`; the
  Validation trials run against `build/refs/scratch.bib`, each asserted
  as the table in Validation says, with the two-style build; `dreamfly.bib`
  unchanged; results in this proposal's Step notes and new problems in
  `sally_workflow-issues.md` (issues 6, 11–16 marked fixed with the
  sally_workflow commit where they are). *Check:* `python3
  tools/workflow/ci.py`; the scratch `check`; the assertions; `git diff
  --quiet tex/bib/dreamfly.bib`. *Owner reads:* the printed entries in
  both styles. (#9.)

## Outcome

All of the design is in dreamfly as of the sync to sally_workflow
`a9952fa` (#9): W, S, T, U, C, X, D in step 1, P in step 2, E and B in
step 3, V in dreamfly's `tex/STYLE-project.md` (#9). Against the Goals
(Step notes, step 4, has the outputs):

- **G1** (fbm web page): met, from the owner's saved PDF; the site
  answered 404 and the archive's snapshot of 2026-12-07 was accepted;
  key `quilez2019fbm`.
- **G2** (`4ttSWf` from `NOTES.md`): met; key `quilez2016rainforest`,
  the site's 403 answered by the archive's snapshot of 2025-08-30.
- **G3** (NVSCENE 2008 slides): met; both `.bbl` files hold "Slides of a
  talk at NVSCENE 08" and "Accessed 2026-12-13".
- **G4** (wgpu pinned to its release): met with the tag `Cargo.lock`
  names, `v30.0.2` (commit `2b38d994…`), not the goal's `v31.0.1`,
  which was stale (Q9 decides the tag); author from the owner.
- **G5** (Keinert): met; `@inproceedings`, the venue as `booktitle` and
  `pages = {1--8}`, printed by both styles.
- **G6**: sally_workflow's unit tests ran offline in steps 1–3 (their
  PRs); here `python3 tools/workflow/ci.py` passes after the sync (#9),
  which runs `bibtool`'s 186 tests and the tex self-test.

Left as later work: Q9b (`check --cargo-lock`).

## Step notes

- **Proposal** (2026-12-13, roadmap item 2.1): written here by the
  owner's decision ("Let's handle those proposals here in dreamfly.").
  Measured for this design: iquilezles.org still answers `…/articles/fbm/`
  404 to `workflow.json`'s user agent; the Internet Archive's availability
  API answers with 200 snapshots for the fbm and morenoise articles and
  Shadertoy `4ttSWf`, and none for a made-up page; the archived fbm page
  is served to scripts (200). The two-style build in Validation was run
  on a copy of today's `dreamfly.bib` under `build/refs/print/` (both
  `.bbl` files written). Read, not run: the `misc` functions of
  `workflow-plainnat.bst` and TeX Live 2025's `ACM-Reference-Format.bst`.
  No `bib-add` was run (nothing new can be added before 3.1);
  `dreamfly.bib` unchanged. The owner answered Q1–Q12 the same day
  (Decisions); the draft's shader kind was dropped (Q2). The owner then
  answered Q2b and Q13 and accepted the proposal (Decisions); Q9b stays
  open as later work.
- **Step 1** (SallySoul/sally_workflow#6, merged as `88b6f59`; written
  here from the merged code and guides): `MANUAL=webpage` and
  `MANUAL=talk` (`@misc`, `howpublished` written by `bibtool`),
  `NOTES=` for Shadertoy pages (recorded as `notessource`), `ACCESSED=`,
  `EVENT=`, `MONTH=`; the URL check (site, then the Internet Archive's
  availability API, then `OWNER_CHECKED=1`) for every manual kind,
  theses and papers included; `check`'s per-kind rules, which `add` and
  `refresh` apply to the file with the new entry before writing; the
  unknown-host message as a table by host; the "Trying an entry"
  paragraph in `tex/AGENTS.md`; the selftest `manual-webpage-bad.bib`.
  That session reported issues 19 and 20, and its guide says to give
  `PDF=` and `BIB=` as absolute paths and to copy
  `grandfathered-keys.txt` beside a scratch copy.
- **Step 2** (SallySoul/sally_workflow#7, `da8a549`): `TAG=` on GitHub
  and GitLab (a branch name is refused, with the tag list's address);
  authors from `CITATION.cff`, then `Cargo.toml` (`CARGO_TOML=`,
  following `authors.workspace = true`), then the forge's owner, each
  source printed; without `TAG=`, a reminder to pin a crate the build
  uses. Its trial outputs (wgpu, bytemuck, rug) are the ones this step
  reproduced for wgpu.
- **Step 3** (SallySoul/sally_workflow#8, `a9952fa`): Eurographics
  DataCite records become `@inproceedings` with `booktitle` and pages from
  the handle's suffix, each conversion printed; `check` refuses a `@misc`
  with `journal`; `MANUAL=incollection` (`EDITORS=`, not `EDITOR=`,
  because Make reads the environment's `EDITOR`); books and chapters
  through the corrections table (guide only, as designed); follow-ups to
  the tag and `Cargo.toml` messages.
- **Step 4** (2026-12-13, #9). The sync from a clean clone of
  sally_workflow at `a9952fa` is the PR's first commit, alone (28 files
  written; `sync.py --check` passes); later commits hold the rest, so
  sally_workflow's "a sync PR holds only sync output" is kept per commit,
  not per PR (issue 24). `tex/STYLE-project.md` gains the video footnote
  rule (Q10), the Shadertoy-author rule (Q6) and iq's spelling (owner,
  Decisions). Trials on `build/refs/scratch.bib` (a copy of
  `dreamfly.bib`; dreamfly has no `grandfathered-keys.txt`; `PDF=`
  absolute), then `bibtool check --bib` on it: `ok (6 entries)`;
  `git diff --quiet tex/bib/dreamfly.bib` holds. The slides PDF was
  downloaded to `build/refs/pdf/rwwtt.pdf` (owner's permission; HTTP
  200, 6.1 MB); G1's PDF is the owner's, read from their checkout's
  `prompts/web_pdfs/iquilezles_fbm.pdf` (absolute path). Neither is
  committed.

  | Trial | Key | Asserted | Result |
  |---|---|---|---|
  | G1 fbm | `quilez2019fbm` | `@misc`, `Web page`, 2019, `url = {https://iquilezles.org/articles/fbm/}`, `Accessed`, `pdfsource`; archive snapshot printed | Holds: the site answered 404 (the URL check's one request), the archive's snapshot of 2026-12-07 was printed; `pdfsource = {iquilezles_fbm.pdf}`, `Accessed 2026-12-13` |
  | G2 `4ttSWf` | `quilez2016rainforest` | `@misc`, `Web page`, 2016, Shadertoy URL, `notessource = {prompts/example_2/NOTES.md}` | Holds; the site answered 403, the archive's snapshot of 2025-08-30 was printed |
  | G3 slides | `quilez2008rendering` | `@misc`, `Slides of a talk at NVSCENE 08`, `month = aug`; both `.bbl` | Holds; the site serves the PDF (no archive asked) |
  | G4 wgpu | `gfxrscontributors2026wgpu` | `note = {Version <tag>, commit <sha>, <date>}` | Holds with `TAG=v30.0.2`: `note = {Version v30.0.2, commit 2b38d994b38dd001157d31fd3321111103a8dd80, 2026-11-12}`, `author = {{gfx-rs contributors}}` |
  | G5 Keinert | `keinert2014enhanced` | `@inproceedings`, `booktitle` the venue, `pages = {1--8}`; both `.bbl` | Holds; type, venue and pages conversions printed |

  Field sources. G1: title, year and author from the saved PDF's heading
  ("Inigo Quilez :: articles :: fBM - 2019"), the author written
  `Quilez, Iñigo` (owner, Decisions); `ACCESSED` is the day the owner
  saved it (2026-12-13, the PDF's creation date). G2: the owner's
  `NOTES.md` ("Rainforest", "iq", "2016-12-22"), `ACCESSED=2026-12-12`
  (owner, Decisions). G3: the title slide ("Rendering Worlds with Two
  Triangles / with raytracing on the GPU / in 4096 bytes", joined in the
  T command's title case, words and order kept; "Iñigo Quilez"; "August
  22 at NVSCENE 08"). G4: the tag from `Cargo.lock` (wgpu 30.0.2), the
  author the owner's.

  **Two styles.** The Validation build ran with
  `\documentclass[sigconf,nonacm]{acmart}` in place of `acmtog`: `sigconf`
  is the owner's (Decisions); `nonacm` is this session's choice for a
  throwaway build (whether the report adds it is open,
  `tex/WORKFLOW-project.md`). Under `build/refs/print/` (`plain.bbl`,
  `acm.bbl` kept): both pdfLaTeX and both BibTeX runs succeed; ACM's
  warns `empty address in keinert2014enhanced` (its `inproceedings` wants
  an address; harmless). UTF-8 names (Schäfer, Iñigo) set without error.

  Findings:

  1. **The `v31.0.1` in Goal G4, Design P and Validation is stale.**
     `Cargo.lock` (app-mvp step 1, #7) pins wgpu 30.0.2, so by Q9 (S1)
     the tag is `v30.0.2`; the accepted text is left as it is. A first
     run with `v31.0.1` pinned `c1581b33…` (2026-12-05) as asserted.
  2. **wgpu's author.** At `v31.0.1` the root `Cargo.toml` gives no
     authors (`bib-add` fell back to `{Rust Graphics Mages}` and said to
     ask the owner); at `v30.0.2`, `wgpu/Cargo.toml` follows
     `authors.workspace = true` to `{gfx-rs developers}`. The owner chose
     "gfx-rs contributors" (Decisions), passed as `AUTHOR=`.
  3. **iq's name** had two spellings (the site prints "Inigo", his slides
     "Iñigo"); the owner chose his own, `Quilez, Iñigo`, for every entry,
     and G1–G3 were run with it.
  4. **The owner's `NOTES.md` records no date read** (issue 23); the
     owner confirmed 2026-12-12 for Rainforest.
  5. **ACM prints the note straight after the URL**: "…/view/4ttSWf
     Accessed 2026-12-12." and "…/gfx-rs/wgpu Version v30.0.2, …", with
     no punctuation between, while `workflow-plainnat` separates them.
     Logged as issue 22.
  6. **Keinert's DataCite `keywords` arrive split wrongly** ("Three,
     Dimensional Graphics and Realism"); neither style prints them.
     Logged as issue 25. Its `booktitle` is as fetched (already in title
     case); its `doi` keeps DataCite's upper case.

## Open questions

- [x] **Q1. The URL check** when the site refuses scripts. Decided by the
  owner, 2026-12-13 (Decisions): the Internet Archive, else the owner is
  told and saves a PDF.
- [x] **Q2. A shader kind.** Decided by the owner, 2026-12-13
  (Decisions): none; a web page, or software from GitHub.
- [x] **Q2b. `MANUAL_TYPES` grows** to `webpage`, `talk` and
  `incollection`, which by `MANUAL_TYPES`' own rule needs the owner's
  agreement. Decided by the owner, 2026-12-13 (Decisions): agreed.
- [x] **Q3. The access date.** Decided by the owner, 2026-12-13
  (Decisions): `note`.
- [x] **Q4. A web page's author** when the saved PDF prints none.
  Decided by the owner, 2026-12-13 (Decisions): the about page,
  preferred if available.
- [x] **Q5. A page with no year.** Decided by the owner, 2026-12-13
  (Decisions): the access year; fitness decided per source.
- [x] **Q6. A shader's author.** Decided by the owner, 2026-12-13
  (Decisions): the Shadertoy user name; iq by his real name.
- [x] **Q7. A shader without a saved PDF.** Decided by the owner,
  2026-12-13 (Decisions): the owner's `NOTES.md`.
- [x] **Q8. Software authors.** Decided by the owner, 2026-12-13
  (Decisions): `Cargo.toml` first, then ask the owner.
- [x] **Q9. Which tag.** Decided by the owner, 2026-12-13 (Decisions):
  S1.
- [ ] **Q9b. `check --cargo-lock`**: should a later `check` compare each
  pinned software version with `Cargo.lock`? Not answered; later work.
- [x] **Q10. Videos.** Decided by the owner, 2026-12-13 (Decisions): a
  hand-written footnote, this project's choice.
- [x] **Q11. The type of a talk.** Decided by the owner, 2026-12-13
  (Decisions): `@misc`.
- [x] **Q12. Eurographics.** Decided by the owner, 2026-12-13
  (Decisions): `@inproceedings`.
- [x] **Q13. When neither the site nor the archive confirms a URL**:
  after the owner opens it and saves a PDF (Q1), may the session add the
  entry with `OWNER_CHECKED=1`, printed by `add` and named in the PR?
  Decided by the owner, 2026-12-13 (Decisions): yes.
