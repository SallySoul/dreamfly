<!-- Managed by sally_workflow (https://github.com/SallySoul/sally_workflow): do not edit it here; change it there and run tools/workflow/sync.py. -->
# tex/AGENTS.md

LaTeX publications for `dreamfly`. This file describes what exists now.
It, the build files and the other guides here are managed by
sally_workflow (`workflow.lock` lists them): change them there, never
here.

**Design docs are the source of truth for design.** LaTeX is for
publication. When a paper and a design doc disagree, fix the paper.

**Write in the style of [STYLE.md](STYLE.md)**, including its cutting pass,
which is the last step of every edit.

**Finding and citing literature** (a topic's `references.tex`, new
`dreamfly.bib` entries): follow [REFERENCES.md](REFERENCES.md).

**Writing a topic** (scope proposal, references, long form, short form,
each stage reviewed by the owner): follow [WORKFLOW.md](WORKFLOW.md)
(Claude Code: `/tex-topic`).

## Layout

- `shards/<topic>/*.tex`: shard files (below). Topics are named for content
  (`ghost-search`), not for proposals.
- `preamble/dreamfly.sty`: every package and document-wide macro shared
  with other projects (managed); `preamble/dreamfly-local.sty`, if
  present, the project's own (seeded; loaded last).
- `preamble/shard-driver.tex`: compiles one shard file alone (`article`).
- `docs/<document>/main.tex`: top-level documents (class, front matter,
  `\input` of shards).
- `shards/example*/`, `docs/example-*/`: **templates, not real content**
  (below). Copy them; do not turn them into a paper or cite them.
- `STYLE.md`, `REFERENCES.md`, `WORKFLOW.md`: prose style; how to find,
  verify and annotate references; the stages of writing a topic.
- `STYLE-project.md`, `WORKFLOW-project.md`, if present: the project's own
  terms and notation, and its own writing rules, figure vocabulary and
  open items (seeded; sync never writes them). Read each with the guide
  it extends.
- `selftest/`: known-bad fixtures for `make selftest`; not real shards.
- `Makefile`, `latexmkrc`, `.chktexrc`, `overfull.awk`: build and lint
  configuration.
- `texlive-packages.txt`: the TeX Live packages the build needs (managed);
  `texlive-packages-project.txt`, if present, those only this project's
  `dreamfly-local.sty`, shards or documents need (seeded).
- Output goes to `build/tex/` at the repo root (gitignored), never into
  `tex/` or `target/`.

## Templates

`shards/example/` (a topic with a citation, equation and labels),
`shards/example-crossref/` (a topic that `\shardref`s it), and
`docs/example-article/` and `docs/example-acm/` (documents assembling
both) are templates. They are also fixtures: `make check` resolves the
`\shardref` and checks citations against `dreamfly.bib` through them, and
`make arxiv-smoke` flattens `example-acm` by default. They are the
project's own files, not managed: keep them passing, and change them only
to improve them as templates.

## Shards

A shard file is a body fragment: section-level text, no `\documentclass`,
no `\begin{document}`. It **may** use standard LaTeX and anything
`dreamfly.sty` provides, with labels prefixed by its topic
(`\label{ghost-search:fig:halo}`). Its **first line** (after comments) is
`\shardtopic{<topic>}`, `<topic>` being its directory name. It **must not**:

- load packages or define document-wide macros (add them to
  `preamble/dreamfly-local.sty`, or, for every project, to `dreamfly.sty`
  in sally_workflow);
- use `\include` (only `\input`);
- need `-shell-escape` (no `minted`, `svg`, `pythontex`, `gnuplottex`);
- `\ref` another topic's labels: use `\shardref` (below).

**Every shard file passes the isolation check on its own:**

```sh
make -C tex check-shard SHARD=<topic>/<file>   # one file, e.g. example/long
make -C tex check                              # every shard file and document
```

It starts with the right `\shardtopic`, compiles with `-halt-on-error`,
`chktex` reports nothing (suppress a single line with `% chktex N` and a
reason), and the log has no undefined references or citations. Overfull
boxes are not checked here.

**Cross-topic references.** `Section~\shardref{<topic>}{<label>}`, e.g.
`\shardref{example}{example:sec:<section>}`. When `<topic>` is in the build (some
`\input` file has `\shardtopic{<topic>}`), it is `\ref{<label>}`, so a wrong
label fails as an undefined reference. Otherwise, as in a shard's isolation
build, it prints a bold **[<topic>]** placeholder and does not fail.
`shards/example-crossref/long.tex` is the template.

**Figure placeholders.** Until a figure exists, the body of its `figure`
float is `\figureplaceholder[<height>]{<description>}`: a framed box
`\linewidth` wide and at least `<height>` tall (default `4cm`), headed
**Figure placeholder**, holding what the figure shows and what data or
geometry it needs. Give the float the `\caption` and `\label`
(`<topic>:fig:…`, or `<topic>:short:fig:…` in a short form) the real
figure will have, so references work and page
counts stay honest. Under `acmart` the description is also the figure's
`\Description`. `shards/example/long.tex` is the template.

**Topic files** (owner, 2026-12-07; the routine is in
[WORKFLOW.md](WORKFLOW.md)):

- `references.tex`: the annotated reference list (REFERENCES.md §5).
  Never `\input` into a document.
- `long.tex`: the long form, thesis style, with figure placeholders.
- `short.tex`: the short form, written from the approved long form. It
  stands alone: no `\shardref` to its own long form, labels
  `<topic>:short:…` so both files can share a document. It may have
  figures, labelled `<topic>:short:fig:…`.
- **Figures live in the form that shows them.** A long form's figure
  floats are in its `long.tex`, a short form's in its `short.tex`. There
  is no figures shard, and a document's `main.tex` holds no figures but
  one: its `acmart` teaser.
- **The teaser** (owner, 2026-12-14). `acmart` sets a `teaserfigure` only
  when it comes before `\maketitle`, and shards are `\input` after it, so
  a document's teaser is in its `main.tex`, before `\maketitle`. It
  illustrates one topic's short form, a comment above it names that
  topic, and its label is `<topic>:short:fig:teaser`; a document has one
  teaser even when it assembles several topics. It is a
  `\figureplaceholder` until made, in that topic's figure vocabulary
  (the document check lists it at the line of `\maketitle`, where
  `acmart` typesets it). The
  short form does not refer to it by number: in `check-shard`'s build,
  which has no `main.tex`, the `\ref` would be undefined.
  `docs/example-acm/main.tex` shows where it goes.
- **Long refers to long, short to short.** A long form `\shardref`s only
  other topics' long-form labels (`<topic>:…`); a short form only
  short-form labels (`<topic>:short:…`). `\shardref` is `\ref` when the
  target topic is in the build, so a mixed reference fails in a document
  that has the other form. Documents pair long forms with long forms and
  short with short.

To add a topic: create `shards/<topic>/long.tex` (copy
`shards/example/long.tex` and change its `\shardtopic`), then run
`check-shard` on it.

## Documents

`docs/<document>/main.tex` sets the class and front matter and `\input`s
shards by **literal path relative to `tex/`**
(`\input{shards/example/long}`; latexmk runs from `tex/`). Copy
`docs/example-article` or `docs/example-acm` to start one.

```sh
make -C tex check-doc DOC=<document>   # one document; PDF in build/tex/docs/<document>/
make -C tex check STRICT=1             # also fail on overfull boxes (before submission)
```

A document check compiles, runs `chktex` on `main.tex`, and fails on
undefined references and on **multiply defined labels** (two files of one
topic in a document must not share a label). Overfull boxes over 1 pt are
listed with file and line but pass, unless `STRICT=1`. `\shardref`
placeholders (references to a topic the document leaves out) are listed
with file and line and never fail: rewrite them as prose, or add the topic,
before submitting. `\figureplaceholder` boxes are listed the same way and
never fail.

**Reading every shard.** `make -C tex all-shards` writes one PDF,
`build/tex/all-shards/main.pdf`, with every topic's `long.tex`, then every
`short.tex`, then every `references.tex` (templates left out), and the
bibliography. It generates its own `main.tex` in that directory, so it is
not a document under `docs/` and `make check` does not build it; it fails
only on a compile error.

**arXiv smoke test.** `make -C tex arxiv-smoke` (or `arxiv-smoke/<document>`;
default `example-acm`) proves nothing blocks an arXiv bundle; it is not a
bundler. After the document check it flattens `main.tex` with `latexpand
--expand-bbl` into one file in `build/tex/arxiv-smoke/<document>/`, copies
in the preamble's `.sty` files and every graphics file, and compiles there
with plain `pdflatex` (no latexmk, no BibTeX, no shell escape). It fails on
a missing `\input` file, a graphics path outside `tex/`, a compile error,
undefined references or citations, and any `\shardref` placeholder (allowed
in `check-doc`, but must be resolved or rewritten before bundling). It does
not fail on `\figureplaceholder` boxes (whether it should is open:
[WORKFLOW.md](WORKFLOW.md#known-open-items)).

After changing a check in the `Makefile`, run `make -C tex selftest`: it
requires every fixture in `selftest/` to fail for its stated reason.

## Bibliography

One file, `bib/dreamfly.bib`, used through natbib + BibTeX: cite with
`\citet{key}` / `\citep{key}`. The shard driver and every document end
with `\bibliography{dreamfly}` (style `workflow-plainnat`, or
`ACM-Reference-Format` under `acmart`).
`bib/workflow-plainnat.bst` is `plainnat` changed to keep titles' case,
print no URL beside a DOI, and say "pages" for an en-dash range; sync
writes it because `workflow.json` sets `bibtool.bst`.

**Never write a bibliography entry from memory.** Add one only with

```sh
make -C tex bib-add DOI=10.1007/PL00009321 SURNAME=shewchuk  # SURNAME optional
make -C tex bib-add ARXIV=0901.4107       # uses the DOI version if arXiv names one
make -C tex bib-add URL=https://github.com/<owner>/<repo>   # software (code) entry
make -C tex bib-add URL=https://github.com/gfx-rs/wgpu TAG=v31.0.1 \
  CARGO_TOML=wgpu/Cargo.toml   # a crate, pinned to the release the build uses
make -C tex bib-add URL=https://i10git.cs.fau.de/<group>/<project>   # GitLab, allowed hosts
make -C tex bib-add URL=https://proceedings.mlr.press/v306/afshani26a.html   # PMLR paper
make -C tex bib-refresh KEY=devillers2002walking   # re-fetch an entry in place
```

which fetches the entry from doi.org, arXiv, GitHub, GitLab or PMLR, inserts it sorted, and prints
its key, `<surname><year><word>` (first author's folded family name, year,
first title word that is not an article, preposition, conjunction or single
letter; `b`, `c`, ... on a clash). **If a fetch fails, record it and move on**
(list it in the hand-over; owner, 2026-12-04): never substitute another work or
fill in fields yourself. Fetched fields are kept as fetched except for fixed
conversions of source HTML to LaTeX (`&amp;` to `\&`, `<i>` to `\emph`,
`<sub>`/`<sup>`, whitespace, no space between converted markup and
punctuation (`\textsc{VORO++}: A`), month names such as Crossref's `June`
to BibTeX's `jun`, the primes U+2032 and U+2033 (ACM's `ICS′15`) to `'`
and `''`, which pdfLaTeX can set, `@inbook` with a `booktitle` to
`@incollection` (the styles print no venue for `@inbook`), a
Eurographics paper's DataCite record (`@misc` with the conference as
`journal`, publisher The Eurographics Association, which neither style
prints) to `@inproceedings` with that `booktitle` and, when it has none,
`pages` from its handle's suffix (`…stag.20141233.001-008` to `1--8`;
owner, 2026-12-13), a series
repeated at the end of its booktitle (`… - SODA ’06`) dropped, initials
cut off by a comma (`Vitter, Jeffrey,S.`) rejoined, venue names in one
form (owner, 2026-12-09: every `booktitle`, mixed case too, in title case,
each all-lower-case word capitalised but articles, prepositions and
conjunctions after the first word, words with a capital, digit or LaTeX
kept; a `series` or `collection` keeps its case, and an acronym with a
two-digit year is written with `’`: `SPAA00` and `ICS'15` to `SPAA ’00`
and `ICS ’15`), and title case for a title, booktitle, author or editor
field that is entirely upper case, as World Scientific's are:
`DEVILLERS, OLIVIER` to `Devillers, Olivier`; a title, author or editor
with any lower-case letter is never touched, but acronyms inside an
all-caps title come out as `Gpu`; the conversions table is in
`tools/bibtool/bibtool.py`'s docstring),
which `bib-add` lists: review them. For a DOI, `year` and `month` are the
print issue's when the record has one (Crossref's `published-print`, from
doi.org's CSL JSON), not the earlier online date: MNRAS 455 (2016) is
`pakmor2016improving`, not 2015. When the fetched title is cut short
(Crossref ends 10.1145/282918.282923 at "…computation of Voronoi") or an
all-caps title lost an acronym, stop and ask the owner for the title from
the paper and pass it as `TITLE='…'` (DOI and arXiv entries; braces protect
case, `{GPU}`). It must keep the fetched words in order and may only add
words at the end. Never fill `TITLE=` from memory. A field the source
gets wrong that none of these options can fix (Crossref's "Rezaul Alan
Chowdhury") goes in the project's corrections table, the JSON file that
`bibtool.corrections` in `workflow.json` names (the project's own, such as
`tex/bib/corrections.json`; sync never writes it), with the source that
shows the right value; adding a row, or the table, needs the owner's
agreement. **Books and chapters with a DOI** (owner, 2026-12-13) go
through `DOI=`, and what their record lacks or splits wrongly goes in
that table, each row naming the publisher's page or the book's front
matter as its source: a row with `"fetched": null` adds a missing
`edition` (Crossref gives some books none, so editions differ only by
year) or `editor`; a row on `author` re-splits a name (Crossref gives
Musgrave's chapter `10.1016/b978-155860848-1/50045-0` as `Kenton
Musgrave, F.`; the row writes `Musgrave, F. Kenton`). Rows apply before
the key is derived, so the key follows the corrected name. Not
`AUTHOR=`, which needs a PDF of the book. To pick up later
conversions in an entry already in `dreamfly.bib`, run `bib-refresh KEY=…`
(DOI, arXiv and PMLR entries; it takes `TITLE=` and `SURNAME=` too, keeps a
longer current title over a cut-short fetched one, and prints every
changed field: review them). It refuses to change a key unless `REKEY=1`,
which is only for a key no document cites. Never edit an entry by hand.
Use `SURNAME=` only when the source splits the family name wrongly
(Crossref gives Shewchuk's as "Richard Shewchuk"); it must be a trailing part of the fetched family name.
`URL=` cites a code repository on GitHub or on an allowed GitLab
instance (`gitlab.com` and FAU's `i10git.cs.fau.de`, home of pystencils
and lbmpy, built into `bibtool`, and the hosts in `workflow.json`'s
`bibtool.gitlab_hosts`; nested groups allowed). Other hosts, forges and
Subversion are refused, with what to do instead (a Shadertoy page is a
`MANUAL=webpage`, a video is not cited, a crate is cited by its
repository, with `TAG=`); adding a GitLab host is a one-line change to
`bibtool.gitlab_hosts` and needs the owner's agreement. It writes a
`@misc` entry pinned to the default branch's latest commit
(`note = {Commit <sha>, <date>}`, the commit's UTC date), or, with
`TAG=<tag>`, to the commit of that release tag (`note = {Version <tag>,
commit <sha>, <date>}`; the year, and so the key, is the tagged
commit's). **A crate the build uses is pinned to its release** (owner,
2026-12-13): read its version in `Cargo.lock`, find the matching tag in
the repository's tag list (`v31.0.1`; workspaces often tag
`<crate>-v<version>`), and pass `TAG=`; `bib-add` refuses a tag the
repository does not have (a branch name included) and, without `TAG=`,
prints a reminder. `bib-check` does not compare pins with `Cargo.lock`: when
a dependency bump changes a cited crate's version, add it again with the
new tag. The authors come from the repository's `CITATION.cff` when it
has one; else from the crate's `Cargo.toml` at the pin (`CARGO_TOML=<path
in the repository>`, default the root's `Cargo.toml`;
`authors.workspace = true` is followed to the root's
`[workspace.package]`, and a workspace root with no `[package]` gives its
`[workspace.package]` authors; each name as given, its `<email>` dropped, a name
with "developers", "contributors", "team", "authors" or "project" braced as
an organisation; the root's `Cargo.toml` is read for any repository, Rust
or not, and one that is missing or that `bibtool` cannot use is skipped,
with a line saying why, while a `CARGO_TOML=` file must be readable); else from the forge's metadata (GitHub: owner's display
name as author; GitLab: the namespace's name, braced for a group such as
`{pycodegen}`). The title is the repository's name. When the
`CITATION.cff`'s `preferred-citation` is a paper already in
`dreamfly.bib`, it is skipped; when it gives the software a DOI, `bib-add` refuses and
names the `bib-add DOI=…` to run. Check the author it prints, and where it
came from: a repository's owner may be a maintainer, a group or a mirror,
not the code's authors, and `Cargo.toml` may name one maintainer of a
large project, an organisation for a personal crate, or no one;
if so, stop and ask the owner for the author list and pass it as
`AUTHOR='Last, First and Last, First'` (BibTeX names, written as given;
only with `URL=` and no usable `CITATION.cff`; it replaces `Cargo.toml`'s
authors). Never fill `AUTHOR=` from memory. **PDF-backed overrides** (owner, 2026-12-05; split names,
2026-12-08): when a DOI record has no authors or title, a title pdfLaTeX
cannot set (Unicode maths), or a name split wrongly in a way `SURNAME=`
cannot fix (Crossref gives Hong Jia-Wei as `Jia-Wei, Hong`), and a local
PDF of the paper is at hand, pass `PDF=<path/to/paper.pdf>` with
`AUTHOR='Last, First and …'` (DOI only) and/or a `TITLE='…'` that need not
keep the fetched words. When the record has authors, `AUTHOR=` may only
re-split them (same names, same words, same author order), or it is
refused; for a key that changes, use `bib-refresh … REKEY=1` while no
document cites it. **Read both from the PDF's own text first**
(`pdftotext`, or the page for maths), never from memory. `bib-add` prints
the fetched and written values; the entry records the PDF's basename in a
`pdfsource` field (BibTeX ignores it). Without `PDF=`, `AUTHOR=` with a
DOI is refused and `TITLE=` keeps the words-in-order rule. Brace maths in a
title, `{$O(\sqrt{\Delta x})$}`, or the bibliography style lowercases it.
Make expands `$`, so write `$$` for maths in `TITLE=` (or run
`tools/bibtool/bibtool.py add --doi … --pdf … --title '…'` directly).
`bib-refresh` of an entry with `pdfsource` needs `PDF=` and the same
`AUTHOR=` / `TITLE=` again, or it refuses. `URL=` on a PMLR paper page
(`proceedings.mlr.press/v<N>/<id>.html`; PMLR has no DOIs) takes PMLR's own
BibTeX from the page, drops `abstract` and `pdf`, and turns its month
(`06--11 Jul`) into `jul`, printing each change; `TITLE=` works as for
arXiv, `AUTHOR=` is refused. **Manual entries** (owner, 2026-12-08; web
pages and talks, 2026-12-13): for a work with no record any source serves
(a SODA paper with no DOI, a thesis in a repository that refuses scripts,
a web page, a talk's slides), and only with a local PDF of it (for a web
page, one the owner saved from their browser):

```sh
make -C tex bib-add MANUAL=inproceedings PDF=… AUTHOR='…' TITLE='…' \
  BOOKTITLE='…' YEAR=2008 PAGES=501--510 URL=<authors' copy or landing page>
make -C tex bib-add MANUAL=phdthesis PDF=… AUTHOR='…' TITLE='…' \
  SCHOOL='…' YEAR=2007 URL=https://hdl.handle.net/<prefix>/<suffix>
make -C tex bib-add MANUAL=webpage PDF="$PWD/build/refs/pdf/page.pdf" \
  AUTHOR='…' TITLE='…' YEAR=2019 ACCESSED=2026-12-13 URL=https://example.org/page/
make -C tex bib-add MANUAL=talk PDF="$PWD/build/refs/pdf/slides.pdf" \
  AUTHOR='…' TITLE='…' EVENT='…' YEAR=2008 MONTH=aug ACCESSED=2026-12-13 URL=<slides>
make -C tex bib-add MANUAL=webpage NOTES=<path/to/NOTES.md> AUTHOR='{<user>}' \
  TITLE='…' YEAR=2016 ACCESSED=… URL=https://www.shadertoy.com/view/<id>
make -C tex bib-add MANUAL=incollection PDF="$PWD/build/refs/pdf/chapter.pdf" \
  AUTHOR='…' TITLE='…' BOOKTITLE='…' EDITORS='…' PUBLISHER='…' YEAR=2007 \
  CHAPTER=1 URL=<the chapter's page>
```

(`MANUAL=mastersthesis` like `phdthesis`; no other kinds.
`MANUAL=incollection` is a book chapter online with no DOI, such as a
chapter of an online book on a vendor's site (owner, 2026-12-13), from a
PDF of the chapter's page the owner saved; `EDITORS=`, `CHAPTER=` and
`PAGES=` are optional, and `EDITORS=` is not `EDITOR=` because Make
reads the environment's `EDITOR`. A chapter with a DOI goes through
`DOI=`. `PDF=` is read
from `tex/`, so give an absolute path.) A web page or a talk is a `@misc`
entry whose `howpublished`, written by `bibtool` and never given, says
what it is (`Web page`, `Slides of a talk at <EVENT>`), with
`note = {Accessed <ACCESSED>}`, the day the owner saved or read it: both
styles print `howpublished`, `url` and `note`. Its fields:

- `AUTHOR=` as the page or slides show it; if the saved PDF prints none,
  from the site's about page, preferred when there is one, else the page's
  `<meta name="author">`, named in the hand-over. A page that answers
  scripts with an error (iquilezles.org answers 404) is read by the owner
  in their own browser, who saves a PDF of it (and of its about page, if
  needed); never send the browser pane or a script past such a site. A site with no personal
  author takes a braced organisation name (`{The Khronos Group}`).
- `TITLE=` as the page's heading or the title slide shows it; a title
  spread over several lines of a slide is joined, its words and their
  order kept.
- `YEAR=` the year the page or slides show. A web page that shows none
  takes the access year (`bib-add` says so); whether such a page is fit to
  cite as a primary source is the owner's decision, so the hand-over names
  every such entry.
- `URL=` the page's canonical URL as the browser showed it when saved
  (with its trailing slash, if any), or the slides' URL.
- A Shadertoy shader is a web page (there is no shader kind), with
  `URL=https://www.shadertoy.com/view/<id>` (other forms are rewritten or
  refused), its author the Shadertoy user name, braced (`{<user>}`),
  unless the owner ties the user to a real name, and its year the page's
  "Created on" date. Shadertoy refuses scripts and the browser pane, so
  the source is the owner's: a PDF saved from their browser (`PDF=`), or
  their `NOTES.md` for the shader (`NOTES=`, a path from the project
  root, recorded as `notessource`; Shadertoy pages only). If the shader's
  source lives on GitHub, cite that repository with `URL=` instead.
- A talk with a DOI (some conference courses) goes through `DOI=`, not
  `MANUAL=talk`.
- A talk is cited from its slides or published notes only; one known only
  as a recording is a video, never a bibliography entry (the project's
  `STYLE-project.md` says how, if at all, one is noted).

Nothing is fetched except a check that `URL=` exists (a handle through the
Handle System's API). For every manual kind, theses and papers included,
the site is asked once; if it answers an HTTP error
(many refuse scripts), the Internet Archive's availability API is asked
whether it holds a snapshot with status 200, and `bib-add` prints its date
and address. **Never try to get past a site that refuses robots or
agents** (owner, 2026-12-13). If neither confirms the URL, `bib-add`
refuses: tell the owner, who opens it in their own browser and saves a PDF
of it; then add the entry with `OWNER_CHECKED=1` (any manual kind), which
`bib-add` prints, and name it in the hand-over. Read every value from the PDF's own text (or the
owner's notes); what the PDF does
not print (an authors' copy may not name its venue, year or pages) may come
from a web page such as an author's publication list, named in the hand-over with
what was read there. Never from memory. `bib-add` prints every field:
check each, and say in the hand-over where each came from. `bib-refresh` refuses
manual entries. Never change a key once a document cites it.

**What is committed.** The `.bib` entry and the owner's notes (facts and
the owner's own words, short quotes at most) are committed. A saved PDF
never is: keep it in `build/refs/pdf/` or the owner's own folder
(`pdfsource` keeps only its basename). A shader's code, frames or
recording enter the repository only if its stated licence lets a public
repository redistribute them and the owner agrees for that shader; one
that states no licence is treated as one we do not hold.

`make -C tex bib-check` (part of
`make check`) requires a `doi`, `eprint` or `url` on every entry, keys that
follow the convention (or are listed in `bib/grandfathered-keys.txt`),
sorted keys, no repeated DOI, arXiv id or `url`, a bare `month` that is one of
BibTeX's macros (`jan` … `dec`), no HTML left in fields, a `pdfsource`
that is a `.pdf` basename, and, on a manual entry (`pdfsource` or
`notessource` with no `doi`, `eprint` or PMLR `url`), exactly one of
`pdfsource` and `notessource` and type `@inproceedings`, `@incollection`,
`@phdthesis` or `@mastersthesis` with exactly its fields (`author`,
`title`, `year`, `url`, and `booktitle` [+ `pages`], `booktitle` and
`publisher` [+ `editor`, `chapter`, `pages`], or `school`), or `@misc` with `howpublished`
`Web page` or `Slides of a talk at <event>`, `author`, `title`, `year`,
`url` and `note = {Accessed YYYY-MM-DD}` (a real date, not after today nor
before `year`), and `month` on a talk only. A `notessource` must name an
existing `NOTES.md` from the project root, on a Shadertoy web page only; a
Shadertoy `url` must be `https://www.shadertoy.com/view/<id>`; a software
entry's `note` must be `Commit <40-hex sha>, <date>` or `Version <tag>,
commit <40-hex sha>, <date>`; and no `@misc` has a `journal` (neither
style prints it). `bib-add` and
`bib-refresh` apply the same rules to the file with the new entry in
place, before writing, and write nothing if it fails.

**Trying an entry** without touching `dreamfly.bib`: copy it (and
`bib/grandfathered-keys.txt`, if the project has one, which `bibtool`
reads beside the `.bib`) to a scratch file and pass its absolute path
(a relative `BIB=` is read from `tex/`):

```sh
mkdir -p build/refs && cp tex/bib/dreamfly.bib build/refs/scratch.bib
make -C tex bib-add BIB="$PWD/build/refs/scratch.bib" …
python3 tools/bibtool/bibtool.py check --bib "$PWD/build/refs/scratch.bib"
git diff --quiet tex/bib/dreamfly.bib   # unchanged
```

Tool tests: `/usr/bin/python3 -m unittest discover tools/bibtool`.

## Build

TeX Live 2025 (`TEXLIVE_YEAR` in the Makefile; the build refuses any other
year), `latexmk` with pdfLaTeX, GNU Make 3.81 compatible. `make -C tex clean`
removes `build/tex/` only.

**CI** is the common `tex` job of `tools/workflow/ci.py` (managed; a
project does not declare it): it runs the bibliography tool's tests,
`make -C tex check selftest` and `make -C tex arxiv-smoke` when `tex/`,
`tools/bibtool/` or the `.bib` change, on this machine's TeX Live, which
must be 2025.

**TeX Live packages.** `texlive-packages.txt` lists every TeX Live package
the managed files and the shared templates need, for a machine that
installs only those. A package that `dreamfly.sty` or a document class
needs goes there, in sally_workflow (the list is managed). A package only
this project needs (for its `dreamfly-local.sty`, its shards or its
documents) goes in `texlive-packages-project.txt`, the project's own
list in the same format, never upstream. An installer reads both files
when the second exists. `tlmgr info --list <file>` or `tlmgr search
--global --file <file>` names the package that provides a file.
