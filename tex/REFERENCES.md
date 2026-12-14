<!-- Managed by sally_workflow (https://github.com/SallySoul/sally_workflow): do not edit it here; change it there and run tools/workflow/sync.py. -->
# Finding, verifying and annotating references

How to build a topic's annotated reference list
(`shards/<topic>/references.tex`) and add its entries to `bib/dreamfly.bib`.
The bibliography rules are in [AGENTS.md](AGENTS.md#bibliography); prose
follows [STYLE.md](STYLE.md). This guide records what worked for the first
annotated reference lists written with this `tex/` setup. Revise it (in
sally_workflow, which manages it) as topics teach more.

## 1. The rule that matters most

**Describe a work only after reading at least its abstract**, from the
publisher, arXiv, ADS or HAL (an open archive of the authors' own
deposits, §3). Never from memory. The "what it is" sentence must
say no more than the abstract does. If you cannot read the abstract, leave
the work out and list it in the hand-over (§6). Do not cite a substitute in its place
unless its own abstract supports the reason (for example, a later paper
whose abstract describes the earlier algorithm).

What stands in for the abstract of a work that has none:

- a web page: its own text in the saved PDF, at least its opening up to
  its first section;
- a Shadertoy shader: its description and code comments in the owner's
  copy (saved PDF or notes), with the copy named in the hand-over;
- a talk: its slides, at least the title slide and any outline or summary
  slide;
- a book: the publisher's description and table of contents; a
  chapter: its introduction when a copy is at hand (a chapter online: its
  saved page), else the book's;
- software: its README at the pinned tag (or commit).

The "what it is" sentence says no more than that text.

A video is never a bibliography entry: talks and slides are cited, videos
are not. The project's `STYLE-project.md` says how, if at all, a video is
noted.

## 2. Workflow

1. **Scope.** Take the breadth and headings from the topic's proposal. Stay
   inside them; note out-of-scope works in the hand-over instead.
2. **Candidates.** Start from the owner's list and the core paper's
   reference list (§3). Aim for quality over count: 20 to 35 works for a
   topic is plenty.
3. **Confirm each work exists and find its DOI** (Crossref query, §3).
4. **Read the abstract** (§3). Drop works whose abstract shows they do not
   fit. A suggested citation can turn out to be about something else.
5. **Add** with `make -C tex bib-add DOI=…` (or `ARXIV=…`; `URL=…` for code
   on GitHub or an allowed GitLab host, with `TAG=` for the release the
   build uses, §4; or a PMLR paper page; `MANUAL=…`
   with the owner's PDF for a work no source serves:
   `MANUAL=inproceedings|phdthesis|mastersthesis|webpage|talk|incollection`, and
   `NOTES=` for a Shadertoy page backed by the owner's `NOTES.md`, §4).
   Prefer the DOI of the version of record. Review every conversion
   `bib-add` prints (§4). If a fetch fails, record it and move on.
6. **Write the entry** (§5), then run the cutting pass.
7. **Check:** `make -C tex check-shard SHARD=<topic>/references`, then
   `make -C tex check selftest arxiv-smoke`.
8. **Hand-over** (§6). The list is an owner-review gate: stop there.

## 3. Where abstracts can be read

Use scripts against public APIs. Keep them in your scratchpad, not the
repository.

| Source | How | Notes |
|---|---|---|
| Crossref | `https://api.crossref.org/works/<doi>`; search with `works?query.bibliographic=<authors title>` | Finds DOIs. The `abstract` field is the publisher's deposit, often missing for older papers. The `reference` field lists a paper's references with DOIs: the quickest way to mine a core paper's bibliography. |
| OpenAlex | `https://api.openalex.org/works/doi:<doi>` gives the work's id `W…`; `works?filter=cites:W…` lists works citing it | Forward citation chasing. Without an API key, a small free daily budget is shared per IP address; do not sign up for a key unasked. |
| Semantic Scholar | `https://api.semanticscholar.org/graph/v1/paper/DOI:<doi>/citations?fields=title,externalIds` | Forward citations with DOIs or arXiv ids where known; a second source when OpenAlex's budget runs out. Rate-limited without a key. |
| arXiv | `http://export.arxiv.org/api/query?search_query=…` or `?id_list=…` | Full abstracts; the entry names the journal DOI when there is one. Wait about 3 s between requests. |
| Springer | `link.springer.com` article and chapter pages | Can be fetched directly; the abstract is in `id="Abs1-content"`. |
| Oxford Academic, AIP | through the `web-fetch` agent | Readable that way (Oxford's abstract shows even when the article is paywalled). The browser pane got a bot check. |
| ADS | `scixplorer.org` in the browser pane: search `doi:"<doi>"`, open the record | Good for astrophysics and some CS (it had the SC14 paper). Several `doi:"…"` terms joined by `OR` work; a DOI with parentheses breaks the query parser. |
| HAL | the search API, `https://api.archives-ouvertes.fr/search/?q=…&fl=halId_s,title_s,authFullName_s,producedDateY_i,doiId_s,abstract_s`, with `q=doiId_s:"<doi>"`, `q=title_t:(<words>)` or `q=halId_s:<id>` | The French open archive (`hal.science`), good for INRIA and other French authors. Its web pages put up a bot check (do not try to get past it); the API answers scripts and returns the abstract. A record is the authors' deposit and may lack the DOI, so search by title too, and check that it is the same work as the DOI: title, authors and year (a deposit's year may be the preprint's). HAL is a source only for the abstract; the venue, year and pages still come from the DOI's record through `bib-add`. |
| PMLR | `proceedings.mlr.press/v<N>/<id>.html` pages, fetched directly | Abstract and PMLR's BibTeX on the page; `bib-add URL=` takes the BibTeX. PMLR registers no DOIs. |
| Eurographics Digital Library | `diglib.eg.org` item pages, fetched directly (the DOI's `url`, `…/handle/10.2312/<id>.<first>-<last>`) | The abstract is on the page. Its DOIs (`10.2312/…`) are registered with DataCite, not Crossref (Crossref's API has no record); `bib-add DOI=` writes them as `@inproceedings` (§4). |
| Handle System | `https://hdl.handle.net/api/handles/<prefix>/<suffix>` | Confirms a handle exists and names the repository page it points to. UT Austin's DSpace (Texas ScholarWorks) answers scripts with 403 even through its REST API and OAI-PMH; read its item page in a browser. |
| Authors' pages | the authors' own publication lists and copies (e.g. `www3.cs.stonybrook.edu/~rezaul/pubs.html`) | An authors' copy may not print its venue, year or pages; their publication list often does. Usable for `MANUAL=` fields the PDF lacks, named in the hand-over. |
| iquilezles.org | the owner's own browser, for the articles | The HTML pages answer scripts 404: the owner reads them in their own browser and saves a PDF (`MANUAL=webpage`, AGENTS.md); do not send the browser pane there. Its PDFs (talk slides) are served to scripts. A page's year is on the page ("fBM - 2019"); its author is in `<meta name="author">` and on the site's about page. |
| Shadertoy | none by script, API or the browser pane | 403 (a bot check) everywhere. The owner reads it in their own browser: their saved PDF or `NOTES.md` is the source (`MANUAL=webpage`, AGENTS.md). |
| YouTube | oEmbed (`https://www.youtube.com/oembed?url=<video url>&format=json`) and the page's JSON | Readable by script: title and channel of a video, for a note (a video is never an entry, §1). |
| Bilibili | the owner's browser | Answers scripts 412. A title in Chinese cannot be set by pdfLaTeX; give it translated in brackets. |
| crates.io | `https://crates.io/api/v1/crates/<name>` | Names a crate's repository and versions: cite the repository (`URL=… TAG=…`), not crates.io. |
| Internet Archive | `https://archive.org/wayback/available?url=<url>` | A URL check only: `bib-add` asks it whether it holds a snapshot with status 200 when a site refuses scripts (AGENTS.md). Never cited in place of the page. |
| ScienceDirect, ACM DL, SIAM | none found | Refuse automated access (403 or a Cloudflare bot check). **Do not try to get past a bot check.** Look for an arXiv, ADS or HAL copy; otherwise leave the work out and list it. |

## 4. Fetched-metadata quirks

`bibtool` fixes the known ones (see AGENTS.md); check its printed
conversions anyway.

- **All-caps records** (World Scientific) are title-cased, so an acronym in
  such a title loses its case (`TESS` becomes `Tess`). Ask the owner for
  the title from the paper and pass `TITLE='{TESS}: …'`.
- **Titles cut short at the source** (Crossref, for some ACM papers). Ask
  the owner for the full title from the paper and pass `TITLE=`.
- **No authors or title, or a title in Unicode maths** (Crossref's
  `10.1115/1.2960953` has neither; `10.1090/s0025-5718-1995-1270625-9`
  writes `𝑂(√Δ𝑥)`, which pdfLaTeX cannot set). Only with a local PDF of the
  paper: read the authors and title in the PDF's own text (`pdftotext`),
  then pass `PDF=… AUTHOR='…' TITLE='…'` (AGENTS.md). Keep the fetched
  title's case style, brace proper nouns and brace maths
  (`{$O(\sqrt{\Delta x})$}`), which the style would otherwise lowercase. Never from memory; without the
  PDF, record the fetch as failed. Say in the hand-over how each value was
  checked against the PDF.
- **Year and month** are the print issue's when Crossref has one, so a key
  may differ from the online date (`pakmor2016improving`).
- **Software** (`URL=`): GitHub, or an allowed GitLab host (`gitlab.com`
  and FAU's `i10git.cs.fau.de` for pystencils and lbmpy, built into
  `bibtool`, and the hosts in `workflow.json`'s `bibtool.gitlab_hosts`).
  Cite the canonical repository, not a GitHub mirror of a GitLab project.
  Code once kept in Subversion may have moved: look for the forge that now
  carries its history.
  Without a `CITATION.cff` the authors come from the crate's `Cargo.toml`
  at the pin (`CARGO_TOML=<crate>/Cargo.toml` for a crate in a workspace;
  `authors.workspace = true` is followed to the root's
  `[workspace.package]`; a workspace root with no `[package]` gives its
  `[workspace.package]` authors), else the forge owner's name
  (`{pycodegen}`). A root `Cargo.toml` that is missing or that `bibtool`
  cannot read is skipped with a line saying why (a repository that is not
  Rust has none).
  `bib-add` prints which. When it is the owner's name, or `Cargo.toml`'s
  authors look doubtful (one maintainer of a large project, an
  organisation for a personal crate), ask the owner for the authors
  (`AUTHOR=`).
  **Pin the release the build uses:** read the crate's version in
  `Cargo.lock`, find its tag in the repository's tag list (`v31.0.1`;
  workspaces often tag `<crate>-v<version>`) and pass `TAG=`; the entry's
  note is `Version <tag>, commit <sha>, <date>` and its year the tagged
  commit's. Without `TAG=` the default branch's head is pinned (code that
  is not a dependency of the build). A dependency bump that changes a
  cited crate's version needs a new `bib-add` with the new tag.
  Another host is refused with what to do instead (a web page or talk is a
  `MANUAL=` entry); for code on another forge, list the work in the
  hand-over and propose adding the host (AGENTS.md, "Bibliography").
- **Eurographics papers** (`DOI=10.2312/…`, DataCite): the record is a
  `@misc` with the conference as `journal`, which neither style prints;
  `bib-add` writes `@inproceedings` with it as `booktitle`, and `pages`
  from the handle's suffix (`….001-008` to `1--8`), and prints the
  conversion. `keywords`, `language` and the upper-case `doi` are kept as
  fetched. `bib-check` refuses any `@misc` with a `journal`.
- **Books and chapters with a DOI**: Crossref's records may lack the
  edition (editions then differ only by year) or the editors, or split a
  name wrongly (`Kenton Musgrave, F.` for F. Kenton Musgrave's chapter,
  `10.1016/b978-155860848-1/50045-0`). Fix them with rows in the
  project's corrections table (AGENTS.md, "Bibliography"): `"fetched":
  null` adds `edition` or `editor`, a row on `author` re-splits the name,
  and the key follows the corrected name. Each row names its source (the
  publisher's page, the book's front matter) and needs the owner's
  agreement. A record whose author count the publisher's own pages
  disagree on is a question for the owner, settled from the book.
- **A book chapter online with no DOI** (a chapter of an online book on a
  vendor's site): `MANUAL=incollection` from a PDF of the chapter's page
  the owner saved, with `BOOKTITLE=`, `PUBLISHER=`, `YEAR=` and, if the
  page gives them, `EDITORS=`, `CHAPTER=`, `PAGES=` (AGENTS.md); the URL
  is checked as for a web page.
- **A name split wrongly** in a way `SURNAME=` cannot fix (Crossref gives
  `10.1145/800076.802486` as `Jia-Wei, Hong`, key `jiawei1981complexity`):
  with a local PDF, `bib-refresh KEY=… PDF=… AUTHOR='Hong, Jia-Wei and
  Kung, H. T.' REKEY=1` (or `bib-add DOI=… PDF=… AUTHOR=…`). `AUTHOR=` may
  only re-split the fetched names; anything else is refused.
- **PMLR** (`URL=https://proceedings.mlr.press/v<N>/<id>.html`): PMLR's
  BibTeX, without `abstract` and `pdf`; its month (`06--11 Jul`, the
  conference days) becomes `jul`.
- **No record anywhere** (ACM's `10.5555/…` ids do not resolve at doi.org,
  e.g. SODA 2008; theses behind a DSpace that refuses scripts): only with
  a local PDF, `bib-add MANUAL=inproceedings|phdthesis|mastersthesis PDF=…
  AUTHOR=… TITLE=… YEAR=… URL=…` plus `BOOKTITLE=` [`PAGES=`] or `SCHOOL=`
  (AGENTS.md). Read each value from the PDF, or from a page named in the
  hand-over when the PDF does not print it (venue, year and pages of an authors'
  copy). `URL=` is a handle, landing page or the authors' copy, and must
  answer, or be confirmed as for a web page (below). Without the PDF, list the work as pending in the hand-over.
- **Web pages, Shadertoy shaders and talks**: `MANUAL=webpage` (a
  Shadertoy shader included, `URL=https://www.shadertoy.com/view/<id>`)
  or `MANUAL=talk`, from a PDF the owner saved (or, for a Shadertoy page,
  the owner's `NOTES.md`), with `ACCESSED=` the day it was saved or read
  and, for a talk, `EVENT=` (AGENTS.md); a talk with a DOI goes through
  `DOI=`. For every `MANUAL=` kind, if the site refuses scripts, `bib-add`
  asks the Internet Archive and prints its snapshot; if neither confirms
  the URL, the owner opens it in their own browser and saves a PDF, then
  `OWNER_CHECKED=1`, named in the hand-over. A web page with no year
  takes the access year: name each such entry in the hand-over, since the
  owner decides whether it is fit to cite.
- To pick up a later fix in an existing entry, run `bib-refresh KEY=…`.
  `REKEY=1` only while no document cites the key; update every
  `\cite` of the old key in the same change.

## 5. The entry format

```latex
\shardtopic{<topic>}
\section{References: <topic title>}\label{<topic>:sec:references}
\subsection{<related-work heading>}\label{<topic>:sec:ref-<slug>}
\begin{description}
  \item[\citet{key}] What the work is, in one sentence, from its abstract.
    Why this topic cites it, in one sentence, in terms of our design.
\end{description}
```

- **Reading past the abstract** (owner, 2026-12-08). When a long form
  uses more of a work than its abstract (the full text, or files in a
  software repository), widen that work's annotation in the same PR: add
  a sentence starting with what was read (e.g. "Full text (arXiv
  2002.11054v2):" or the file paths at the pinned commit), covering every
  claim the long form makes from it. The rule of §1 still holds: the
  abstract is the minimum, and nothing is described beyond what was read.
- Sub-group a long heading with `\paragraph{…}`.
- "Why" sentences about our own design must match the design docs; cite
  nothing the docs do not say we do.
- chktex catches the idioms in [STYLE.md](STYLE.md) §8 (`\@.` after an
  all-caps word, labels on the heading's line, no `--` between names).

## 6. The hand-over

In the session's final message, and briefly in the proposal's Step notes
(the PR description stays short; `tex/WORKFLOW.md`, "Gates"), list:
- every key added, with its one-line reason;
- works considered but left out, and why (no access, does not fit, cut for
  length);
- fetches that failed;
- each manual entry's sources: where each field was read, the about page
  read for an author, entries whose year is the access year, URLs added
  with `OWNER_CHECKED=1`, and a shader's licence as its page states it;
- anything not verified: abstracts read only as a paraphrase, metadata kept
  as fetched, "why" sentences the owner should check against the design.
