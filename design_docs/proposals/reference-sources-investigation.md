# Investigation: which sources will `procedural-landscape` cite, and what goes wrong with each in `bibtool` today?

- **Status:** Proposed
- **Kind:** Investigation
- **Author(s):** Russell Bentley (owner); drafted by Claude
- **Created:** 2026-12-13
- **Last updated:** 2026-12-13
- **Related:**
  item 1.1 of [mvp-roadmap.md](mvp-roadmap.md), which it closes;
  unblocks item 2.1 (a design for citing these sources);
  [sally_workflow-issues.md](../reports/sally_workflow-issues.md)
  (issues 6, 11–15); [app-mvp.md](app-mvp.md) (the crates);
  `tex/AGENTS.md` ("Bibliography"), `tex/REFERENCES.md`;
  `prompts/example_1/NOTES.md`, `prompts/example_2/NOTES.md`;
  original request: [prompts/mvp.md](../../prompts/mvp.md)

## Decisions

| Date | Decision | Where it applies |
|---|---|---|

## Question

Which kinds of source will the `procedural-landscape` topic cite, how
many of each, and, for each kind, can `bibtool` add it today and can its
text be read (by script or by browser) well enough to annotate it
(`tex/REFERENCES.md` §1)? Item 2.1 of the roadmap needs the answer: it
designs how `bibtool` handles the kinds that fail, and cannot be scoped
until it knows which kinds fail, how, and how many sources depend on
each. Item 4.1 (the annotated reference list) cannot start until 2.1's
fix is built.

## Options

The question is a survey, not a choice; the "options" are the outcomes
for each kind of source.

| Outcome for a kind | What it would mean for dreamfly |
|---|---|
| Added and readable | Cited in 4.1 as `tex/REFERENCES.md` describes today |
| Added, but its metadata is wrong or incomplete | A fix in 2.1 (or an override the owner supplies) before 4.1 cites it |
| Added, but its text cannot be read by script | An annotation route in 2.1 (browser, owner-supplied copy) |
| Not added at all | A new `bibtool` source designed in 2.1, or the owner decides the kind is not cited |

## What would settle it

For each kind: a `make -C tex bib-add …` run on two or more real sources
the topic will cite, against a scratch copy of the `.bib`, with its
output (an entry and its fields, or an error); a fetch of each source's
page by script (curl and Python's urllib, with `bibtool`'s user agent) and,
where the script fails, in the browser pane; and a count of the candidates
of that kind, from the seeds below. A kind is settled when every example
gives the same outcome, or when the difference between examples is itself
explained.

## Method

Run on the owner's Mac (Darwin 25.6, Python 3.13.7), 2026-12-13, dreamfly
`fdd315c`, managed files at sally_workflow `5391a60` (`workflow.lock`).

**Seeds.** The two reference shaders' notes and their local copies (read,
not committed): `tcS3WD` (lerrain, CC BY-NC-SA 4.0) credits only "the
examples of @IQ" and "the method of @nimitz for cloud rendering", with no
links, plus its recorded video on Bilibili; `4ttSWf` (iq, Rainforest, "All
Rights Reserved") links its making-of video on YouTube (`BFld4EBO2RE`) and
Bilibili (`BV1Da4y1q78H`) and the articles
`iquilezles.org/articles/fbm` and `…/morenoise`, and credits tdhooper and
klems for a compiler trick. Then iquilezles.org's article index (144
articles, read in the browser pane), the links in the fbm and morenoise
articles, and the crates of [app-mvp.md](app-mvp.md) ("Dependencies":
`wgpu`, `winit`, `egui` and its two integration crates, `bytemuck`,
`glam`, `pollster`). The papers are the standard ones behind those
techniques; picking them is not this item's job (that is 4.1), so they
were chosen only as realistic test cases.

**Scratch bibliography.** `bibtool` accepts `--bib`, and the Makefile's
`BIB` can be overridden on the command line, so every trial ran against a
copy:

```sh
mkdir -p build/refs && cp tex/bib/dreamfly.bib build/refs/scratch.bib
make -C tex bib-add BIB="$PWD/build/refs/scratch.bib" DOI=…   # and URL=…, MANUAL=…
python3 tools/bibtool/bibtool.py check --bib build/refs/scratch.bib
git diff --quiet tex/bib/dreamfly.bib   # unchanged after every run
```

`build/` is gitignored; the scratch file and the log of every run stayed
there. The Makefile says `BIB` "is overridden only by `selftest`", and
`tex/AGENTS.md` does not mention it (issue 15).

**Readability.** Each page was fetched with
`curl -A 'dreamfly-bibtool/1 (Python urllib)'` (`workflow.json`'s user
agent), and iquilezles.org also with Python's `urllib`; failures were
retried once in the browser pane (`navigate`, then the page text). Where
a site showed a bot check, nothing was done to get past it.

