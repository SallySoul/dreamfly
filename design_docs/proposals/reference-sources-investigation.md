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
| 2026-12-13 | Primary sources first: "A priority when building references is that we have a primary source that's available." A web page is cited from a PDF of it that the owner saves, used as the entry's `--pdf` copy (owner). Confirmed by the owner, 2026-12-13: "Those decisions make sense to me." | Recommendation 1; roadmap item 2.1 |
| 2026-12-13 | Talks and slides are cited when they are a primary source. Videos are not cited as primary sources; the owner's leaning is that a relevant video may be noted in a footnote ("Maybe we can note relevant videos in a footnote?"). How a video appears in a footnote is left to 2.1 (owner). Confirmed by the owner, 2026-12-13: "Those decisions make sense to me." The footnote stays a leaning. | Recommendation 3; roadmap item 2.1 |
| 2026-12-13 | Software is cited by its GitHub or GitLab repository by preference, crates.io only where no repository serves: "a rule of thumb more than an absolute" (owner). | Recommendation 4; roadmap item 2.1 |
| 2026-12-13 | "You have my permission to download pdfs, or ask for it when you need it." (owner). The project's own rule, not the owner's words: downloaded PDFs go in the gitignored `build/` and are never committed (licences; the roadmap's invariants and `AGENTS.md`, "Conventions"). | Method; the talk trial |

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

**Talk and web-page trials with a PDF** (after the owner's leave to
download PDFs, 2026-12-13): iq's NVSCENE 2008 slides,
`https://iquilezles.org/articles/nvscene2008/rwwtt.pdf`, downloaded to
`build/refs/pdf/rwwtt.pdf` (6.1 MB, 57 pages, not committed); fields
read from its own text with `pdftotext` (title slide: "Rendering Worlds
with Two Triangles / with raytracing on the GPU / in 4096 bytes",
"Iñigo Quilez – iq/rgba", "August 22 at NVSCENE 08"). No PDF of an
iquilezles.org article exists yet (the owner will save them); its
`MANUAL=` run used the slides PDF as a stand-in file only to reach
`bibtool`'s checks, and nothing it wrote was kept.

**Readability.** Each page was fetched with
`curl -A 'dreamfly-bibtool/1 (Python urllib)'` (`workflow.json`'s user
agent), and iquilezles.org also with Python's `urllib`; failures were
retried once in the browser pane (`navigate`, then the page text). Where
a site showed a bot check, nothing was done to get past it.

## Findings

### Findings table

"Likely needs" is an estimate (inferred). Its basis is given in the
column: "index" counts the iquilezles.org articles on the topic's
outline (listed under "Read"); "app-mvp" counts its dependency list;
"guess" is a guess from the seeds. "Adds today" and "Readable" were
**measured**.

| Kind | Likely needs (basis) | Tried | Adds today | Readable for an annotation | What fails | Issue |
|---|---|---|---|---|---|---|
| Papers with a Crossref DOI | 8–12 (guess) | Hart 1996, Perlin 1985, Perlin 2002, Musgrave 1989, Mandelbrot 1968 | Yes | ACM: Crossref abstract (3/3); Springer page (Hart); SIAM: no Crossref abstract, page 403 | Nothing new; Mandelbrot 1968's abstract unreadable by script (the known SIAM case, `REFERENCES.md` §3) | — |
| Papers with a DataCite DOI (Eurographics) | 1–3 (guess) | Keinert 2014 | Yes, but as `@misc` | Yes (diglib page carries the abstract) | Conference paper written as `@misc` with a `journal` field, which the style does not print: the venue is lost; no pages | 13 |
| Books | 1–3 (guess) | Real-Time Rendering 2008 and 2019 | Yes | No abstract anywhere | No `edition` field; the 2019 record's three authors match the publisher's byline, but its "about the authors" has six; `REFERENCES.md` §1 has no rule for a work without an abstract | 12 |
| Book chapters | 1–3 (guess) | Musgrave, "Procedural fractal terrains", Texturing and Modeling 2003 | Yes | No abstract | Name split `Kenton Musgrave, F.` (key `kentonmusgrave2003procedural`); booktitle without subtitle or edition; no editors | 12 |
| Book chapters online, no DOI (GPU Gems) | 0–2 (guess) | Geiss 2007, GPU Gems 3 ch. 1 | No | Yes (page 200 to scripts) | Unknown host; `MANUAL=incollection` refused | 6, 12 |
| Web articles (iquilezles.org) | 12–17 (index: 17 candidates) | fbm, morenoise | No, not even from a saved PDF | Browser only: the four HTML pages tried answer scripts 404; the one PDF tried answers 200 | Unknown host; `MANUAL=misc` refused; `MANUAL=` checks the `url` by fetching it and gets the 404 | 6 |
| Shadertoy shaders | 3–6 (guess) | `4ttSWf` | No | No: 403 Cloudflare check to scripts, API and browser pane | Unknown host; nimitz's cloud shader cannot even be identified from Shadertoy | 6 |
| Talks and slides | 1–3 (guess) | iq, NVSCENE 2008 slides | Only as `MANUAL=inproceedings` with the slides PDF | Yes (PDF, downloaded by script) | A talk written as a proceedings paper (`booktitle = {NVSCENE 08}`); no type for a talk | 11 |
| Videos (not primary sources; footnote at most) | 1–2, outside the totals (the Rainforest making-of, on YouTube and Bilibili, counted once; `tcS3WD`'s Bilibili recording) | YouTube `BFld4EBO2RE`, Bilibili `BV1Da4y1q78H` | No | YouTube: metadata by script (oEmbed, page JSON); Bilibili: browser only (412 to scripts) | Unknown host; title in Chinese on Bilibili | 11 |
| Software on GitHub | 6–7 (app-mvp: wgpu, winit, egui with its two integration crates, bytemuck, glam, pollster; a logger) | wgpu, egui, winit, glam-rs, bytemuck, pollster | Yes | Yes | Pinned to the default branch's head, not the released version the build uses; organisation authors; key year is the commit's | 14 |
| Software on crates.io | 0 (repository preferred, owner) | `crates.io/crates/wgpu` | No | Yes (API: version, repository, licence) | Unknown host | 14 |

"Unknown host" is the same refusal for every non-forge URL, quoted once
under "Measured: `bib-add`" below.

**Totals** (from the table; videos and crates.io left out): 33–56
sources. Those `bib-add` adds today, some with the faults listed (Crossref
and DataCite papers, books, chapters, GitHub, talks as `inproceedings`):
18–31. Those it cannot add (iquilezles.org articles, Shadertoy shaders,
online chapters without a DOI): 15–25, and they are the core of the
topic.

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
authors, as does Routledge's byline, though Routledge's author notes
cover six (under "Read").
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
(before the slides were downloaded; with them, below).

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
`bibtool.py check` with its 15 trial entries and the existing
`shewchuk1997adaptive` (`ok … (16 entries)`), so none of these problems
is caught by the check.

**Talk with its slides PDF.** With the slides downloaded,

```sh
make -C tex bib-add BIB=… MANUAL=inproceedings PDF=…/build/refs/pdf/rwwtt.pdf \
  AUTHOR='Quilez, Iñigo' \
  TITLE='Rendering Worlds with Two Triangles with Raytracing on the {GPU} in 4096 Bytes' \
  BOOKTITLE='NVSCENE 08' YEAR=2008 URL=https://iquilezles.org/articles/nvscene2008/rwwtt.pdf
```

printed

```
url: https://iquilezles.org/articles/nvscene2008/rwwtt.pdf answers
manual @inproceedings entry: no record is fetched; every field below was given with --author/--title/--booktitle/--year/--url, read from the PDF rwwtt.pdf or a page the PR names. Check each against its source:
    author = {Quilez, Iñigo}
    title = {Rendering Worlds with Two Triangles with Raytracing on the {GPU} in 4096 Bytes}
    booktitle = {NVSCENE 08}
    year = {2008}
    url = {https://iquilezles.org/articles/nvscene2008/rwwtt.pdf}
pdfsource: rwwtt.pdf (the local PDF that backs the overrides above)
quilez2008rendering
```

and the scratch file still passed the check (`ok … (17 entries)`). So a
talk can be added today, but only by calling it a conference paper: the
style prints "In NVSCENE 08", with nothing saying it is a talk or slides,
and the title's three lines had to be joined into one by hand.

**Web article from a saved PDF.** The command the owner's saved PDF would
need,

```sh
make -C tex bib-add BIB=… MANUAL=misc PDF=<saved fbm.pdf> AUTHOR='Quilez, Inigo' \
  TITLE='{fBM}' YEAR=2019 URL=https://iquilezles.org/articles/fbm/
```

gives `error: --manual takes one of inproceedings, mastersthesis,
phdthesis (another type needs a test and the owner's agreement)` (with
the stand-in PDF; with a path that does not exist yet, `error: --pdf
names no file: …/fbm.pdf` comes first). Forcing the type to
`inproceedings` (`BOOKTITLE='iquilezles.org'`) only reaches the next
check, which fetches the `url`:

```
error: fetching https://iquilezles.org/articles/fbm/ failed: HTTP 404 Not Found
```

So the owner's saved PDF is not enough today: `bibtool` needs a type for
a web page and a `url` check that does not rely on the site answering a
script.

### Measured: reading the text

| Source | Script | Browser pane |
|---|---|---|
| `https://iquilezles.org/articles/fbm` (and `…/morenoise`, `…/articles`, the home page) | `…/articles/fbm` redirects (301) to `http://iquilezles.org/articles/fbm/`, then to `https://iquilezles.org:443/articles/fbm/`; `https://iquilezles.org/articles/fbm/` asked directly also answers **404** with the site's "page not found" page; same with curl's own agent, Python's `Python-urllib/3.13`, and `Accept` headers | `https://iquilezles.org/articles/fbm/`: 200, full text ("fBM - 2019"; "value noise derivatives - 2008"); `meta author` = Inigo Quilez |
| iq's NVSCENE 2008 slides (`…/articles/nvscene2008/rwwtt.pdf`) | **200**, `application/pdf`: the site serves its PDFs to scripts | — |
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
  outline (roadmap, 3.3) are these 17, of which 12–17 are likely cited:
  FBM, value and gradient noise derivatives, domain warping, raymarching
  terrains, raymarching SDFs, smooth minimum, domain repetition, soft
  shadows, normals for SDFs, FBM detail in SDFs, ellipsoid SDF, outdoors
  lighting, better fog, filtering procedural textures, the 3D SDF index,
  biplanar mapping. The index says the code snippets are MIT and "the
  mathematical/shader art is protected".
- Routledge's page for Real-Time Rendering, fourth edition (ISBN
  9781138627000), names Akenine-Möller, Haines and Hoffman in its byline,
  as Crossref does, and has "about the authors" text for six, adding
  Angelo Pesce, Michał Iwanicki and Sébastien Hillaire. Which is right
  was not settled (the book's cover and title page were not seen); it is
  a question for the owner when the book is cited.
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
- **Talks**: besides iq's NVSCENE 2008 slides (tried), the topic's
  atmosphere and terrain sections will likely reach for course notes such
  as SIGGRAPH's "Advances in Real-Time Rendering" (slides PDFs on a web
  site, no DOI); none other was fetched.

### Not covered

No saved PDF of an iquilezles.org article exists yet, so a web-page
entry was tried only up to `bibtool`'s refusals. Other web hosts
likely to appear (Wikipedia, personal blogs, `pouet.net`, The Book of
Shaders) were not tried; they would give the same `unknown host` refusal.
No arXiv, PMLR or GitLab source came up in the seeds.

## Recommendation

Item 2.1 must design, in this order of how much of the topic depends on
it, and within the owner's decisions of 2026-12-13 (Decisions above):

1. **A web page cited from the owner's saved PDF of it** (Decisions,
   primary sources first): an entry type for a web page (`@misc` with
   `url`, `urldate`, and author, title and year as the page shows them),
   read from the PDF, with a `url` check that does not depend on the site
   answering a script, since iquilezles.org answered every page tried with 404
   and today's `MANUAL=` check refuses on it. Today `MANUAL=misc` is
   refused outright (issue 6).