## Findings

### Findings table

"Likely needs" is an estimate (inferred) of how many the topic will
cite, from the seeds. "Adds today" and "Readable" were **measured**.

| Kind | Likely needs | Tried | Adds today | Readable for an annotation | What fails | Issue |
|---|---|---|---|---|---|---|
| Papers with a Crossref DOI | 8–12 | Hart 1996, Perlin 1985, Perlin 2002, Musgrave 1989, Mandelbrot 1968 | Yes | ACM: Crossref abstract (3/3); Springer page (Hart); SIAM: no Crossref abstract, page 403 | Nothing new; Mandelbrot 1968's abstract unreadable by script (the known SIAM case, `REFERENCES.md` §3) | — |
| Papers with a DataCite DOI (Eurographics) | 1–3 | Keinert 2014 | Yes, but as `@misc` | Yes (diglib page carries the abstract) | Conference paper written as `@misc` with a `journal` field, which the style does not print: the venue is lost; no pages | 13 |
| Books | 1–3 | Real-Time Rendering 2008 and 2019 | Yes | No abstract anywhere | No `edition` field (two editions tell apart only by year); `REFERENCES.md` §1 has no rule for a work without an abstract | 12 |
| Book chapters | 1–3 | Musgrave, "Procedural fractal terrains", Texturing and Modeling 2003 | Yes | No abstract | Name split `Kenton Musgrave, F.` (key `kentonmusgrave2003procedural`); booktitle without subtitle or edition; no editors | 12 |
| Book chapters online, no DOI (GPU Gems) | 0–2 | Geiss 2007, GPU Gems 3 ch. 1 | No | Yes (page 200 to scripts) | `unknown host developer.nvidia.com`; `MANUAL=incollection` refused | 6, 12 |
| Web articles (iquilezles.org) | 10–20 | fbm, morenoise | No | Browser only: every script request gets 404 "page not found" | `unknown host iquilezles.org`; `MANUAL=misc` refused | 6 |
| Shadertoy shaders | 3–6 | `4ttSWf` | No | No: 403 Cloudflare check to scripts, API and browser pane | `unknown host www.shadertoy.com`; nimitz's cloud shader cannot even be identified from Shadertoy | 6 |
| Videos (YouTube) | 2–4 | `BFld4EBO2RE` | No | Metadata yes (oEmbed; page JSON has title, channel, date, description); content is a video | `unknown host www.youtube.com`; "abstract" undefined for a video | 11 |
| Videos (Bilibili) | 0–2 | `BV1Da4y1q78H` | No | Browser only: page and API answer scripts 412 | `unknown host www.bilibili.com`; title in Chinese (pdfLaTeX) | 11 |
| Talks and slides (course notes, demoparty talks) | 1–3 | iq, "Rendering Worlds with Two Triangles" (NVSCENE 2008) | No | Slides are PDFs (not fetched) | `MANUAL=inproceedings` needs `--pdf`; no type for a talk | 11 |
| Software on GitHub | 4–6 | wgpu, egui, winit, glam-rs, bytemuck, pollster | Yes | Yes | Pinned to the default branch's head (2026-12), not the released version the build uses; organisation authors (`{Rust Graphics Mages}`, `{Rust Windowing}`); key year is the commit's | 14 |
| Software on crates.io | 0 if cited by repository | `crates.io/crates/wgpu` | No | Yes (API: version, repository, licence) | `unknown host crates.io` | 14 |

### Measured: `bib-add`

Every run is in the scratch log; the outputs quoted are as printed.

**Papers (Crossref DOI).** All five added and passed `bib-check`, with
only the documented conversions (`converted month: fetched: July written:
jul`; SIAM's `&` escaped). Keys: `hart1996sphere`, `perlin1985image`,
`perlin2002improving`, `musgrave1989synthesis`,
`mandelbrot1968fractional`.

**Eurographics (DataCite DOI).** `bib-add DOI=10.2312/stag.20141233`
printed only `keinert2014enhanced`, and wrote:

```
@misc{keinert2014enhanced,
  doi = {10.2312/STAG.20141233},
  url = {http://diglib.eg.org/handle/10.2312/stag.20141233.001-008},
  ...
  keywords = {I.3.5 [Computer Graphics], Curve, surface, ...},
  language = {en},
  title = {Enhanced Sphere Tracing},
  journal = {Smart Tools and Apps for Graphics - Eurographics Italian Chapter Conference},
  publisher = {The Eurographics Association},
  year = {2014},
}
```

`workflow-plainnat.bst`'s `misc` prints author, title, howpublished, date,
ISSN, URL and note: the `journal` (here the conference) is never printed.
No conversion was listed, so nothing warns about it.

**Books and chapters.** `DOI=10.1201/9781315365459` gave
`akeninemoller2019real`, `title = {Real-Time Rendering}`, three authors,
no edition; Crossref's record has `edition-number` absent and those three
authors (whether the printed fourth edition lists more was not checked).
`DOI=10.1201/b10644` gave `akeninemoller2008real` with the edition only in
the title (`Real-Time Rendering, Third Edition`). The chapter
`DOI=10.1016/b978-155860848-1/50045-0` printed

```
converted type:
    fetched: @inbook
    written: @incollection
kentonmusgrave2003procedural
```

with `author = {Kenton Musgrave, F.}`, `booktitle = {Texturing and
Modeling}`, no editors. `SURNAME=musgrave` would fix the key but not the
author field; `AUTHOR=` with a DOI needs `PDF=`, a copy of a 2003 book
chapter the project does not have.

**Web pages, Shadertoy, videos, crates.io, GPU Gems.** Each `URL=` gave
the same refusal (exit 2), e.g.:

```
error: unknown host iquilezles.org: bibtool fetches software entries from GitHub and from these GitLab instances only: gitlab.com, i10git.cs.fau.de (GITLAB_HOSTS; a new GitLab instance is added to bibtool.gitlab_hosts in workflow.json, with the owner's agreement)
```

for `iquilezles.org`, `www.shadertoy.com`, `www.youtube.com`, `youtu.be`,
`www.bilibili.com`, `crates.io` and `developer.nvidia.com`. The message
treats every URL as software and names adding a GitLab host as the
remedy, which is wrong for all of them.

**Manual entries.** `MANUAL=incollection …` and `MANUAL=misc …` both gave

```
error: --manual takes one of inproceedings, mastersthesis, phdthesis (another type needs a test and the owner's agreement)
```

and `MANUAL=inproceedings AUTHOR='Quilez, Inigo' TITLE='Rendering Worlds
with Two Triangles' BOOKTITLE='NVSCENE' YEAR=2008 URL=…` gave
`error: --manual needs --pdf: the local PDF the fields were read from`
(the slides PDF was not downloaded; a talk is not an `inproceedings`
anyway).

**GitHub.** All six added, e.g.

```
pinned https://github.com/gfx-rs/wgpu at commit f872ef51a4c01cdb0a2de7e9240d917ee9d5d2cb (2026-12-12), the head of its default branch trunk
the repository has no CITATION.cff; using GitHub metadata
author: the owner's display name, 'Rust Graphics Mages' (GitHub organization gfx-rs)
rustgraphicsmages2026wgpu
```

None of the six has a `CITATION.cff`. crates.io's API says wgpu's latest
release is 31.0.1 (2026-12-05), tagged `v31.0.1` (commit `c1581b3`) in
the repository;
`bibtool` can only pin the head of the default branch, so the entry names
a commit no released crate was built from. Keys: `rustgraphicsmages2026wgpu`,
`ernerfeldt2026egui`, `rustwindowing2026winit`, `hart2026glam`,
`lokathor2026bytemuck`, `barretto2026pollster`. The scratch file passed
`bibtool.py check` with all 16 trial entries (`ok … (16 entries)`), so
none of these problems is caught by the check.

### Measured: reading the text

| Source | Script | Browser pane |
|---|---|---|
| `iquilezles.org/articles/fbm/` (and morenoise, the index, the home page) | 301 to `http://…/fbm/`, then to `https://iquilezles.org:443/articles/fbm/`, which answers **404** with the site's "page not found" page; same with curl's own agent, Python's `Python-urllib/3.13`, and `Accept` headers | 200, full text ("fBM - 2019"; "value noise derivatives - 2008"); `meta author` = Inigo Quilez |
| `shadertoy.com/view/4ttSWf`, `/api/v1/shaders/4ttSWf` | 403, "Just a moment..." (Cloudflare challenge) | 403, "Performing security verification" |
| YouTube `BFld4EBO2RE` | 200: oEmbed gives title "I painted a Landscape with Mathematics" and channel "Inigo Quilez"; the page's JSON gives `uploadDate` 2022-04-10 and the description | not needed |
| Bilibili `BV1Da4y1q78H` (page and `api.bilibili.com`) | **412** | 200: title 用数学画风景, uploader Inigo_Quilez, 2024-01-04, description linking `4ttSWf` |
| crates.io API, docs.rs | 200 | — |
| GPU Gems 3 chapter (NVIDIA) | 200 | — |
| Eurographics diglib (Keinert 2014) | 200, abstract in the page | — |
| Springer (Hart 1996) | 200, abstract (`Abs1-content`) | — |
| ACM DL (Perlin 1985) | 403 (as `REFERENCES.md` §3 says); Crossref has the abstract | — |
| SIAM (Mandelbrot 1968) | 403; no Crossref abstract | not tried |

### Read

- iquilezles.org's index lists 144 articles. Those on this topic's
  outline (roadmap, 3.3) are about 15–20: FBM, value and gradient noise
  derivatives, domain warping, raymarching terrains, raymarching SDFs,
  smooth minimum, domain repetition, soft shadows, normals for SDFs, FBM
  detail in SDFs, ellipsoid SDF, outdoors lighting, better fog, filtering
  procedural textures, the 3D SDF index, biplanar mapping. The index says
  the code snippets are MIT and "the mathematical/shader art is
  protected".
- Each article shows its title and a year in its heading, and nothing
  else a citation needs (no author line besides the site, no update
  date). The URL's slug can differ from the title (`morenoise` is "value
  noise derivatives").
- The fbm and morenoise articles link Shadertoy shaders (`4ttSWf`,
  `MdX3Rr`, `XsXfRH`, `XttSz2`, `4sjXzG`, …) and YouTube videos as their
  examples: the web sources cite each other, and the shaders are where
  the code is.

### Inferred

- **nimitz's cloud method** is most likely "Protean clouds" (Shadertoy
  `3l23Rh`, CC BY-NC-SA 3.0, per a Godot port's credit found by web
  search), but `tcS3WD` names no shader and Shadertoy cannot be read to
  confirm it. Clouds are out of the MVP's scope ([app-mvp.md](app-mvp.md)),
  so this may not be cited at all.