2. **A Shadertoy source** that never needs Shadertoy to answer a script:
   the entry's fields and the annotation from an owner-supplied copy
   (a saved PDF of the page, or the `prompts/example_*/NOTES.md` form:
   title, author, date, licence, description), with the copy's licence
   deciding whether it is committed (issue 6).
3. **Talks and slides as a kind of their own** (Decisions): `MANUAL=` with
   the slides PDF works today only by calling the talk an
   `inproceedings`; 2.1 decides the type and fields of a talk (event,
   date, "slides"). Videos are not primary sources; whether and how a
   video is noted in a footnote is for 2.1 (issue 11).
4. **Software by repository** (Decisions): GitHub or GitLab, crates.io
   only where no repository serves; pinning the entry to the release tag
   the build uses (`Cargo.lock`), and the organisation-author question
   (issue 14).
5. **Smaller fixes**, which may not need a design but should be named in
   it: book and chapter records (edition, editors, authors, names split
   wrongly, when no PDF is at hand; what a book's annotation is read
   from, issue 12); Eurographics/DataCite DOIs as `@inproceedings`
   (issue 13); the refusal message for an unknown host (issue 6); a
   documented scratch `BIB=` (issue 15).

`REFERENCES.md` §1's rule (read at least the abstract) has to say what
replaces the abstract for a web page, a shader and a talk, since none of
them has one; for a web page and a talk, the owner's decision makes it
the saved PDF or the slides themselves.

**What would change this:** a kind the owner decides not to cite drops
out of 2.1. Where 2.1's proposal lives stays open (the roadmap's open
question; issue 7); the findings touch only managed files (`bibtool`,
`REFERENCES.md`, `tex/AGENTS.md`, the `.bst`), which suggests the code
change is in sally_workflow whichever repository holds the design.

## Follow-ups

- Done in this PR: issues 6 and 11–15 in `sally_workflow-issues.md`;
  "Expected, not yet met" there; the roadmap's 1.1 tick, its item 2.1
  entry rewritten to the kinds found and the owner's decisions, its
  Decisions rows and Changes line, and a Step note.

## Open questions

- [x] Does the topic cite videos and talks in the paper? Decided by the
  owner, 2026-12-13 (Decisions): talks and slides yes, when a primary
  source; videos not as primary sources, perhaps in a footnote.
- [x] Is a crate cited by its repository or by crates.io? Decided by the
  owner, 2026-12-13 (Decisions): by repository, as a rule of thumb.
  Pinning to the release's tag is 2.1's to design.
- [ ] How many authors does Real-Time Rendering's fourth edition have
  (three in Crossref and the publisher's byline, six in its author
  notes)? For the owner, when the book is cited.