- **Talks**: the topic's atmosphere and terrain sections will likely
  reach for course notes such as SIGGRAPH's "Advances in Real-Time
  Rendering" (slides PDFs on a web site, no DOI) and iq's demoparty
  talks; none was fetched.
- **The share of the topic `bibtool` cannot add today**: of a likely
  35–55 sources, the papers, most books and the GitHub crates (about
  15–25) add, with problems in books and Eurographics papers; the web
  articles, shaders, videos and talks (about 15–30) do not. The core of
  the topic — iq's articles and the two shaders — is in the second group.

### Not covered

Slides and PDFs were not downloaded (a download needs the owner's say);
`MANUAL=` with a PDF was therefore not tried for a talk. Other web hosts
likely to appear (Wikipedia, personal blogs, `pouet.net`, The Book of
Shaders) were not tried; they would give the same `unknown host` refusal.
No arXiv, PMLR or GitLab source came up in the seeds.

## Recommendation

Item 2.1 must design, in this order of how much of the topic depends on
it:

1. **A web-page source** (`@misc`, `url`, `urldate`, author, title and
   year as the page shows them) for iquilezles.org's articles, with a way
   to read a page **in a browser** when the site answers scripts with an
   error (iquilezles.org's 404, not a bot check), and to record what was
   read (issue 6).
2. **A Shadertoy source** that never needs Shadertoy to answer a script:
   the entry's fields and the annotation from an owner-supplied copy
   (the `prompts/example_*/NOTES.md` form: title, author, date, licence,
   description), with the copy's licence deciding whether it is committed
   (issue 6).
3. **A video and talk source**: YouTube by its oEmbed and page data;
   Bilibili from the browser; slides from a PDF. What counts as the
   "abstract" of a video, and how a title in another script is written
   for pdfLaTeX (issue 11).
4. **Software by release**: pin a GitHub entry to the tag of the version
   the build uses (`Cargo.lock`), or accept crates.io as a source that
   points at the repository; and the organisation-author question
   (issue 14).
5. **Smaller fixes**, which may not need a design but should be named in
   it: book and chapter records (edition, editors, names split wrongly,
   when no PDF is at hand; what a book's annotation is read from,
   issue 12); Eurographics/DataCite DOIs as `@inproceedings` (issue 13);
   the refusal message for an unknown host (issue 6); a documented
   scratch `BIB=` (issue 15).

`REFERENCES.md` §1's rule (read at least the abstract) has to say what
replaces the abstract for each new kind, since none of them has one.

**What would change this:** if the owner decides some kinds are not cited
(say, videos only linked from code comments, not the paper), 2.1 shrinks
accordingly. Where 2.1's proposal lives stays open (the roadmap's open
question; issue 7); the findings touch only managed files (`bibtool`,
`REFERENCES.md`, `tex/AGENTS.md`, the `.bst`), which suggests the
code change is in sally_workflow whichever repository holds the design.

## Follow-ups

- Done in this PR: issues 6 and 11–15 in `sally_workflow-issues.md`;
  "Expected, not yet met" there; the roadmap's 1.1 tick, its item 2.1
  entry widened to the kinds found here, and a Step note.

## Open questions

- [ ] Does the topic cite videos and talks in the paper, or only link
  them from code comments? (owner; shapes 2.1's point 3)
- [ ] Is a crate cited by its repository at the release's tag, or by
  crates.io? (owner, at 2.1)
