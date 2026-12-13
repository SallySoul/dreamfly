#!/usr/bin/env python3
# Managed by sally_workflow (https://github.com/SallySoul/sally_workflow):
# do not edit it here; change it there and run tools/workflow/sync.py.
"""bibtool: add and check entries of a project's one bibliography (workflow.json's "bib").

Software, PMLR and manual entries: "Software entries", "PMLR entries" and
"Manual entries" below; per-project settings: "Configuration". Standard
library only and Python 3.9 compatible, so it runs with macOS's
/usr/bin/python3 and needs no setup. Run through Make:

    make -C tex bib-add DOI=10.1007/PL00009321 [SURNAME=shewchuk] [TITLE=...]
    make -C tex bib-add DOI=... PDF=<paper.pdf> [AUTHOR=...] [TITLE=...]
    make -C tex bib-add ARXIV=0901.4107
    make -C tex bib-add URL=https://github.com/<owner>/<repo> [TAG=<tag>]
                        [CARGO_TOML=<path in the repository>] [AUTHOR=...]
    make -C tex bib-add URL=https://<gitlab host>/<group>/.../<project>
    make -C tex bib-add URL=https://proceedings.mlr.press/v<N>/<id>.html
    make -C tex bib-add MANUAL=inproceedings|phdthesis|mastersthesis PDF=<paper.pdf>
                        AUTHOR=... TITLE=... YEAR=... URL=<the work's url>
                        BOOKTITLE=... [PAGES=N--M] | SCHOOL=... [OWNER_CHECKED=1]
    make -C tex bib-add MANUAL=webpage PDF=<saved page.pdf> | NOTES=<NOTES.md>
                        AUTHOR=... TITLE=... [YEAR=...] ACCESSED=YYYY-MM-DD URL=...
    make -C tex bib-add MANUAL=talk PDF=<slides.pdf> AUTHOR=... TITLE=... EVENT=...
                        YEAR=... [MONTH=aug] ACCESSED=YYYY-MM-DD URL=...
    make -C tex bib-add MANUAL=incollection PDF=<saved chapter.pdf> AUTHOR=... TITLE=...
                        BOOKTITLE=... PUBLISHER=... YEAR=... URL=...
                        [EDITORS=...] [CHAPTER=N] [PAGES=N--M]
    make -C tex bib-refresh KEY=<key> [TITLE=...] [SURNAME=...] [REKEY=1]
                                      [PDF=... AUTHOR=...]
    make -C tex bib-check

or directly:

    python3 tools/bibtool/bibtool.py add --doi DOI | --arxiv ID | --url URL [--author A]
                                         [--tag TAG] [--cargo-toml PATH]
                                         [--title T] [--pdf PDF] [--surname S] [--bib FILE]
    python3 tools/bibtool/bibtool.py add --manual KIND --pdf PDF | --notes NOTES
                                         --author A --title T [--year Y] --url URL
                                         [--booktitle B [--pages P]] [--school S]
                                         [--publisher P] [--editor E] [--chapter N]
                                         [--accessed D] [--event E] [--month M]
                                         [--owner-checked] [--surname S] [--bib FILE]
    python3 tools/bibtool/bibtool.py refresh KEY [--title T] [--author A] [--pdf PDF]
                                             [--surname S] [--rekey] [--bib FILE]
    python3 tools/bibtool/bibtool.py check [--bib FILE]

Sources, never memory
---------------------
`add` fetches an entry from its source and writes it with a derived key:

- DOI: https://doi.org/<DOI> with "Accept: application/x-bibtex" (content
  negotiation through Crossref or DataCite), and the same record as CSL
  JSON ("Accept: application/vnd.citationstyles.csl+json") for its print
  date (see "Dates");
- arXiv: https://arxiv.org/bibtex/<id>. If the arXiv entry names a DOI, the
  DOI version is fetched instead (the published version is preferred);
- URL: a software repository on GitHub or on a GitLab instance listed in
  GITLAB_HOSTS (any other host is refused), through the forge's REST API,
  unauthenticated. See "Software entries";
- URL: a PMLR paper page, https://proceedings.mlr.press/v<N>/<id>.html,
  through PMLR's own BibTeX on that page. See "PMLR entries".

A work with none of these (a thesis, a paper with no DOI, a web page, a
talk's slides) is added by hand from a local PDF, with nothing fetched: see
"Manual entries". URL= on any other host is refused with what to do
instead (UNKNOWN_HOST_ADVICE: a Shadertoy page is a web page, a video is
not cited, a crate is cited by its repository).

Fetched fields are kept as fetched, except for one fixed set of mechanical
conversions from source markup to LaTeX, applied to every field except the
identifier fields (doi, url, eprint, issn, isbn) and listed by `add` for
each field it changes:

    HTML tag                 LaTeX
    <i>...</i>, <em>         \\emph{...}
    <b>...</b>, <strong>     \\textbf{...}
    <sub>...</sub>           \\textsubscript{...}
    <sup>...</sup>           \\textsuperscript{...}
    <scp>...</scp>           \\textsc{...}
    HTML entities            the characters they name (&amp; -> &)
    U+2032 PRIME             '   (ACM's Crossref records write ICS<U+2032>15,
    U+2033 DOUBLE PRIME      ''   which pdfLaTeX cannot set; in a series or
                                  collection the series form below then
                                  writes ICS ’15)
    & % #                    \\& \\% \\#  (unless already escaped)
    runs of whitespace       one space
    </tag> + space + , . : ; ? ! ) ]
                             no space ("<scp>VORO++</scp>\n : A" ->
                             "\\textsc{VORO++}: A"); only after a
                             converted closing tag, so "Le maillage : une"
                             stays as fetched
    month = June (bare)      month = jun (BibTeX's macros are jan ... dec;
                             full English names and sept map to them)
    all-upper-case title,    title case (see "Case" and normalize_case):
    booktitle, author,       WALKING IN A TRIANGULATION -> Walking in a
    editor                   Triangulation; DEVILLERS, OLIVIER -> Devillers,
                             Olivier
    @inbook with a booktitle @incollection (Crossref's BibTeX for a book
                             chapter; the styles drop @inbook's booktitle,
                             so the entry printed no venue)
    @misc with a doi, a      @inproceedings with booktitle = the journal
    journal and publisher    (DataCite's record of a paper in the
    The Eurographics         Eurographics Digital Library: neither style
    Association              prints a @misc's journal, so the venue was
                             lost; owner, 2026-12-13); with no pages,
                             pages from the url's handle suffix
                             (.../10.2312/stag.20141233.001-008 -> 1--8);
                             keywords and language kept as fetched
    booktitle "... - SODA '06", series SODA '06
                             the repeated series is dropped from the booktitle
    booktitle (any case)     title case: each all-lower-case word
                             capitalised, except STOP_WORDS after the first
                             word; words with any capital, digit or LaTeX
                             are kept ("annual ACM symposium on Theory" ->
                             "Annual ACM Symposium on Theory")
    series, collection       an acronym and a two-digit year, written with
    SPAA00, SPAA 10, ICS'15  U+2019 RIGHT SINGLE QUOTATION MARK:
                             SPAA ’00, SPAA ’10, ICS ’15
    author, editor "Vitter, Jeffrey,S."
                             Vitter, Jeffrey S. (a given name's initials cut
                             off by a comma, which BibTeX would read as
                             "Last, Jr, First")

Any other HTML tag, or a leftover entity, makes `add` refuse the entry and
`check` reject it.

Case. Three rules touch letter case, and no other field's case changes:

- title, author and editor are changed only when all upper case, and a
  booktitle first gets the same treatment. A field counts as all upper
  case only if it has no lower-case letter at all (LaTeX command names
  aside) and, for titles, at least two words of two or more letters
  ("VORO++" or "GPU" alone stays). A title, author or editor with any
  lower-case letter is never touched, so acronyms in normal titles are
  safe;
- every booktitle, mixed case included, is then title-cased by venue_case
  (the booktitle row above): only all-lower-case words change, so
  acronyms and capitalised words in it are safe too;
- series and collection change case nowhere; only an acronym and two-digit
  year are rewritten to one form (the series row above).

All-upper-case titles get each word First-lower, articles, prepositions and
conjunctions (STOP_WORDS) lower case unless first, last or after ':' '?'
'!' or an em dash; Roman numerals (II ... XXXIX) and words with LaTeX,
braces, digits or maths are kept. Names get every word First-lower
(hyphen and O' parts too); initials stay. Acronyms inside an all-upper-case
title cannot be told from words and come out First-lower (GPU -> Gpu):
`add` lists the change, and the owner can restore them with --title.

Dates
-----
Crossref's BibTeX year and month are its `issued` date, the earlier of the
print issue and online publication, so an article online the year before
its issue gets the online year (MNRAS 455, 2016, as 2015). When the
record's CSL JSON has a `published-print` date, `add` takes year and month
from it (a print date with only a year keeps the month if the year is the
same, else drops it) and prints both; records without one keep `issued`.
World Scientific records keep their print year (their `published-online`
is a later scan date). This can change keys: old entries move only through
`refresh --rekey`.

Corrections
-----------
The project's corrections table (workflow.json, bibtool.corrections; see
"Configuration") lists fields that a DOI's record gets wrong and that the
other rules cannot fix (a misspelt author, a missing page), with the value
fetched, the value written and the source that shows it. `add` and
`refresh` apply them, so a refresh does not lose them, and print each. If
the record no longer holds the wrong value, both refuse: the source has
changed, so check it and update the table. Adding a row needs the owner's
agreement: each row is a decision about the project's sources.

Book and chapter records are the usual case (owner, 2026-12-13): Crossref
gives some books no edition, so editions differ only by year (a row with
"fetched": null adds edition), some chapters no editors (adds editor),
and some names split wrongly (10.1016/b978-155860848-1/50045-0 gives
"Kenton Musgrave, F.": a row on author writes "Musgrave, F. Kenton").
Rows apply before the key is derived, so that chapter's key is
musgrave<year><word>. Each row's source is the publisher's page or the
book's front matter.

Owner-given title
-----------------
`add --title T` (DOI and arXiv only; `TITLE=` in Make) writes T instead of
the fetched title, for a source that cuts a title short (Crossref gives
10.1145/282918.282923 ending "...the computation of Voronoi") or loses its
case. T is given by the owner from the paper, never from memory, and must
keep the fetched title's words in order (compared folded, so case, accents,
braces and markup do not count), adding words only at the end; anything
else is refused (unless a PDF backs it, below). `add` prints both titles.

PDF-backed author and title
---------------------------
Some records cannot be used as fetched: Crossref's 10.1115/1.2960953 has
no author and no title in its BibTeX, 10.1090/s0025-5718-1995-1270625-9
has a title in Unicode maths that pdfLaTeX cannot set, and
10.1145/800076.802486 swaps Hong Jia-Wei's names ("Jia-Wei, Hong"), which
--surname cannot fix. For these, and only with a local copy of the paper
(owner, 2026-12-05; split names, 2026-12-08):

    add --doi D --pdf PAPER.pdf [--author 'Last, First and ...'] [--title T]

`--pdf` must name an existing file ending in .pdf (a basename of letters,
digits and . _ + -). With it, `--author` may replace or add a DOI entry's
author field, and `--title` may be any title, not only one that keeps the
fetched words; `add` prints the fetched and written values. When the
record has authors, --author may only re-split them: the same number of
names, each with the same words (folded) in any order within the name
("Jia-Wei, Hong" -> "Hong, Jia-Wei"); anything else is refused. Without --pdf,
--author with a DOI is refused and --title keeps its words-in-order rule.
--pdf needs --author or --title, and is refused with a software --url
(where --author keeps its own rule); --author is refused with --arxiv and
PMLR.

The values come from the PDF's own text, never from memory: whoever runs
the tool reads the PDF first (pdftotext, or the PDF itself for maths).
The entry records the PDF's basename (the folder is private) in a field
that BibTeX styles ignore,

    pdfsource = {celik2008uncertainty.pdf},

so a reviewer knows which entries hold values not fetched from the source.
`check` requires it to be a .pdf basename; on an entry with no doi,
eprint or PMLR url it marks a manual entry (see "Manual entries").
`refresh` refuses an entry with a pdfsource field unless --pdf is given
again, and refuses if its author or title would change without --author or
--title given again (read from the PDF again): an override is never lost
silently.

Refresh
-------
`refresh KEY` re-fetches an entry from the source it names (its doi, else
its arXiv eprint, else its PMLR page; software entries are refused, since
they pin a commit, and manual entries, which have nothing to re-fetch)
and replaces it in place with today's conversions, printing every field
that changed. The key is derived again, keeping the old key's surname part
(or --surname); a grandfathered key is kept. A software entry from before
2026-12-09, whose howpublished repeats its url (so styles print it twice),
only loses that field: nothing is fetched and the pin stays. If the key would change,
`refresh` refuses and names the tex/ files that mention the old key, unless
--rekey (allowed only when no document cites it; update every citation in
the same change). If the fetched title is a cut-short form of the current
one (its words lead the current title's), the current title is kept. An
owner's case fix through --title is not kept: pass --title again. An entry
with a pdfsource field needs --pdf and its overrides again (see
"PDF-backed author and title").

Software entries
----------------
`add --url URL` takes a repository on one of these forges:

- GitHub: https://github.com/<owner>/<repo>, through the GitHub REST API;
- GitLab: https://<host>/<group>/.../<project> (nested groups allowed) for
  a host in GITLAB_HOSTS (gitlab.com and FAU's i10git.cs.fau.de, home of
  pystencils and lbmpy, plus the project's bibtool.gitlab_hosts; see
  "Configuration"), through GitLab's REST API v4
  (/api/v4/projects/<url-encoded path>), which these hosts answer without
  a token for public projects.

The host list is an allow-list, not detection of any GitLab instance:
every software host in the bibliography is one someone chose to add,
with a test, and a typo cannot send requests to an arbitrary host. Other
forges (Bitbucket, Gitea, SourceForge) and Subversion are not supported;
a repository's .git suffix and a trailing slash are dropped, and any other
URL shape (a branch, a file, a query) is refused.

`add` pins the latest commit of the repository's default branch and writes

    @misc{<key>,
      author       = {...},
      title        = {...},
      year         = {...},
      url          = {<repository URL>},
      note         = {Commit <sha>, <commit date>},
    }

with the repository URL as the forge gives it (GitHub's html_url,
GitLab's web_url) and the commit's committer date in UTC (GitLab gives it
with the committer's offset).

`add --url URL --tag TAG` (TAG=) pins the commit of a release tag instead,
and writes note = {Version <tag>, commit <sha>, <commit date>} (the tag
LaTeX-escaped: v1_0 is v1\\_0); the year, and so the key, is the tagged
commit's (or date-released of the CITATION.cff at it). The tag must exist:
on GitHub, /repos/<owner>/<repo>/git/ref/tags/<tag> must answer (so a
branch name is refused) before /commits/refs/tags/<tag> gives the tagged
commit (a branch of the same name cannot answer instead; a tag's / stay
unencoded, as GitHub answered for googleapis/google-cloud-go's
storage/v1.30.0, 2026-12-13); on GitLab, /projects/<path>/repository/
tags/<tag> gives it (the tag URL-encoded, / as %2F, as GitLab's API
documents; not measured with such a tag). An unknown tag is refused
with the address of the repository's tag list. Which tag: whoever runs the
tool reads the crate's version in Cargo.lock (the release the build uses),
finds the matching tag in the repository's tag list (v31.0.1; workspaces
often tag <crate>-v<version>) and passes it; bibtool only checks that it
exists. Without --tag, `add` prints a reminder that a crate the build
uses is pinned to its release. `check` stays offline and does not compare
the pin with Cargo.lock; a dependency bump that changes a cited crate's
version needs a new `add` with the new tag (`refresh` re-fetches no
software entry).

Source order for the authors, all read at the pinned commit:

1. The repository's CITATION.cff at the pinned commit, if it has one:
   authors (family-names / given-names / name-particle / name-suffix, or
   name for an entity, braced), title, and the year of date-released (else
   of the commit). If its preferred-citation names a DOI already in the
   bibliography, the file describes a paper we cite, not the code: go to 2.
   If it gives the software a DOI (doi, or an identifiers item of type
   doi), `add` refuses and names the `bib-add DOI=...` to run instead.
2. Otherwise the authors of the crate's Cargo.toml: --cargo-toml PATH
   (CARGO_TOML=, a path in the repository, such as wgpu/Cargo.toml;
   default Cargo.toml at its root), following authors.workspace = true (or
   authors = { workspace = true }) to the root Cargo.toml's
   [workspace.package]; a workspace root with no [package] gives its
   [workspace.package] authors, and `add` says so (pass CARGO_TOML= for a
   member crate's own). The root Cargo.toml is read for every repository
   without a usable CITATION.cff, Rust or not: when it is missing, not
   UTF-8 text, written in a way bibtool does not read, or gives no authors
   or authors it refuses, `add` prints why and goes on to 3 (only a failed
   request, such as a rate limit, stops it). A file named with
   --cargo-toml is refused instead in those cases: it was asked for.
   Each author is written as given with its <email> dropped, joined by
   "and"; a name with developers, contributors, team, authors or project
   in it is braced as an organisation, and one with a comma or the word
   "and" is refused. `add` prints the file and table it used. Cargo.toml
   is TOML, which Python 3.9's standard library cannot read (tomllib is
   3.11+): cargo_authors reads only the authors array (one-line basic or
   literal strings) of [package] and [workspace.package], skipping other
   tables, comments and multi-line strings, and refuses any other way of
   writing those authors rather than guess. When Cargo.toml gives no
   authors, or they are doubtful (a single maintainer for a large
   project, an organisation for a personal crate), ask the owner for
   --author (AUTHOR=).
3. Otherwise the forge's metadata: on GitHub the owner's display name
   as author (braced for an organization; refused if the owner has none),
   on GitLab the project namespace's name (braced for a group, as
   pycodegen is for pystencils and lbmpy); the repository name as title,
   the commit's year. The description is only printed. The owner may be
   a maintainer, a group or a mirror's owner rather than
   the code's authors; then `add --author 'Last, First and ...'` writes
   that BibTeX author field instead (it also replaces Cargo.toml's
   authors, and then no Cargo.toml is read; --cargo-toml with it is
   refused). It is the one field not fetched: the
   owner gives it, never memory. It is refused with arXiv sources (and
   with DOI sources unless --pdf backs it; see "PDF-backed author and
   title"),
   when a CITATION.cff is used (as --cargo-toml is), and when it is not one
   line with balanced braces and no HTML. It is written as given (BibTeX,
   not escaped).

These fields come from JSON or YAML, not BibTeX, so instead of the HTML
conversions they get LaTeX specials escaped (\\ { } $ & % # _ ~ ^) and
whitespace collapsed. `add` prints the pinned commit and the source used.

CITATION.cff is YAML, which the standard library cannot read; parse_cff
reads the subset CFF files use: block mappings and sequences (including a
sequence at its key's indentation), plain scalars (continued on
more-indented lines), single- and double-quoted scalars on one line, flow
sequences of scalars on one line, literal and folded block scalars, comments
and a leading "---". Anything else (anchors, aliases, tags, flow mappings,
multi-line quoted scalars, tabs in indentation, several documents, ':' in a
plain scalar) makes `add` refuse the file rather than guess. Scalars stay
strings.

PMLR entries
------------
`add --url https://proceedings.mlr.press/v<N>/<id>.html` (Proceedings of
Machine Learning Research: ICML, COLT, AISTATS, ...; PMLR registers no
DOIs) reads the BibTeX that PMLR publishes in the page's "Cite this paper"
block (<code id="bibtex">, HTML-escaped), not the page's citation_* meta
tags, which lack editor, volume and series and give names as "First Last".
The entry's url must be the page asked for. Then, each printed:

- abstract and pdf (the PDF's URL) are dropped;
- month, which PMLR gives as the conference's days ({06--11 Jul}), becomes
  the macro of its one month name (jul), or is dropped if it names several;
- @InProceedings becomes @inproceedings.

The usual conversions follow. --title (and --pdf with it) works as for
arXiv; --author is refused. Other pages on the host are refused.

Manual entries
--------------
A work with no record any source here serves (owner, 2026-12-08): a paper
whose proceedings registered no DOI (SODA 2008: ACM's 10.5555/... ids do
not resolve at doi.org), a thesis in a repository that refuses scripts
(DSpace behind a handle). Only with a local PDF of the work:

    add --manual inproceedings --pdf P --author A --title T --year Y
        --booktitle B [--pages N--M] --url U
    add --manual phdthesis|mastersthesis --pdf P --author A --title T
        --year Y --school S --url U

Nothing is fetched but a check that U exists (check_manual_url): a handle
(https://hdl.handle.net/<prefix>/<suffix>) through the Handle System's
REST API (https://hdl.handle.net/api/handles/...); any other URL by a GET
that must succeed or, if the site answers an HTTP error status (many
refuse scripts), by the Internet Archive's availability API
(https://archive.org/wayback/available?url=U), which must name a snapshot
with status 200 (owner, 2026-12-13). That shows only that the archive once
received U, not that the page exists now: the PDF, read by the owner, ties
the entry to the page. Failing both (or on a network error, which is not
sent to the archive), `add` refuses, printing both answers: the owner
opens U in their own browser and saves a PDF of it, and the entry is then
added with --owner-checked (OWNER_CHECKED=1), which `add` prints and the
hand-over names. This holds for every manual kind. One request to the site and one to the archive: nothing tries to
get past a site's refusal of robots or agents. U is the work's landing
page, handle or the authors' copy. Every other value is read from the PDF's own text or, for what the
PDF does not print (an authors' copy may not name its venue, year or
pages), from a web page the hand-over names, such as an author's publication
list: never from memory. `add` prints every field to check against its
source; the PR says where each was read. The entry is written

    @phdthesis{<key>,
      author    = {...},
      title     = {...},
      pdfsource = {<basename>.pdf},
      school    = {...},
      year      = {...},
      url       = {...},
    }

(booktitle, year, pages for @inproceedings; pdfsource after the title, as
in every entry with one), with the usual
conversions (& escaped, whitespace).

Web pages and talks (owner, 2026-12-13) are @misc entries whose
howpublished, written by bibtool and never given, names the kind; the
access date goes in note, since both styles a project uses print
howpublished, url and note (neither prints urldate):

    add --manual webpage --pdf P --author A --title T [--year Y]
        --accessed YYYY-MM-DD --url U
    add --manual talk --pdf P --author A --title T --event E --year Y
        [--month M] --accessed YYYY-MM-DD --url U

    @misc{<key>,
      author       = {...},
      title        = {...},
      pdfsource    = {<basename>.pdf},
      howpublished = {Web page},            or {Slides of a talk at <E>}
      year         = {...},
      month        = aug,                   (a talk, if --month)
      url          = {...},
      note         = {Accessed YYYY-MM-DD},
    }

P is a PDF of the page saved from the owner's browser (or the slides). A
page that shows no year takes the access year, and `add` says so: the
owner decides whether such a page is fit to cite. --accessed is the day
the owner saved or read the page: a real date, not after today, not
before the year. A Shadertoy shader is cited as a web page: its url must
be https://www.shadertoy.com/view/<id> (www. added; any other path
refused), and instead of --pdf it may be backed by the owner's notes on
it, --notes <path from the project root to a file named NOTES.md>,
recorded as notessource = {<path>} (BibTeX ignores it; unlike a PDF, the
notes are committed, so the path is kept).

A book chapter online with no DOI (owner, 2026-12-13; a chapter of an
online book on a publisher's or vendor's site) is @incollection, from a
PDF of the chapter's page saved by the owner, with the same url check:

    add --manual incollection --pdf P --author A --title T --booktitle B
        --publisher P --year Y --url U [--editor E] [--chapter N] [--pages N--M]

written author, title, pdfsource, booktitle, editor, publisher, year,
chapter, pages, url; the book's title, editors, publisher and year as the
chapter's page or the book's front matter shows them. A book or chapter
with a DOI goes through --doi; what its record lacks or gets wrong (no
edition or editors, a name split wrongly) goes in the corrections table
(see "Corrections"), not in a manual entry. Only these kinds are allowed
(MANUAL_TYPES): another needs a test and the owner's agreement. Keys follow
the convention. `refresh` refuses a manual entry: there is nothing to
re-fetch, so changes go through the owner.

Keys
----
`<surname><year><word>`, lowercase ASCII:

- surname: the first author's family name, accents folded (NFKD, plus
  FOLD_TABLE for letters that do not decompose, such as ß, ø, ł, đ), with
  everything but letters removed (Müller-Lüdenscheidt -> mullerludenscheidt).
  When the source gets the family name wrong (Crossref gives Shewchuk's as
  "Richard Shewchuk"), `add --surname` overrides this part only; `check`
  accepts the folded family name or any trailing run of its words
  (richardshewchuk or shewchuk);
- year: the entry's year field;
- word: the first title word that is not an article, preposition or
  conjunction (STOP_WORDS), nor a single letter, folded the same way;
- clash: `add` appends b, c, ... to the later entry.

Keys listed in grandfathered-keys.txt, beside the .bib, are exempt from the
convention. Entries are kept sorted by key. A key never changes once cited.

`check` verifies: every entry has doi, eprint or url; keys follow the
convention or are grandfathered; keys are unique and sorted; no two entries
share a DOI, arXiv id or url (compared without scheme, www. or trailing
slash; on GitHub and GITLAB_HOSTS also without .git and case); a bare month is one of
BibTeX's macros (jan ... dec); no HTML is left in any field; a pdfsource
field is a .pdf basename; a manual entry (pdfsource or notessource, no
doi, eprint or PMLR url) is a kind of MANUAL_TYPES (@inproceedings,
@incollection, @phdthesis, @mastersthesis, or @misc told by its
howpublished, Web page or Slides of a talk at <event>) with exactly one of
pdfsource and notessource, its required fields, year and url and no other
fields, and on a @misc one note = {Accessed YYYY-MM-DD}, a real date not
after today nor before the year; a notessource is a path from the project
root to an existing NOTES.md, on a web page at www.shadertoy.com only; a
url on shadertoy.com is https://www.shadertoy.com/view/<id>; a software
entry (@misc with a forge url) has note = {Commit <40-hex sha>, <date>}
or {Version <tag>, commit <40-hex sha>, <date>}; no @misc has a journal
(neither style prints it; a conference paper is @inproceedings); no text
stands between entries (comments go in the header, before the first
entry). `add` and `refresh` run the same check on the file with the
new entry in place, before writing, and refuse (writing nothing) if it
fails: they never write what `check` rejects.

Configuration
-------------
bibtool is the same file in every project. It reads the project's settings
at run time from workflow.json, found in the nearest directory at or above
this file (tools/bibtool/ -> the project root), as sync.py does:

    "bib": "tex/bib/<name>.bib",           the default --bib (from the root)
    "bibtool": {
      "user_agent": "<name>-bibtool/1 (Python urllib)",
      "gitlab_hosts": ["gitlab.example.org"],
      "corrections": "tex/bib/corrections.json",
      "bst": true
    }

Every key of "bibtool" is optional. user_agent is sent with every request
(default DEFAULT_USER_AGENT). gitlab_hosts are GitLab instances added to
GITLAB_HOSTS: a host is added with the owner's agreement, since software
entries from it are then fetched. corrections names, from the project
root, the corrections table (see "Corrections"), a JSON file of the
project's own that sync never writes:

    [
      {"doi": "10.1000/xyz", "field": "author",
       "fetched": "Wrong, Ann", "written": "Right, Ann",
       "source": "the publisher's page"},
      {"doi": "10.1000/abc", "field": "pages",
       "fetched": null, "written": "e4127",
       "source": "the article-number in Crossref's JSON record"}
    ]

one object per corrected field, rows of one DOI in the order applied;
"fetched" is null for a field the record lacks. bst is read by sync, not
here: true writes tex/bib/workflow-plainnat.bst, plainnat changed to keep
titles' case, print no URL beside a DOI and say "pages" for an en-dash
range. Without workflow.json (as in sally_workflow itself) the defaults
hold and --bib is required. A malformed setting is an error for every
command, so a typo is not ignored.
"""

import argparse
import datetime
import html
import json
import os
import re
import sys
import unicodedata
import urllib.error
import urllib.parse
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
GRANDFATHERED_NAME = "grandfathered-keys.txt"

DEFAULT_USER_AGENT = "bibtool/1 (Python urllib)"
TIMEOUT = 30

# Set from workflow.json by configure() (see "Configuration"), at the end
# of this module.
CONFIG_NAME = "workflow.json"
ROOT = None              # the project root, or None without workflow.json
DEFAULT_BIB = None       # workflow.json's bib, from the root
USER_AGENT = DEFAULT_USER_AGENT
CORRECTIONS_PATH = None  # the corrections table, or None for none
CONFIG_ERROR = None      # why workflow.json could not be used, or None

# Letters that NFKD does not decompose into an ASCII base letter.
FOLD_TABLE = {
    "ß": "ss", "ẞ": "ss",
    "ø": "o", "Ø": "o",
    "ł": "l", "Ł": "l",
    "đ": "d", "Đ": "d",
    "ð": "d", "Ð": "d",
    "þ": "th", "Þ": "th",
    "æ": "ae", "Æ": "ae",
    "œ": "oe", "Œ": "oe",
    "ı": "i",
    "ħ": "h", "Ħ": "h",
}

# LaTeX commands for the same letters, as they appear in BibTeX.
LATEX_LETTERS = {
    "ss": "ss", "o": "o", "O": "o", "l": "l", "L": "l",
    "ae": "ae", "AE": "ae", "oe": "oe", "OE": "oe",
    "i": "i", "j": "j", "aa": "a", "AA": "a", "dh": "d", "DH": "d",
    "dj": "d", "DJ": "d", "th": "th", "TH": "th",
}

# Articles, prepositions and conjunctions skipped when choosing the key's
# word. English only; single letters are skipped as well, which covers
# "a" and one-letter conjunctions in other languages ("E pur si muove").
STOP_WORDS = frozenset("""
a an the
about above across after against along amid among around as at
before behind below beneath beside besides between beyond by
concerning despite down during except for from in inside into
like near of off on onto out outside over past per regarding
since through throughout till to toward towards under underneath
unlike until up upon versus via with within without
and but or nor so yet either neither both whether if than that
because although though while whereas
""".split())

# Fields the markup conversions never touch: identifiers, compared verbatim.
VERBATIM_FIELDS = frozenset(["doi", "url", "eprint", "issn", "isbn"])

HTML_TAGS = {
    "i": "\\emph", "em": "\\emph",
    "b": "\\textbf", "strong": "\\textbf",
    "sub": "\\textsubscript", "sup": "\\textsuperscript",
    "scp": "\\textsc",
}

PDF_FIELD = "pdfsource"  # basename of the local PDF that backs an override
PDF_NAME_RE = re.compile(r"^[A-Za-z0-9._+-]+\.[Pp][Dd][Ff]$")

TAG_RE = re.compile(r"</?[A-Za-z][A-Za-z0-9]*(\s[^<>]*)?/?>")
ENTITY_RE = re.compile(r"&(#[0-9]+|#[xX][0-9A-Fa-f]+|[A-Za-z][A-Za-z0-9]*);")
DOI_PREFIX_RE = re.compile(r"^(https?://(dx\.)?doi\.org/|doi:)", re.IGNORECASE)
ARXIV_PREFIX_RE = re.compile(r"^(https?://arxiv\.org/(abs|pdf)/|arxiv:)", re.IGNORECASE)
ARXIV_VERSION_RE = re.compile(r"v[0-9]+$")


class BibError(Exception):
    """A problem the user must fix; printed without a traceback."""


class NotText(BibError):
    """A response that is not UTF-8 text (raised by `fetch`)."""


class NotFound(BibError):
    """A fetch answered HTTP 404 (raised by `fetch`)."""


# ---------------------------------------------------------------------------
# Parsing. A short parser for well-formed BibTeX: @type{key, name = value,
# ...}, values in braces, quotes, or bare (numbers, month macros), joined by
# '#'. Raw text is kept so existing entries are written back unchanged.


class Entry(object):
    def __init__(self, entry_type, key, fields, raw=None, line=0):
        self.entry_type = entry_type  # as written, e.g. "article"
        self.key = key
        self.fields = fields  # list of (name, raw value text), in order
        self.raw = raw  # the entry's text as read, or None for a new entry
        self.line = line  # 1-based line of the '@' in its file

    def get(self, name):
        """The raw value of field `name` (case-insensitive), or None."""
        name = name.lower()
        for n, v in self.fields:
            if n.lower() == name:
                return v
        return None

    def value(self, name):
        """Field `name` without its outer delimiters, or None."""
        raw = self.get(name)
        return None if raw is None else strip_delimiters(raw)

    def text(self):
        """The entry as BibTeX: its text as read, unchanged, or a fresh
        rendering (one field per line) for a new entry."""
        if self.raw is not None:
            return self.raw
        lines = ["@%s{%s," % (self.entry_type, self.key)]
        for name, value in self.fields:
            lines.append("  %s = %s," % (name, value))
        lines.append("}")
        return "\n".join(lines)


class BibFile(object):
    def __init__(self, header, entries, stray):
        self.header = header  # text before the first entry
        self.entries = entries
        self.stray = stray  # list of (line, text) found between entries

    def text(self):
        parts = []
        header = self.header.strip()
        if header:
            parts.append(header)
        parts.extend(e.text() for e in self.entries)
        return "\n\n".join(parts) + "\n"


def strip_delimiters(raw):
    raw = raw.strip()
    if len(raw) >= 2 and ((raw[0] == "{" and raw[-1] == "}") or (raw[0] == '"' and raw[-1] == '"')):
        return raw[1:-1]
    return raw


def _line_of(text, pos):
    return text.count("\n", 0, pos) + 1


def _skip_ws(text, i):
    while i < len(text) and text[i].isspace():
        i += 1
    return i


def _read_braced(text, i, close):
    """text[i] opens a group; return the index just past its matching
    `close`, counting nested braces (as BibTeX does, backslashes do not
    escape braces)."""
    depth = 0
    j = i
    while j < len(text):
        c = text[j]
        if c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if close == "}" and depth == 0:
                return j + 1
        elif c == close and depth == 0 and j > i:
            return j + 1
        j += 1
    raise BibError("line %d: unbalanced braces" % _line_of(text, i))


def _read_value(text, i):
    """Read a field value starting at text[i]; return (raw, next index)."""
    start = i
    while True:
        i = _skip_ws(text, i)
        if i >= len(text):
            raise BibError("unexpected end of file in a field value")
        c = text[i]
        if c == "{":
            i = _read_braced(text, i, "}")
        elif c == '"':
            i = _read_braced(text, i, '"')
        else:
            m = re.compile(r"[A-Za-z0-9_.:+/-]+").match(text, i)
            if not m:
                raise BibError("line %d: cannot read field value" % _line_of(text, i))
            i = m.end()
        j = _skip_ws(text, i)
        if j < len(text) and text[j] == "#":
            i = j + 1
            continue
        return text[start:i].strip(), i


def parse(text):
    """Parse BibTeX text into a BibFile. Raises BibError."""
    entries = []
    stray = []
    header = None
    pos = 0
    at_re = re.compile(r"@\s*([A-Za-z]+)\s*([{(])")
    while True:
        m = at_re.search(text, pos)
        between = text[pos:m.start() if m else len(text)]
        if header is None:
            header = between
        elif between.strip():
            stray.append((_line_of(text, pos), between.strip()))
        if not m:
            break
        entry_type = m.group(1)
        close = "}" if m.group(2) == "{" else ")"
        start = m.start()
        if entry_type.lower() in ("comment", "string", "preamble"):
            raise BibError("line %d: @%s is not supported in this file"
                           % (_line_of(text, start), entry_type))
        i = m.end()
        km = re.compile(r"\s*([^\s,{}()=\"#%']+)\s*,").match(text, i)
        if not km:
            raise BibError("line %d: cannot read the key of @%s"
                           % (_line_of(text, start), entry_type))
        key = km.group(1)
        i = km.end()
        fields = []
        while True:
            i = _skip_ws(text, i)
            if i >= len(text):
                raise BibError("line %d: entry %s is not closed" % (_line_of(text, start), key))
            if text[i] == close:
                i += 1
                break
            fm = re.compile(r"([A-Za-z][A-Za-z0-9_:.+-]*)\s*=").match(text, i)
            if not fm:
                raise BibError("line %d: in entry %s, expected a field name"
                               % (_line_of(text, i), key))
            value, i = _read_value(text, fm.end())
            fields.append((fm.group(1), value))
            i = _skip_ws(text, i)
            if i < len(text) and text[i] == ",":
                i += 1
        entries.append(Entry(entry_type, key, fields, raw=text[start:i], line=_line_of(text, start)))
        pos = i
    return BibFile(header or "", entries, stray)


def parse_one(text):
    """Parse a fetched response that must hold exactly one entry."""
    bib = parse(text)
    if len(bib.entries) != 1:
        raise BibError("expected one BibTeX entry in the response, found %d" % len(bib.entries))
    e = bib.entries[0]
    e.raw = None  # a new entry: rendered fresh
    return e


# ---------------------------------------------------------------------------
# Key derivation.


def _strip_latex(s):
    """Reduce BibTeX field text to plain Unicode letters for key building:
    LaTeX letter commands become letters, accent commands and braces go."""
    s = TAG_RE.sub(" ", s)
    s = html.unescape(s)

    def letter(m):
        return LATEX_LETTERS.get(m.group(1), "")

    # \ss, {\o}, \AE{} ... ; accents like \" \' \^ \` \~ \= \. \c \v \u \H.
    s = re.sub(r"\\(ss|aa|AA|ae|AE|oe|OE|dh|DH|dj|DJ|th|TH|[oOlLij])(?![A-Za-z])", letter, s)
    s = re.sub(r"\\[\"'^`~=.]", "", s)
    s = re.sub(r"\\[cvuHkdbrt](?![A-Za-z])\s*", "", s)
    s = re.sub(r"\\[A-Za-z]+\*?", " ", s)  # other commands, e.g. \emph
    return s.replace("{", "").replace("}", "")


def fold(s):
    """Lowercase ASCII letters and digits of `s`, accents folded; every
    other character becomes a space."""
    s = _strip_latex(s)
    out = []
    for c in s:
        if c in FOLD_TABLE:
            out.append(FOLD_TABLE[c])
            continue
        for d in unicodedata.normalize("NFKD", c):
            if "a" <= d.lower() <= "z" or "0" <= d <= "9":
                out.append(d.lower())
            elif unicodedata.combining(d):
                pass
            else:
                out.append(" ")
    return "".join(out)


def _split_top(s, sep_re):
    """Split `s` on matches of `sep_re` at brace depth 0."""
    parts, depth, last, i = [], 0, 0, 0
    while i < len(s):
        c = s[i]
        if c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
        elif depth == 0:
            m = sep_re.match(s, i)
            if m:
                parts.append(s[last:i])
                last = i = m.end()
                continue
        i += 1
    parts.append(s[last:])
    return [p.strip() for p in parts]


def family_name(author_field):
    """The first author's family name, as written in the field."""
    first = _split_top(author_field, re.compile(r"\s+and\s+", re.IGNORECASE))[0]
    parts = _split_top(first, re.compile(r","))
    if len(parts) > 1:
        return parts[0]  # "von Last, First" or "Last, Jr, First"
    words = _split_top(" ".join(first.split()), re.compile(r" "))
    return words[-1]  # "First Last"


def surname_candidates(author_field):
    """Surname parts `check` accepts: the folded family name and each
    trailing run of its words ("Richard Shewchuk" -> richardshewchuk,
    shewchuk). The first is what `add` uses without --surname."""
    words = [w for w in re.split(r"[\s]+", fold(family_name(author_field)).strip()) if w]
    words = [re.sub(r"[^a-z]", "", w) for w in words]
    words = [w for w in words if w]
    return ["".join(words[i:]) for i in range(len(words))]


def key_year(entry):
    raw = entry.value("year")
    m = re.search(r"[0-9]{4}", raw or "")
    if not m:
        raise BibError("entry %s has no four-digit year" % entry.key)
    return m.group(0)


def key_word(title):
    for w in fold(title).split():
        if len(w) > 1 and w not in STOP_WORDS:
            return w
    raise BibError("no usable title word in %r" % title)


def key_parts(entry):
    """(surname candidates, year, word) for an entry."""
    author = entry.value("author")
    if not author:
        raise BibError("entry %s has no author" % entry.key)
    title = entry.value("title")
    if not title:
        raise BibError("entry %s has no title" % entry.key)
    cands = surname_candidates(author)
    if not cands:
        raise BibError("entry %s: no letters in the first author's family name" % entry.key)
    return cands, key_year(entry), key_word(title)


def derive_key(entry, surname=None):
    """The base key for an entry (without a clash suffix)."""
    cands, year, word = key_parts(entry)
    if surname is not None:
        s = re.sub(r"[^a-z]", "", fold(surname))
        if s not in cands:
            raise BibError("--surname %r is not the family name %r or a trailing part of it"
                           % (surname, family_name(entry.value("author"))))
        return s + year + word
    return cands[0] + year + word


def key_ok(entry):
    """True if the entry's key follows the convention, with an optional
    clash suffix b, c, ..."""
    cands, year, word = key_parts(entry)
    for s in cands:
        base = s + year + word
        if entry.key == base:
            return True
        if len(entry.key) == len(base) + 1 and entry.key.startswith(base) and "b" <= entry.key[-1] <= "z":
            return True
    return False


def unique_key(base, taken):
    if base not in taken:
        return base
    for c in "bcdefghijklmnopqrstuvwxyz":
        if base + c not in taken:
            return base + c
    raise BibError("too many entries with key %s" % base)


# ---------------------------------------------------------------------------
# Identifiers.


def normalize_doi(s):
    s = DOI_PREFIX_RE.sub("", (s or "").strip())
    return s.lower() or None


def normalize_arxiv(s):
    s = ARXIV_PREFIX_RE.sub("", (s or "").strip())
    s = ARXIV_VERSION_RE.sub("", s)
    return s.lower() or None


def entry_doi(entry):
    return normalize_doi(entry.value("doi"))


def entry_arxiv(entry):
    """The arXiv id of an entry with an eprint field from arXiv, or None."""
    eprint = entry.value("eprint")
    if not eprint:
        return None
    prefix = (entry.value("archiveprefix") or entry.value("eprinttype") or "").lower()
    if prefix and prefix != "arxiv":
        return None
    return normalize_arxiv(eprint)


# ---------------------------------------------------------------------------
# Markup conversion of fetched fields.


def _escape_specials(s):
    """Escape & % # that are not already escaped."""
    return re.sub(r"(?<!\\)([&%#])", r"\\\1", s)


# Characters pdfLaTeX cannot set, from fetched records, and their ASCII
# replacements (module docstring). Applied after HTML entities are decoded.
CHAR_MAP = {
    "\u2032": "'",   # PRIME: ACM's `ICS\u203215` -> `ICS'15`
    "\u2033": "''",  # DOUBLE PRIME
}
CHAR_RE = re.compile("[%s]" % "".join(CHAR_MAP))


def convert_value(raw):
    """Apply the markup conversions (module docstring) to a raw value."""
    if not raw or raw[0] not in "{\"":
        return raw  # bare value: a number or month macro
    open_, close = raw[0], raw[-1]
    body = raw[1:-1]

    def tag(m):
        name = m.group(1).lower()
        return HTML_TAGS[name] + "{" + m.group(2) + "}"

    names = "|".join(HTML_TAGS)
    # Whitespace between a converted closing tag and punctuation is a line
    # break in the source, not a space: "<scp>VORO++</scp>\n : A" -> "...: A".
    body = re.sub(r"(</(?:%s)\s*>)\s+(?=[,.:;?!)\]])" % names, r"\1", body,
                  flags=re.IGNORECASE)
    pat = re.compile(r"<(%s)(?:\s[^<>]*)?>(.*?)</\1\s*>" % names, re.IGNORECASE | re.DOTALL)
    prev = None
    while prev != body:  # innermost first, for nested tags
        prev = body
        body = pat.sub(tag, body)
    body = CHAR_RE.sub(lambda m: CHAR_MAP[m.group(0)], html.unescape(body))
    body = _escape_specials(body)
    body = " ".join(body.split())
    return open_ + body + close


MONTH_MACROS = ("jan", "feb", "mar", "apr", "may", "jun",
                "jul", "aug", "sep", "oct", "nov", "dec")
MONTH_NAMES = dict(
    [(n, m) for n, m in zip(
        ("january", "february", "march", "april", "may", "june", "july",
         "august", "september", "october", "november", "december"), MONTH_MACROS)]
    + [("sept", "sep")])


def convert_month(raw):
    """A bare month value that is a month name but not one of BibTeX's
    macros (Crossref writes `June`) becomes the macro (`jun`). Macros are
    case-insensitive in BibTeX, so `Jan` stays as fetched."""
    v = raw.strip()
    if v and v[0] not in "{\"" and v.lower() not in MONTH_MACROS and v.lower() in MONTH_NAMES:
        return MONTH_NAMES[v.lower()]
    return raw


def month_problem(entry):
    """A message if the month field is a bare word BibTeX does not define,
    else None. Braced or quoted text and numbers are left alone."""
    v = (entry.get("month") or "").strip()
    if v and v[0] not in "{\"" and not v.isdigit() and v.lower() not in MONTH_MACROS:
        return ("month = %s is not a BibTeX month macro (%s)"
                % (v, ", ".join(MONTH_MACROS)))
    return None


# Fields whose case `add` normalises when the whole field is upper case.
CASE_FIELDS = frozenset(["title", "booktitle", "author", "editor"])
NAME_FIELDS = frozenset(["author", "editor"])
# Words a case change keeps as written: LaTeX, digits, maths.
CASE_KEEP_RE = re.compile(r"[\\{}$^_0-9]")
LETTERS_RE = re.compile(r"[^\W\d_]+")
ROMAN_RE = re.compile(r"^(?=[IVX]{2})X{0,3}(IX|IV|V?I{0,3})$")
SENTENCE_END = (":", "?", "!", "\u2014")


def _capitalize_word(word):
    """Each run of letters in `word` as First-lower ("MOVING-MESH" ->
    "Moving-Mesh"). After an apostrophe, a run is capitalised only if a
    single letter precedes it (O'ROURKE -> O'Rourke, DON'T -> Don't)."""
    out, last, prev = [], 0, None
    for m in LETTERS_RE.finditer(word):
        run = m.group(0)
        gap = word[last:m.start()]
        if gap in ("'", "\u2019") and prev is not None and len(prev) > 1:
            out.append(gap + run.lower())
        else:
            out.append(gap + run[0].upper() + run[1:].lower())
        last, prev = m.end(), run
    out.append(word[last:])
    return "".join(out)


def _shouted(text, min_words):
    """True if `text` (LaTeX command names ignored) has no lower-case
    letter and at least `min_words` words of two or more letters."""
    text = re.sub(r"\\[A-Za-z]+", " ", text)
    if any(c.islower() for c in text):
        return False
    return len([w for w in LETTERS_RE.findall(text) if len(w) > 1]) >= min_words


def _title_case(body):
    tokens = re.split(r"(\s+)", body)
    words = [i for i, t in enumerate(tokens) if t and not t.isspace()]
    out = list(tokens)
    for n, i in enumerate(words):
        w = tokens[i]
        if CASE_KEEP_RE.search(w):
            continue
        core = "".join(LETTERS_RE.findall(w))
        if ROMAN_RE.match(core) and core == w.strip(",.:;?!()[]'\""):
            continue
        after_stop = n > 0 and tokens[words[n - 1]].endswith(SENTENCE_END)
        if (core.lower() in STOP_WORDS and 0 < n < len(words) - 1 and not after_stop
                and core == w.strip(",.:;?!()[]'\"")):
            out[i] = w.lower()
        else:
            out[i] = _capitalize_word(w)
    return "".join(out)


def _name_case(body):
    names = _split_top(body, re.compile(r"\s+and\s+"))
    return " and ".join(
        " ".join(w if CASE_KEEP_RE.search(w) else _capitalize_word(w) for w in n.split(" "))
        for n in names)


def normalize_case(name, raw):
    """The case conversion: a title, booktitle, author or editor field that
    is all upper case (World Scientific's Crossref records) becomes title
    case. A title needs two or more words of two or more letters to count
    as all upper case; author names need one. Titles: each word First-lower,
    except STOP_WORDS (lower case unless first, last, or after ':' '?' '!'
    or an em dash), Roman numerals (II ... XXXIX) and words with LaTeX, braces,
    digits or maths ($ ^ _), which are kept. Names: every word First-lower
    (initials stay upper case), keeping the same LaTeX/digit words. Fields
    with any lower-case letter are left alone, so mixed-case acronyms are
    never touched; an acronym inside an all-upper-case title cannot be told
    from a word and becomes First-lower (GPU -> Gpu): `add` lists the
    change, and the owner can restore it with --title ({GPU})."""
    lname = name.lower()
    if lname not in CASE_FIELDS or not raw or raw[0] not in "{\"":
        return raw
    body = raw[1:-1]
    if lname in NAME_FIELDS:
        if not _shouted(" ".join(_split_top(body, re.compile(r"\s+and\s+"))), 1):
            return raw
        return raw[0] + _name_case(body) + raw[-1]
    if not _shouted(body, 2):
        return raw
    return raw[0] + _title_case(body) + raw[-1]


# "Last, Given,I." (no space after the second comma, then initials only).
SPLIT_INITIAL_RE = re.compile(r"^([^,]+, *[^,]+),((?:[A-Z]\.[ -]?)+)$")
SUFFIX_RE = re.compile(r",\s*(jr|sr|[ivx]+)\.?$", re.IGNORECASE)


def join_split_initials(raw):
    """Rejoin initials that a stray comma cuts off a given name in an author
    or editor value: Crossref's `Vitter, Jeffrey,S.` -> `Vitter, Jeffrey S.`.
    A real "Last, Jr, First" is left alone."""
    def fix(name):
        m = SPLIT_INITIAL_RE.match(name)
        if not m or SUFFIX_RE.search(m.group(1)):
            return name
        return m.group(1) + " " + m.group(2)
    names = _split_top(raw[1:-1], re.compile(r"\s+and\s+"))
    fixed = [fix(n) for n in names]
    return raw if fixed == names else raw[0] + " and ".join(fixed) + raw[-1]


def drop_repeated_series(raw, series):
    """Drop a trailing " - <series>" from a booktitle value whose entry has
    that series field, which the ACM style prints after the booktitle."""
    tail = " - " + strip_delimiters(series)
    body = raw[1:-1]
    return raw[0] + body[:-len(tail)].rstrip() + raw[-1] if body.endswith(tail) else raw


# A conference's acronym and two-digit year, as Crossref's series fields
# write them: SPAA00, SPAA 10, ICS'15, SPAA ’20.
SERIES_RE = re.compile(r"^([A-Za-z]+) ?['\u2019]?([0-9]{2})$")


def normalize_series(raw):
    """`SPAA00` -> `SPAA ’00`: one form for every conference's series."""
    return raw[0] + SERIES_RE.sub("\\1 \u2019\\2", raw[1:-1]) + raw[-1]


def venue_case(raw):
    """Title case for a booktitle: capitalise each word that has no capital,
    digit or LaTeX, except STOP_WORDS after the first word."""
    words = raw[1:-1].split(" ")
    out = []
    for i, w in enumerate(words):
        core = "".join(LETTERS_RE.findall(w))
        keep = (CASE_KEEP_RE.search(w) or w != w.lower() or (i > 0 and core in STOP_WORDS))
        out.append(w if keep else _capitalize_word(w))
    return raw[0] + " ".join(out) + raw[-1]


# Eurographics (DataCite) records (module docstring, the conversions table):
# DataCite's BibTeX for a paper in the Eurographics Digital Library is a
# @misc whose journal is the conference, which no style prints for @misc
# (owner, 2026-12-13: written as @inproceedings).
EG_PUBLISHER = "The Eurographics Association"
EG_HANDLE_RE = re.compile(r"^https?://diglib\.eg\.org/handle/(10\.2312/[^/?#\s]+?)"
                          r"\.([0-9]+)-([0-9]+)/?$", re.IGNORECASE)


def eurographics_inproceedings(entry):
    """A @misc with a DOI, publisher The Eurographics Association and a
    journal (DataCite's record of a paper in the Eurographics Digital
    Library) becomes @inproceedings with that journal as booktitle, and,
    when it has no pages, pages from the handle's suffix of its url
    (.../handle/10.2312/stag.20141233.001-008 -> 1--8). Changes `entry` in
    place; returns [(field, old, new)]."""
    if (entry.entry_type.lower() != "misc" or not entry_doi(entry)
            or (entry.value("publisher") or "").strip() != EG_PUBLISHER
            or not (entry.value("journal") or "").strip()):
        return []
    changes = [("type", "@" + entry.entry_type, "@inproceedings")]
    entry.entry_type = "inproceedings"
    journal = entry.get("journal")
    changes.append(("journal", "journal = " + journal, "booktitle = " + journal))
    fields = []
    for n, v in entry.fields:
        if n.lower() == "journal":
            fields.append(("booktitle", v))
            m = EG_HANDLE_RE.match((entry.value("url") or "").strip())
            if entry.get("pages") is None and m and normalize_doi(m.group(1)) == entry_doi(entry):
                first, last = int(m.group(2)), int(m.group(3))
                if 0 < first <= last:
                    pages = "{%d--%d}" % (first, last)
                    fields.append(("pages", pages))
                    changes.append(("pages", "(none; the url's handle ends .%s-%s)"
                                    % (m.group(2), m.group(3)), pages))
        else:
            fields.append((n, v))
    entry.fields = fields
    return changes


def convert_entry(entry):
    """Convert an entry's fields in place; return [(field, old, new)]."""
    changes = eurographics_inproceedings(entry)
    new_fields = []
    if entry.entry_type.lower() == "inbook" and entry.value("booktitle"):
        changes.append(("type", "@" + entry.entry_type, "@incollection"))
        entry.entry_type = "incollection"
    series = entry.get("series")
    for name, value in entry.fields:
        if name.lower() in VERBATIM_FIELDS:
            new = value
        elif name.lower() == "month":
            new = convert_value(convert_month(value))
        else:
            new = normalize_case(name, convert_value(value))
            if name.lower() in NAME_FIELDS:
                new = join_split_initials(new)
            elif name.lower() == "booktitle" and series:
                new = drop_repeated_series(new, convert_value(series))
            if name.lower() == "booktitle":
                new = venue_case(new)
            elif name.lower() in ("series", "collection"):
                new = normalize_series(new)
        if new != value:
            changes.append((name, value, new))
        new_fields.append((name, new))
    entry.fields = new_fields
    return changes


def markup_problems(entry):
    """Leftover HTML tags or entities in fields the conversions cover."""
    out = []
    for name, value in entry.fields:
        if name.lower() in VERBATIM_FIELDS:
            continue
        m = TAG_RE.search(value) or ENTITY_RE.search(value)
        if m:
            out.append("field %s contains HTML %r" % (name, m.group(0)))
    return out


# ---------------------------------------------------------------------------
# check


def load_grandfathered(bib_path):
    path = os.path.join(os.path.dirname(os.path.abspath(bib_path)), GRANDFATHERED_NAME)
    keys = set()
    if os.path.exists(path):
        with open(path, encoding="utf-8") as f:
            for line in f:
                line = line.split("#", 1)[0].strip()
                if line:
                    keys.add(line)
    return keys


def manual_problems(e):
    """What a manual entry (is_manual) lacks: a kind of MANUAL_TYPES (for
    @misc, told by its howpublished), with its required fields, a year and
    a url; no fields beyond those; exactly one of pdfsource and
    notessource; on a web page or talk, note = {Accessed YYYY-MM-DD}."""
    t = e.entry_type.lower()
    kind = manual_kind(e)
    if kind is None:
        if t == "misc":
            return ["a manual @misc entry's howpublished must be {%s} or {%s<event>} (written by "
                    "bibtool add), got %r" % (WEBPAGE_MARKER, TALK_MARKER, e.value("howpublished"))]
        types = sorted(set(v[0] for v in MANUAL_TYPES.values()))
        return ["a manual entry (%s or %s, no doi or eprint) must be @%s, not @%s"
                % (PDF_FIELD, NOTES_FIELD, " / @".join(types), e.entry_type)]
    _, required, optional = MANUAL_TYPES[kind]
    what = "manual @%s entry" % t if t != "misc" else "manual @misc entry (%s)" % kind
    out = ["a %s needs a %s field" % (what, n)
           for n in ("author", "title", "year", "url") + required if not e.value(n)]
    allowed = set(("author", "title", "year", "url", PDF_FIELD, NOTES_FIELD) + required + optional)
    out += ["field %s is not one of a %s's (%s)"
            % (n, what, ", ".join(sorted(allowed))) for n, _ in e.fields if n.lower() not in allowed]
    if (e.value(PDF_FIELD) is None) == (e.value(NOTES_FIELD) is None):
        out.append("a manual entry needs exactly one of %s and %s" % (PDF_FIELD, NOTES_FIELD))
    if t == "misc" and e.value("note") is not None:
        p = accessed_problem(e.value("note"), e.value("year"))
        if p:
            out.append(p)
    return out


def notessource_problems(e):
    """A notessource field is allowed only on a manual web page whose url
    is a Shadertoy page, and must name the owner's NOTES.md."""
    notes = e.value(NOTES_FIELD)
    if notes is None:
        return []
    out = []
    try:
        shader = shadertoy_url(e.value("url"))
    except BibError:
        shader = None  # reported by the url rule
    if not is_manual(e) or manual_kind(e) != "webpage" or shader is None:
        out.append("%s is only for a manual web page on www.shadertoy.com" % NOTES_FIELD)
    p = notes_problem(notes)
    if p:
        out.append(p)
    return out


SOFTWARE_NOTE_RE = re.compile(r"^(Commit|Version (?:[A-Za-z0-9.+/-]|\\_)+, commit) [0-9a-f]{40}, "
                              r"[0-9]{4}-[0-9]{2}-[0-9]{2}$")


def software_problem(e):
    """A software entry (@misc with a repository url on GitHub or an allowed
    GitLab host, no doi, eprint, pdfsource or notessource) must pin a
    commit: note = {Commit <sha>, <YYYY-MM-DD>}, or with --tag
    {Version <tag>, commit <sha>, <YYYY-MM-DD>}."""
    if (e.entry_type.lower() != "misc" or e.value("doi") or e.value("eprint")
            or e.value(PDF_FIELD) is not None or e.value(NOTES_FIELD) is not None):
        return None
    try:
        parse_forge_url(e.value("url"))
    except BibError:
        return None
    if not SOFTWARE_NOTE_RE.match((e.value("note") or "").strip()):
        return ("a software entry's note must be `Commit <40-hex sha>, <YYYY-MM-DD>` or `Version "
                "<tag>, commit <40-hex sha>, <YYYY-MM-DD>` (written by bibtool add), got %r"
                % e.value("note"))
    return None


def check_bib(bib, grandfathered=frozenset()):
    """All problems in a parsed file, as 'line N: key: message' strings."""
    problems = []

    def bad(e, msg):
        problems.append("line %d: %s: %s" % (e.line, e.key, msg))

    for line, text in bib.stray:
        problems.append("line %d: text between entries (put comments in the header): %r"
                        % (line, text[:40]))
    seen_keys, seen_doi, seen_arxiv, seen_url = {}, {}, {}, {}
    prev = None
    for e in bib.entries:
        if not (e.value("doi") or e.value("eprint") or e.value("url")):
            bad(e, "no doi, eprint or url: every entry must name its source")
        if e.key not in grandfathered:
            try:
                if not key_ok(e):
                    cands, year, word = key_parts(e)
                    bad(e, "key does not follow <surname><year><word>; expected %s"
                        % " or ".join(c + year + word for c in cands))
            except BibError as err:
                bad(e, "cannot check key: %s" % err)
        if e.key in seen_keys:
            bad(e, "duplicate key (also on line %d)" % seen_keys[e.key])
        seen_keys.setdefault(e.key, e.line)
        if prev is not None and e.key < prev.key:
            bad(e, "not sorted: comes after %s" % prev.key)
        prev = e
        doi = entry_doi(e)
        if doi:
            if doi in seen_doi:
                bad(e, "duplicate DOI %s (also %s)" % (doi, seen_doi[doi]))
            seen_doi.setdefault(doi, e.key)
        arx = entry_arxiv(e)
        if arx:
            if arx in seen_arxiv:
                bad(e, "duplicate arXiv id %s (also %s)" % (arx, seen_arxiv[arx]))
            seen_arxiv.setdefault(arx, e.key)
        url = entry_url(e)
        if url:
            if url in seen_url:
                bad(e, "duplicate url %s (also %s)" % (e.value("url").strip(), seen_url[url]))
            seen_url.setdefault(url, e.key)
        m = month_problem(e)
        if m:
            bad(e, m)
        pdf = e.value(PDF_FIELD)
        if pdf is not None and not PDF_NAME_RE.match(pdf.strip()):
            bad(e, "%s must be the basename of a .pdf file, got %r" % (PDF_FIELD, pdf))
        if is_manual(e):
            for p in manual_problems(e):
                bad(e, p)
        for p in notessource_problems(e):
            bad(e, p)
        try:
            shader = shadertoy_url(e.value("url"))
            if shader is not None and shader != e.value("url").strip():
                raise BibError("a Shadertoy url must be https://www.shadertoy.com/view/<id>, "
                               "got %r" % e.value("url"))
        except BibError as err:
            bad(e, str(err))
        m = software_problem(e)
        if m:
            bad(e, m)
        if e.entry_type.lower() == "misc" and e.get("journal") is not None:
            bad(e, "a @misc entry has a journal field, which no style prints for @misc; the "
                "record was not recognised as a Eurographics paper (publisher The Eurographics "
                "Association), the one kind bibtool writes as @inproceedings. Stop and ask the "
                "owner: the corrections table changes fields, not the type, so such a record "
                "needs another source for the work or a conversion added to bibtool in "
                "sally_workflow")
        for p in markup_problems(e):
            bad(e, p)
    return problems


# ---------------------------------------------------------------------------
# add


def fetch(url, accept=None):
    """GET `url` and return the body as text. Raises BibError."""
    headers = {"User-Agent": USER_AGENT}
    if accept:
        headers["Accept"] = accept
    req = urllib.request.Request(url, headers=headers)
    try:
        with urllib.request.urlopen(req, timeout=TIMEOUT) as resp:
            body = resp.read()
    except urllib.error.HTTPError as err:
        msg = "fetching %s failed: HTTP %d %s" % (url, err.code, err.reason)
        raise (NotFound if err.code == 404 else BibError)(msg)
    except (urllib.error.URLError, OSError) as err:
        raise BibError("fetching %s failed: %s" % (url, err))
    try:
        return body.decode("utf-8")
    except UnicodeDecodeError as err:
        raise NotText("fetching %s: the response is not UTF-8 text (%s)" % (url, err))


def doi_url(doi):
    return "https://doi.org/" + normalize_doi(doi)


def arxiv_url(arxiv_id):
    return "https://arxiv.org/bibtex/" + normalize_arxiv(arxiv_id)


CSL_JSON = "application/vnd.citationstyles.csl+json"


def _date_parts(csl, name):
    """[year] or [year, month] (ints) of a CSL date such as published-print,
    or None when it is missing or malformed."""
    d = csl.get(name)
    try:
        parts = d["date-parts"][0]
    except (TypeError, KeyError, IndexError):
        return None
    if not parts or not all(isinstance(p, int) for p in parts[:2]):
        return None
    if not 1000 <= parts[0] <= 9999 or (len(parts) > 1 and not 1 <= parts[1] <= 12):
        return None
    return list(parts[:2])


def apply_print_date(entry, csl, log=None):
    """The print-year rule: Crossref's BibTeX year and month are its
    `issued` date, the earlier of the print issue and online publication,
    so an article online the year before its issue gets the online year
    (MNRAS 455, 2016, gets 2015). When the record's CSL JSON has a
    `published-print` date, year (and month) come from it instead. A print
    date with no month replaces the month only when the year is the same;
    otherwise the online month is dropped. Records without
    `published-print` keep `issued`."""
    parts = _date_parts(csl, "published-print")
    if parts is None:
        return
    year = str(parts[0])
    old_year, old_month = entry.value("year"), entry.get("month")
    fields = []
    for n, v in entry.fields:
        if n.lower() == "year":
            v = "{%s}" % year
        elif n.lower() == "month" and len(parts) > 1:
            if convert_month(v).strip().lower() != MONTH_MACROS[parts[1] - 1]:
                v = MONTH_MACROS[parts[1] - 1]
        elif n.lower() == "month" and old_year != year:
            continue
        fields.append((n, v))
    if entry.get("year") is None:
        fields.append(("year", "{%s}" % year))
    if len(parts) > 1 and entry.get("month") is None:
        fields.append(("month", MONTH_MACROS[parts[1] - 1]))
    entry.fields = fields
    new_month = entry.get("month")
    if old_year != year or (old_month or "").lower() != (new_month or "").lower():
        if log:
            log("date: the print issue (Crossref published-print %s), not the earliest date:\n"
                "    fetched: year %s, month %s\n    written: year %s, month %s"
                % ("-".join("%02d" % p if i else str(p) for i, p in enumerate(parts)),
                   old_year, old_month, year, new_month))


def fetch_doi(doi, fetcher=fetch, log=None):
    """The DOI's BibTeX, with year and month from the print issue when the
    same record's CSL JSON names one (apply_print_date)."""
    url = doi_url(doi)
    e = parse_one(fetcher(url, "application/x-bibtex"))
    apply_print_date(e, _json(fetcher(url, CSL_JSON), url), log)
    return e


def fetch_arxiv(arxiv_id, fetcher=fetch, log=None):
    """The arXiv entry, or the published version if arXiv names a DOI."""
    e = parse_one(fetcher(arxiv_url(arxiv_id), None))
    doi = entry_doi(e)
    if doi:
        if log:
            log("arXiv %s names DOI %s; adding the published version instead" % (arxiv_id, doi))
        return fetch_doi(doi, fetcher, log)
    return e


# ---------------------------------------------------------------------------
# CITATION.cff: a small parser for the subset of YAML that CFF files use.
#
# Block mappings and sequences (including "key:" followed by "- item" at the
# key's own indentation), plain scalars (also continued on more-indented
# lines), single- and double-quoted scalars on one line, flow sequences of
# scalars on one line ("[a, 'b']"), literal and folded block scalars
# ("|", ">", with "-" or "+"), comments and a leading "---". Everything else
# (anchors, aliases, tags, flow mappings, multi-line quoted scalars, tabs in
# indentation, several documents) is refused, as is a file that does not
# parse: never a guess. Scalars stay strings (dates and numbers too).

CFF_KEY_RE = re.compile(r"^([A-Za-z0-9_][A-Za-z0-9_.-]*)[ \t]*:(?:[ \t]+(.*))?$")
CFF_DQ_ESCAPES = {'"': '"', "\\": "\\", "/": "/", "n": "\n", "t": "\t", "r": "\r", "0": "\0"}


class _CffParser(object):
    def __init__(self, text):
        if text.startswith("﻿"):
            text = text[1:]
        self.lines = [l.rstrip("\r") for l in text.split("\n")]
        self.i = 0

    def fail(self, msg, i=None):
        line = (self.i if i is None else i) + 1
        raise BibError("CITATION.cff line %d: %s (bibtool reads only the YAML subset in its "
                       "docstring, and refuses the rest)" % (line, msg))

    def peek(self):
        """(indent, content) of the next line that is not blank or a
        comment, moving past those; None at the end."""
        while self.i < len(self.lines):
            line = self.lines[self.i]
            body = line.lstrip(" ")
            if body.startswith("\t"):
                self.fail("tab in indentation")
            if body and not body.startswith("#"):
                if line.startswith("%"):
                    self.fail("YAML directive")
                if body.rstrip() in ("---", "...") and len(body) == len(line):
                    if self.i == 0 or all(not l.strip() or l.lstrip().startswith("#")
                                          for l in self.lines[:self.i]):
                        if body.rstrip() == "---":
                            self.i += 1
                            continue
                    self.fail("more than one YAML document")
                return len(line) - len(body), body.rstrip()
            self.i += 1
        return None

    def document(self):
        p = self.peek()
        if p is None:
            self.fail("empty file")
        if p[0] != 0:
            self.fail("unexpected indentation")
        value = self.block(0)
        if self.peek() is not None:
            self.fail("unexpected text")
        if not isinstance(value, dict):
            self.fail("the file is not a mapping")
        return value

    def block(self, indent):
        content = self.peek()[1]
        if content == "-" or content.startswith("- "):
            return self.sequence(indent)
        return self.mapping(indent)

    def mapping(self, indent):
        out = {}
        while True:
            p = self.peek()
            if p is None or p[0] < indent:
                return out
            if p[0] > indent:
                self.fail("unexpected indentation")
            m = CFF_KEY_RE.match(p[1])
            if not m:
                self.fail("expected 'key: value'")
            key = m.group(1)
            if key in out:
                self.fail("duplicate key %r" % key)
            self.i += 1
            out[key] = self.value(m.group(2), indent, compact_seq=True)

    def sequence(self, indent):
        out = []
        while True:
            p = self.peek()
            if p is None or p[0] != indent or not (p[1] == "-" or p[1].startswith("- ")):
                if p is not None and p[0] > indent:
                    self.fail("unexpected indentation")
                return out
            after = p[1][1:].lstrip(" ")
            col = indent + len(p[1]) - len(after)
            if after and (CFF_KEY_RE.match(after) or after == "-" or after.startswith("- ")):
                # "- key: value" or "- - item": the rest of the line starts a
                # nested block at its own column.
                self.lines[self.i] = " " * col + after
                out.append(self.block(col))
            else:
                self.i += 1
                out.append(self.value(after, indent, compact_seq=False))

    def value(self, rest, indent, compact_seq):
        """The value after 'key:' or '-' on a line at `indent` (already
        consumed); nested blocks are more indented."""
        rest = (rest or "").strip()
        if rest.startswith("#"):
            rest = ""
        if not rest:
            p = self.peek()
            if p is not None and p[0] > indent:
                return self.block(p[0])
            if compact_seq and p is not None and p[0] == indent and \
                    (p[1] == "-" or p[1].startswith("- ")):
                return self.sequence(indent)
            return None
        c = rest[0]
        if c in "|>":
            return self.block_scalar(rest, indent)
        if c in "\"'":
            s, tail = self.quoted(rest)
            if tail.strip() and not tail.strip().startswith("#"):
                self.fail("text after a quoted scalar", self.i - 1)
            return s
        if c == "[":
            return self.flow_sequence(rest)
        if c in "{&*!%@`]},?":
            self.fail("unsupported YAML %r" % c, self.i - 1)
        return self.plain(rest, indent)

    def quoted(self, s):
        """Parse a quoted scalar at the start of `s`; return (value, rest)."""
        q = s[0]
        out = []
        j = 1
        while j < len(s):
            c = s[j]
            if q == "'" and c == "'":
                if s[j + 1:j + 2] == "'":
                    out.append("'")
                    j += 2
                    continue
                return "".join(out), s[j + 1:]
            if q == '"' and c == '"':
                return "".join(out), s[j + 1:]
            if q == '"' and c == "\\":
                e = s[j + 1:j + 2]
                if e in CFF_DQ_ESCAPES:
                    out.append(CFF_DQ_ESCAPES[e])
                    j += 2
                    continue
                if e == "u" and re.match(r"[0-9A-Fa-f]{4}$", s[j + 2:j + 6]):
                    out.append(chr(int(s[j + 2:j + 6], 16)))
                    j += 6
                    continue
                self.fail("unsupported escape \\%s" % e, self.i - 1)
            out.append(c)
            j += 1
        self.fail("quoted scalar not closed on its line", self.i - 1)

    def flow_sequence(self, rest):
        body = rest.split(" #", 1)[0].strip()
        if not body.endswith("]") or "[" in body[1:] or "{" in body:
            self.fail("unsupported flow sequence", self.i - 1)
        body = body[1:-1].strip()
        out = []
        while body:
            if body[0] in "\"'":
                s, body = self.quoted(body)
                body = body.strip()
            else:
                s, _, body = body.partition(",")
                s = s.strip()
                body = "," + body if _ else ""
                if not s or s[0] in "&*!{}[]|>%@`":
                    self.fail("unsupported flow sequence item", self.i - 1)
            out.append(s)
            if body and not body.startswith(","):
                self.fail("unsupported flow sequence", self.i - 1)
            body = body[1:].strip()
        return out

    def plain(self, rest, indent):
        text = rest.split(" #", 1)[0].rstrip()
        parts = [text]
        while True:
            p = self.peek()
            if p is None or p[0] <= indent:
                break
            parts.append(p[1].split(" #", 1)[0].rstrip())
            self.i += 1
        s = " ".join(parts)
        if ": " in s or s.endswith(":"):
            self.fail("':' in an unquoted scalar", self.i - 1)
        return s

    def block_scalar(self, header, indent):
        m = re.match(r"^([|>])([+-]?)\s*(#.*)?$", header)
        if not m:
            self.fail("unsupported block scalar header %r" % header, self.i - 1)
        style, chomp = m.group(1), m.group(2)
        lines = []
        block_indent = None
        while self.i < len(self.lines):
            line = self.lines[self.i]
            body = line.lstrip(" ")
            if not body.strip():
                lines.append("")
                self.i += 1
                continue
            ind = len(line) - len(body)
            if block_indent is None:
                if ind <= indent:
                    break
                block_indent = ind
            if ind < block_indent:
                break
            if body.startswith("\t") and ind == block_indent:
                self.fail("tab in indentation")
            if style == ">" and ind > block_indent:
                self.fail("more-indented line in a folded block scalar")
            lines.append(line[block_indent:])
            self.i += 1
        trailing = 0
        while lines and lines[-1] == "":
            lines.pop()
            trailing += 1
        if style == "|":
            s = "\n".join(lines)
        else:
            s, run = "", 0
            for l in lines:
                if l == "":
                    run += 1
                    continue
                if s:
                    s += "\n" * run if run else " "
                s += l
                run = 0
        if not lines:
            return ""
        if chomp == "":
            return s + "\n"
        if chomp == "+":
            return s + "\n" * (1 + trailing)
        return s


def parse_cff(text):
    """Parse a CITATION.cff text into nested dicts, lists and strings.
    Raises BibError for anything outside the subset."""
    return _CffParser(text).document()


def _cff_str(d, key, where):
    v = d.get(key)
    if v is not None and not isinstance(v, str):
        raise BibError("CITATION.cff: %s%s is not a string" % (where, key))
    return v.strip() if v is not None else None


def cff_info(data):
    """The fields bibtool uses from a parsed CITATION.cff: a dict with
    title, authors (CFF author mappings), date_released, doi,
    identifier_dois, preferred_doi, repository_code and version. Raises
    BibError when one of them has the wrong shape."""
    info = {}
    for key in ("title", "date-released", "doi", "repository-code", "version"):
        info[key.replace("-", "_")] = _cff_str(data, key, "")
    authors = data.get("authors")
    if authors is not None and not (isinstance(authors, list) and
                                    all(isinstance(a, dict) for a in authors)):
        raise BibError("CITATION.cff: authors is not a list of mappings")
    info["authors"] = authors or []
    ids = data.get("identifiers") or []
    if not (isinstance(ids, list) and all(isinstance(x, dict) for x in ids)):
        raise BibError("CITATION.cff: identifiers is not a list of mappings")
    info["identifier_dois"] = [_cff_str(x, "value", "identifiers: ") for x in ids
                               if _cff_str(x, "type", "identifiers: ") == "doi"]
    pref = data.get("preferred-citation")
    if pref is not None and not isinstance(pref, dict):
        raise BibError("CITATION.cff: preferred-citation is not a mapping")
    info["preferred_doi"] = _cff_str(pref, "doi", "preferred-citation: ") if pref else None
    if info["date_released"] is not None and not re.match(r"^[0-9]{4}-[0-9]{2}-[0-9]{2}$",
                                                          info["date_released"]):
        raise BibError("CITATION.cff: date-released %r is not YYYY-MM-DD" % info["date_released"])
    return info


# ---------------------------------------------------------------------------
# Software entries from a forge URL (GitHub, or a GitLab instance in
# GITLAB_HOSTS).

GITHUB_HOSTS = ("github.com", "www.github.com")
# GitLab instances whose public API bibtool reads: an allow-list (see
# "Software entries"). A project adds hosts in workflow.json
# (bibtool.gitlab_hosts); configure() sets GITLAB_HOSTS to both.
BASE_GITLAB_HOSTS = ("gitlab.com", "i10git.cs.fau.de")
GITLAB_HOSTS = BASE_GITLAB_HOSTS
GITHUB_API = "https://api.github.com"
GITHUB_JSON = "application/vnd.github+json"
GITHUB_RAW = "application/vnd.github.raw"
FORGE_NAME_RE = re.compile(r"^[A-Za-z0-9_.-]+$")

LATEX_SPECIALS = {
    "\\": "\\textbackslash{}", "{": "\\{", "}": "\\}", "$": "\\$", "&": "\\&",
    "%": "\\%", "#": "\\#", "_": "\\_", "~": "\\textasciitilde{}", "^": "\\textasciicircum{}",
}


def latex_escape(s):
    """Plain text (from JSON or CITATION.cff) as LaTeX text."""
    return "".join(LATEX_SPECIALS.get(c, c) for c in " ".join(s.split()))


def normalize_url(s):
    """A url field reduced for duplicate checks: no scheme, lowercase host
    without www., no trailing slash; on a forge (GitHub, GITLAB_HOSTS), no
    .git and lowercase path, since forges match repository paths without
    case."""
    s = (s or "").strip()
    m = re.match(r"^[A-Za-z][A-Za-z0-9+.-]*://([^/?#]+)(.*)$", s)
    if not m:
        return s or None
    host = m.group(1).lower()
    if host.startswith("www."):
        host = host[4:]
    path = m.group(2).rstrip("/")
    if host == "github.com" or host in GITLAB_HOSTS:
        path = re.sub(r"\.git$", "", path).lower()
    return host + path


def entry_url(entry):
    return normalize_url(entry.value("url"))


# What to do instead, for a URL= on a host that is neither a forge bibtool
# reads nor PMLR: (hosts, advice). Any other host gets UNKNOWN_HOST_OTHER.
UNKNOWN_HOST_ADVICE = (
    (("shadertoy.com", "www.shadertoy.com"),
     "a Shadertoy shader is cited as a web page: MANUAL=webpage with a PDF of the page saved "
     "from the owner's browser (PDF=) or the owner's NOTES.md for the shader (NOTES=), and "
     "URL=https://www.shadertoy.com/view/<id>; or, if the shader's source lives on GitHub, "
     "URL=<that repository>"),
    (("youtube.com", "www.youtube.com", "m.youtube.com", "youtu.be", "bilibili.com",
      "www.bilibili.com"),
     "videos are not cited as sources and are never bibliography entries; see the project's "
     "own rule for noting one (tex/STYLE-project.md), if it has one"),
    (("crates.io", "www.crates.io"),
     "cite the crate's repository, pinned to the release the build uses: URL=<repository> "
     "TAG=<tag> (crates.io's page for the crate names the repository; the version is in "
     "Cargo.lock, its tag in the repository's tag list)"),
)
UNKNOWN_HOST_OTHER = (
    "for a web page or a talk's slides, MANUAL=webpage or MANUAL=talk, and for a book chapter "
    "online with no DOI, MANUAL=incollection, with a PDF of it (PDF=; tex/AGENTS.md, "
    "\"Manual entries\"); a GitLab instance is added to bibtool.gitlab_hosts in "
    "workflow.json, with the owner's agreement")


def unknown_host_message(host):
    """The refusal of URL= on a host bibtool does not fetch, saying what
    URL= takes and what to do instead (UNKNOWN_HOST_ADVICE)."""
    advice = UNKNOWN_HOST_OTHER
    for hosts, text in UNKNOWN_HOST_ADVICE:
        if host in hosts:
            advice = text
    return ("unknown host %s: URL= fetches software from GitHub and these GitLab instances "
            "(GITLAB_HOSTS): %s, and PMLR paper pages (%s). Instead: %s"
            % (host, ", ".join(GITLAB_HOSTS), ", ".join(PMLR_HOSTS), advice))


def parse_forge_url(url):
    """(forge, host, path) of a repository URL on an allowed forge:
    ("github", "github.com", "<owner>/<repo>") or
    ("gitlab", <host>, "<group>/.../<project>") for a host in GITLAB_HOSTS.
    Any other host or shape is refused."""
    u = urllib.parse.urlsplit((url or "").strip())
    host = (u.hostname or "").lower()
    if u.scheme not in ("http", "https") or not host:
        raise BibError("not a repository URL: %r" % url)
    if host in GITHUB_HOSTS:
        forge, host, shape = "github", "github.com", "https://github.com/<owner>/<repo>"
    elif host in GITLAB_HOSTS:
        forge, shape = "gitlab", "https://%s/<group>/.../<project>" % host
    else:
        raise BibError(unknown_host_message(host))
    parts = [p for p in u.path.split("/") if p]
    if parts:
        parts[-1] = re.sub(r"\.git$", "", parts[-1])
    count_ok = len(parts) == 2 if forge == "github" else len(parts) >= 2
    if (u.query or u.fragment or u.port or u.username or not count_ok
            or not all(FORGE_NAME_RE.match(p) and p not in (".", "..", "-") for p in parts)):
        raise BibError("expected %s, got %r" % (shape, url))
    return forge, host, "/".join(parts)


def _json(text, url):
    try:
        return json.loads(text)
    except ValueError:
        raise BibError("%s did not return JSON" % url)


def _need(d, path, url):
    """d[path[0]][path[1]]...; BibError naming `url` if missing or empty."""
    v = d
    for k in path:
        if not isinstance(v, dict) or not v.get(k):
            raise BibError("unexpected response from %s: no %s" % (url, ".".join(path)))
        v = v[k]
    return v


def cff_author(a):
    """One CFF author as a BibTeX name: 'von Last, Jr, First', or a braced
    entity name."""
    def get(k):
        v = a.get(k)
        if v is not None and not isinstance(v, str):
            raise BibError("CITATION.cff: author %s is not a string" % k)
        return latex_escape(v) if v and v.strip() else None

    family, given = get("family-names"), get("given-names")
    particle, suffix = get("name-particle"), get("name-suffix")
    if family:
        last = particle + " " + family if particle else family
        parts = [last] + ([suffix] if suffix else []) + ([given] if given else [])
        if suffix and not given:
            parts.append("")
        return ", ".join(parts)
    name = get("name")
    if name:
        return "{" + name + "}"
    raise BibError("CITATION.cff: an author has neither family-names nor name")


def software_entry(author, title, year, repo_url, sha, date, tag=None):
    note = ("Version %s, commit %s, %s" % (latex_escape(tag), sha, date) if tag
            else "Commit %s, %s" % (sha, date))
    fields = [
        ("author", "{%s}" % author),
        ("title", "{%s}" % title),
        ("year", "{%s}" % year),
        ("url", "{%s}" % repo_url),
        ("note", "{%s}" % note),
    ]
    return Entry("misc", "new", fields)


# Release tags (--tag) and Cargo.toml (see "Software entries").

FORGE_TAG_RE = re.compile(r"^[A-Za-z0-9_.+-]+(/[A-Za-z0-9_.+-]+)*$")
CARGO_TOML = "Cargo.toml"
CARGO_PATH_RE = re.compile(r"^([A-Za-z0-9_.+-]+/)*Cargo\.toml$")
# A Cargo.toml author with one of these words is an organisation, braced.
CARGO_ORG_RE = re.compile(r"\b(developers|contributors|team|authors|project)\b", re.IGNORECASE)
CARGO_WORKSPACE = "workspace"  # cargo_authors: authors.workspace = true


def check_tag(tag):
    """--tag as given: a tag name of letters, digits and . _ + - (with /
    between parts). Raises BibError."""
    t = (tag or "").strip()
    if not FORGE_TAG_RE.match(t) or any(p in (".", "..") for p in t.split("/")):
        raise BibError("--tag %r is not a tag name bibtool takes (letters, digits and . _ + -, "
                       "parts joined by /)" % tag)
    return t


def check_cargo_toml(path):
    """--cargo-toml as given: a path in the repository, from its root, to a
    file named Cargo.toml. Raises BibError."""
    p = (path or "").strip()
    if not CARGO_PATH_RE.match(p) or any(x in (".", "..") for x in p.split("/")):
        raise BibError("--cargo-toml %r is not a path from the repository's root to a "
                       "Cargo.toml (e.g. wgpu/Cargo.toml)" % path)
    return p


def _toml_statements(text, where):
    """The statements of a TOML text, as (line, text) pairs: a table header
    or a key = value, with comments dropped and a value that spans lines
    (an array) joined. Strings are kept as written. Raises BibError."""
    def fail(line, msg):
        raise BibError("%s line %d: %s (bibtool reads only the authors of [package] and "
                       "[workspace.package]; ask the owner for AUTHOR=)" % (where, line, msg))

    out, cur, depth, line, start, i, n = [], [], 0, 1, 1, 0, len(text)
    while i < n:
        c = text[i]
        if not "".join(cur).strip():
            start = line
        if text.startswith('"""', i) or text.startswith("'''", i):
            j = text.find(text[i:i + 3], i + 3)
            if j < 0:
                fail(line, "an unterminated multi-line string")
            while text.startswith(text[i], j + 3) and j + 3 < n:
                j += 1  # up to two quotes before the closing three belong to the string
            cur.append(text[i:j + 3])
            line += text.count("\n", i, j + 3)
            i = j + 3
            continue
        if c in "\"'":
            j = i + 1
            while j < n and text[j] != c and text[j] != "\n":
                j += 2 if c == '"' and text[j] == "\\" else 1
            if j >= n or text[j] != c:
                fail(line, "an unterminated string")
            cur.append(text[i:j + 1])
            i = j + 1
            continue
        if c == "#":
            j = text.find("\n", i)
            i = n if j < 0 else j
            continue
        if c in "[{":
            depth += 1
        elif c in "]}":
            depth -= 1
            if depth < 0:
                fail(line, "an unmatched %s" % c)
        if c == "\n":
            line += 1
            if depth == 0:
                if "".join(cur).strip():
                    out.append((start, "".join(cur).strip()))
                cur = []
                i += 1
                continue
        cur.append(c)
        i += 1
    if depth != 0:
        fail(line, "an unclosed [ or {")
    if "".join(cur).strip():
        out.append((start, "".join(cur).strip()))
    return out


TOML_ESCAPES = {"b": "\b", "t": "\t", "n": "\n", "f": "\f", "r": "\r", '"': '"', "\\": "\\"}
TOML_STRING_RE = re.compile(r'"((?:[^"\\]|\\.)*)"|\'([^\']*)\'')
TOML_ESCAPE_RE = re.compile(r"\\(u[0-9A-Fa-f]{4}|U[0-9A-Fa-f]{8}|.)")


def _toml_string_array(value, fail):
    """A TOML array of one-line strings, as a list. Anything else: fail(msg)."""
    v = value.strip()
    if not (v.startswith("[") and v.endswith("]")):
        fail("authors is not an array")
    items, i, body = [], 0, v[1:-1]
    while True:
        while i < len(body) and body[i] in " \t\r\n":
            i += 1
        if i >= len(body):
            break
        if body.startswith('"""', i) or body.startswith("'''", i):
            fail("a multi-line string in authors")
        m = TOML_STRING_RE.match(body, i)
        if not m:
            fail("authors holds something other than strings")
        if m.group(1) is not None:
            def esc(e):
                k = e.group(1)
                if k[0] in "uU":
                    return chr(int(k[1:], 16))
                if k not in TOML_ESCAPES:
                    fail("an unknown escape \\%s in authors" % k)
                return TOML_ESCAPES[k]
            items.append(TOML_ESCAPE_RE.sub(esc, m.group(1)))
        else:
            items.append(m.group(2))
        i = m.end()
        while i < len(body) and body[i] in " \t\r\n":
            i += 1
        if i < len(body):
            if body[i] != ",":
                fail("authors holds something other than strings")
            i += 1
    return items


def _toml_key(raw):
    return re.sub(r"\s*\.\s*", ".", raw.strip())


def cargo_authors(text, where="Cargo.toml"):
    """The authors that a Cargo.toml gives, read from the subset of TOML
    bibtool understands: {"package": a list, CARGO_WORKSPACE (authors.workspace
    = true) or None, "has_package": whether it has a [package] table,
    "workspace": [workspace.package]'s list or None}. Any other way of
    writing authors in those tables (or the tables as dotted keys or inline
    tables) is refused rather than guessed. Raises BibError."""
    found = {"package": None, "has_package": False, "workspace": None}
    table = None
    for line, st in _toml_statements(text, where):
        def fail(msg):
            raise BibError("%s line %d: %s (bibtool reads only the authors of [package] and "
                           "[workspace.package]; ask the owner for AUTHOR=)" % (where, line, msg))
        if st.startswith("["):
            inner = st[2:-2] if st.startswith("[[") and st.endswith("]]") else st[1:-1]
            if not st.endswith("]"):
                fail("a table header with text after it")
            table = _toml_key(inner)
            if table in ("package.authors", "workspace.package.authors"):
                fail("authors written as a table")
            if table == "package":
                found["has_package"] = True
            continue
        k = -1
        for m in re.finditer(r'"(?:[^"\\]|\\.)*"|\'[^\']*\'|=', st):
            if m.group(0) == "=":
                k = m.start()
                break
        if k < 0:
            fail("a line that is neither a table header nor key = value")
        key, value = _toml_key(st[:k]), st[k + 1:].strip()
        full = (table + "." + key) if table else key
        if full.startswith("package.authors") or full.startswith("workspace.package.authors"):
            slot = "package" if full.startswith("package.") else "workspace"
            rest = full[len("package.authors" if slot == "package"
                            else "workspace.package.authors"):]
            if table not in ("package", "workspace.package"):
                fail("authors given as a dotted key outside its table")
            if found[slot] is not None:
                fail("authors given twice")
            if rest == "" and value.startswith("["):
                found[slot] = _toml_string_array(value, fail)
            elif slot == "package" and ((rest == ".workspace" and value == "true") or (
                    rest == "" and re.match(r"^\{\s*workspace\s*=\s*true\s*\}$", value))):
                found[slot] = CARGO_WORKSPACE
            else:
                fail("authors written in a form bibtool does not read: %s" % st)
        elif table is None and (key in ("package", "workspace") or key.startswith("package.")
                                or key.startswith("workspace.package")):
            fail("the %s table written as a key, not as [%s]" % (key.split(".")[0], key))
        elif table == "workspace" and key.startswith("package"):
            fail("[workspace.package] written as a key of [workspace]")
    return found


def cargo_author_field(names, where):
    """Cargo.toml's authors as a BibTeX author field: each name as given,
    its <email> dropped, joined by "and"; a name with developers,
    contributors, team, authors or project in it is braced as an
    organisation. A name BibTeX would misread (a comma, the word "and")
    is refused. Raises BibError."""
    out = []
    for raw in names:
        name = re.sub(r"\s*<[^<>]*>\s*$", "", raw).strip()
        if not name or "<" in name or ">" in name:
            raise BibError("%s: author %r is not a name (with an optional <email>); ask the "
                           "owner for AUTHOR=" % (where, raw))
        name = latex_escape(name)
        if CARGO_ORG_RE.search(name):
            out.append("{" + name + "}")
        elif "," in name or re.search(r"\band\b", name, re.IGNORECASE) or "{" in name:
            raise BibError("%s: author %r would be misread by BibTeX; ask the owner for "
                           "AUTHOR=" % (where, raw))
        else:
            out.append(name)
    return " and ".join(out)


def _check_owner_field(option, value, example):
    """Validate a field the owner gives (--author, --title): one line,
    balanced braces, no HTML; return it stripped. Raises BibError."""
    value = (value or "").strip()
    depth = 0
    for c in value:
        depth += {"{": 1, "}": -1}.get(c, 0)
        if depth < 0:
            break
    if not value or "\n" in value or depth != 0:
        raise BibError("%s must be one line of BibTeX with balanced braces, e.g. %s"
                       % (option, example))
    m = TAG_RE.search(value) or ENTITY_RE.search(value)
    if m:
        raise BibError("%s contains HTML %r" % (option, m.group(0)))
    return value


def check_author(author):
    """Validate an --author value (a BibTeX author field, given by the
    owner); return it stripped. Raises BibError."""
    return _check_owner_field("--author", author, "'Testauthor, Ann and Other, Bob'")


# Corrections to DOI records (module docstring, "Corrections"): the
# project's table, read by load_corrections() from CORRECTIONS_PATH.
CORRECTION_KEYS = ("doi", "field", "fetched", "written", "source")


def load_corrections(path):
    """The corrections table at `path` (see "Configuration") as
    {DOI: [(field, value fetched or None if missing, value written, source)]}.
    Raises BibError if the file is missing or malformed."""
    try:
        with open(path, encoding="utf-8") as f:
            rows = json.load(f)
    except OSError as err:
        raise BibError("cannot read the corrections table %s: %s" % (path, err))
    except ValueError as err:
        raise BibError("the corrections table %s is not valid JSON: %s" % (path, err))
    if not isinstance(rows, list):
        raise BibError("the corrections table %s must hold a list of rows" % path)
    table = {}
    for i, row in enumerate(rows):
        where = "the corrections table %s, row %d" % (path, i + 1)
        if not isinstance(row, dict) or set(row) != set(CORRECTION_KEYS):
            raise BibError("%s: a row is an object with exactly the keys %s"
                           % (where, ", ".join(CORRECTION_KEYS)))
        for k in CORRECTION_KEYS:
            if k == "fetched" and row[k] is None:
                continue
            if not isinstance(row[k], str) or not row[k].strip():
                raise BibError("%s: %s must be a non-empty string%s"
                               % (where, k, " or null" if k == "fetched" else ""))
        doi = normalize_doi(row["doi"])
        field = row["field"].lower()
        if any(f == field for f, _, _, _ in table.get(doi, [])):
            raise BibError("%s: a second row for %s of %s" % (where, field, doi))
        table.setdefault(doi, []).append((field, row["fetched"], row["written"], row["source"]))
    return table


def apply_corrections(entry, log=None, corrections=None):
    """Apply the corrections table's rows for the entry's DOI (the project's
    table unless `corrections` is given). Raises BibError if the record no
    longer holds the wrong value."""
    where = "the corrections table"
    if corrections is None:
        if CORRECTIONS_PATH is None:
            return
        corrections = load_corrections(CORRECTIONS_PATH)
        where = os.path.relpath(CORRECTIONS_PATH)
    rows = corrections.get(entry_doi(entry), [])
    for name, fetched, written, why in rows:
        got = entry.value(name)
        if got == written:
            continue
        if got != fetched:
            raise BibError("the row of %s for %s of %s no longer matches the record; "
                           "check the source and update the table:\n"
                           "    expected: %s\n    fetched:  %s"
                           % (where, name, entry_doi(entry), fetched or "(none)", got or "(none)"))
        _set_field(entry, name, written)
        if log:
            log("corrected %s (from %s):\n    fetched: %s\n    written: %s"
                % (name, why, fetched or "(none)", written))


def title_words(title):
    """A title's words for comparison: folded, so case, accents, markup and
    punctuation do not count."""
    return fold(title).split()


def _set_field(entry, name, value):
    """Set field `name` to the braced `value`, in place if present, else
    after the leading author/title fields (so a new author comes first)."""
    raw = "{%s}" % value
    if entry.get(name) is not None:
        entry.fields = [(n, raw if n.lower() == name else v) for n, v in entry.fields]
        return
    at = 0
    if name != "author":
        while at < len(entry.fields) and entry.fields[at][0].lower() in ("author", "title"):
            at += 1
    entry.fields = entry.fields[:at] + [(name, raw)] + entry.fields[at:]


def check_pdf(path):
    """Validate --pdf: an existing file whose name ends in .pdf, a name
    that is safe as a BibTeX field value. Returns its basename (what the
    entry records; the folder holding the PDFs is private). Raises
    BibError."""
    path = (path or "").strip()
    if not path.lower().endswith(".pdf"):
        raise BibError("--pdf must name a .pdf file, got %r" % path)
    if not os.path.isfile(path):
        raise BibError("--pdf names no file: %s" % path)
    name = os.path.basename(path)
    if not PDF_NAME_RE.match(name):
        raise BibError("--pdf: rename the file to letters, digits and . _ + - only: %r" % name)
    return name


def apply_title(entry, title, log=None, pdf=None):
    """Replace the fetched title by `title` (--title, given by the owner
    from the paper, never from memory). Without `pdf`, allowed only when it
    keeps the fetched title's words, in order, and at most adds words after
    them: it may restore case or acronym braces and complete a title the
    source cut short, nothing else. With `pdf` (--pdf, the basename of a
    local copy of the paper that the title was read from), any title is
    accepted and both are printed: for a source title that pdfLaTeX cannot
    set (Unicode maths) or a record with no title. Raises BibError."""
    title = _check_owner_field("--title", title, "'Primitives for the Manipulation of ...'")
    fetched = entry.value("title") or ""
    got, given = title_words(fetched), title_words(title)
    keeps = bool(got) and given[:len(got)] == got
    if not keeps and pdf is None:
        raise BibError("--title must keep the fetched title's words in order and may only add "
                       "words at its end (it fixes case and cut-short titles), unless --pdf "
                       "names the local PDF the title was read from:\n"
                       "    fetched: %s\n    given:   %s" % (fetched, title))
    _set_field(entry, "title", title)
    if log:
        how = ("by the owner, from the paper" if keeps else
               "from the PDF %s; it does not keep the fetched words, check it against the PDF"
               % pdf)
        log("title: given with --title (%s):\n    fetched: %s\n    written: %s"
            % (how, fetched or "(none)", title))


def author_names(field):
    """The names of a BibTeX author field, each as its folded words in
    order ("Jia-Wei, Hong" -> ["jia", "wei", "hong"])."""
    return [fold(n).split() for n in _split_top(field, re.compile(r"\s+and\s+", re.IGNORECASE))]


def apply_author(entry, author, pdf, log=None):
    """Replace or add the author field of a DOI entry with `author`
    (--author, BibTeX names read from the local PDF `pdf`, never from
    memory). When the record has authors, `author` may only re-split them
    (the source swapped given and family names, as Crossref does for
    10.1145/800076.802486): the same number of names, each with the same
    words (folded, so case, accents and punctuation do not count), in any
    order within the name. Raises BibError."""
    if pdf is None:
        raise BibError("--author with --doi needs --pdf: the local PDF the authors were read "
                       "from (never from memory)")
    author = check_author(author)
    fetched = entry.value("author")
    if fetched and fetched.strip():
        got, given = author_names(fetched), author_names(author)
        if len(got) != len(given) or any(sorted(a) != sorted(b) for a, b in zip(got, given)):
            raise BibError("--author may only re-split the record's names (same names, same "
                           "words, in the same order of authors): it fixes a family name the "
                           "source split wrongly, not other author changes:\n"
                           "    fetched: %s\n    given:   %s" % (fetched, author))
    _set_field(entry, "author", author)
    if log:
        log("author: given with --author (from the PDF %s; check it against the PDF):\n"
            "    fetched: %s\n    written: %s" % (pdf, fetched or "(none)", author))


def check_overrides(source, author=None, title=None, pdf=None):
    """Refuse option combinations that `add` and `refresh` never accept.
    `source` is 'doi', 'arxiv', 'pmlr' (--url on PMLR) or 'url' (a
    software repository). Raises BibError."""
    if author is not None and source in ("arxiv", "pmlr"):
        raise BibError("--author is only for a software --url, or for --doi with --pdf (arXiv "
                       "and PMLR entries keep their fetched authors)")
    if author is not None and source == "doi" and pdf is None:
        raise BibError("--author with --doi needs --pdf: the local PDF the authors were read "
                       "from (never from memory)")
    if title is not None and source == "url":
        raise BibError("--title is only for --doi, --arxiv and a PMLR --url")
    if pdf is not None:
        if source == "url":
            raise BibError("--pdf is only for --doi, --arxiv, a PMLR --url and --manual")
        if author is None and title is None:
            raise BibError("--pdf backs an --author or --title override; give one of them")


def utc_date(stamp, url):
    """The UTC date (YYYY-MM-DD) of an ISO 8601 time stamp with a UTC offset
    or Z, as forges give commit times. Raises BibError."""
    t = stamp if isinstance(stamp, str) else ""
    try:
        d = datetime.datetime.fromisoformat(t[:-1] + "+00:00" if t.endswith("Z") else t)
    except ValueError:
        d = None
    if d is None or d.tzinfo is None or not re.match(r"^[0-9]{4}-[0-9]{2}-[0-9]{2}T", t):
        raise BibError("unexpected response from %s: date %r" % (url, stamp))
    return d.astimezone(datetime.timezone.utc).strftime("%Y-%m-%d")


class ForgeRepo(object):
    """What fetch_url needs from a forge, for one repository pinned to the
    head of its default branch, or to a tag."""

    def __init__(self, forge, repo_url, branch, sha, date, name, description, fork,
                 read_file, owner_author, tag=None):
        self.forge = forge              # "GitHub" or "GitLab (<host>)", for messages
        self.repo_url = repo_url        # the repository's web URL, as the forge gives it
        self.branch, self.sha, self.date = branch, sha, date
        self.tag = tag                  # the tag pinned (--tag), or None for the branch head
        self.name, self.description, self.fork = name, description, fork
        self.read_file = read_file      # (path) -> the file's text at sha, or None
        self.owner_author = owner_author  # (log) -> the owner's name as a BibTeX author

    def cff(self):
        return self.read_file("CITATION.cff")


def _check_sha(sha, url):
    if not isinstance(sha, str) or not re.match(r"^[0-9a-f]{40}$", sha):
        raise BibError("unexpected response from %s: sha %r" % (url, sha))
    return sha


def _no_tag(tag, repo_url):
    return BibError("the repository has no tag %r (its tags: %s/tags); find the tag of the "
                    "version Cargo.lock names in that list (workspaces often tag "
                    "<crate>-v<version>)" % (tag, repo_url.rstrip("/")))


def _github_repo(path, fetcher, tag=None):
    """GitHub's REST API, unauthenticated: the repository, the head commit of
    its default branch (or the commit of the tag `tag`: /git/ref/tags/<tag>
    must answer, so an unknown tag or a branch name is refused, then
    /commits/refs/tags/<tag> gives the tagged commit, never a branch of the
    same name; the tag's / are kept, measured 2026-12-13 for
    googleapis/google-cloud-go's storage/v1.30.0), and files at that commit."""
    base = "%s/repos/%s" % (GITHUB_API, path)
    info = _json(fetcher(base, GITHUB_JSON), base)
    branch = _need(info, ["default_branch"], base)
    repo_url = _need(info, ["html_url"], base)
    if tag is not None:
        quoted = urllib.parse.quote(tag, safe="/")
        try:
            fetcher("%s/git/ref/tags/%s" % (base, quoted), GITHUB_JSON)
        except NotFound:
            raise _no_tag(tag, repo_url)
        commit_api = "%s/commits/refs/tags/%s" % (base, quoted)
    else:
        commit_api = "%s/commits/%s" % (base, urllib.parse.quote(branch, safe=""))
    commit = _json(fetcher(commit_api, GITHUB_JSON), commit_api)
    sha = _check_sha(_need(commit, ["sha"], commit_api), commit_api)
    date = utc_date(_need(commit, ["commit", "committer", "date"], commit_api), commit_api)

    def read_file(name):
        try:
            return fetcher("%s/contents/%s?ref=%s" % (base, urllib.parse.quote(name, safe="/"),
                                                      sha), GITHUB_RAW)
        except NotFound:
            return None

    def owner_author(log):
        return _github_owner_author(info, base, fetcher, log)

    return ForgeRepo("GitHub", repo_url, branch, sha, date, _need(info, ["name"], base),
                     info.get("description"), bool(info.get("fork")), read_file, owner_author,
                     tag)


def _github_owner_author(info, base, fetcher, log):
    """The repository owner's display name, as a BibTeX author."""
    login = _need(info, ["owner", "login"], base)
    user_api = "%s/users/%s" % (GITHUB_API, urllib.parse.quote(login, safe=""))
    user = _json(fetcher(user_api, GITHUB_JSON), user_api)
    name = (user.get("name") or "").strip()
    if not name:
        raise BibError("the GitHub owner %s has no display name to use as the author; "
                       "stop and ask" % login)
    author = latex_escape(name)
    if user.get("type") == "Organization":
        author = "{" + author + "}"
    log("author: the owner's display name, %r (GitHub %s %s)"
        % (name, (user.get("type") or "account").lower(), login))
    return author


def _gitlab_repo(host, path, fetcher, tag=None):
    """GitLab's REST API (v4), unauthenticated: the project, the head commit
    of its default branch (or the commit of `tag`, from
    /repository/tags/<tag>), and files at that commit."""
    base = "https://%s/api/v4/projects/%s" % (host, urllib.parse.quote(path, safe=""))
    info = _json(fetcher(base, None), base)
    branch = _need(info, ["default_branch"], base)
    repo_url = _need(info, ["web_url"], base)
    if urllib.parse.urlsplit(repo_url).hostname != host:
        raise BibError("unexpected response from %s: web_url %r is not on %s"
                       % (base, repo_url, host))
    if tag is not None:
        tag_api = "%s/repository/tags/%s" % (base, urllib.parse.quote(tag, safe=""))
        try:
            commit_api, commit = tag_api, _json(fetcher(tag_api, None), tag_api).get("commit")
        except NotFound:
            raise _no_tag(tag, repo_url + "/-")
        if not isinstance(commit, dict):
            raise BibError("unexpected response from %s: no commit" % tag_api)
    else:
        commit_api = "%s/repository/commits/%s" % (base, urllib.parse.quote(branch, safe=""))
        commit = _json(fetcher(commit_api, None), commit_api)
    sha = _check_sha(_need(commit, ["id"], commit_api), commit_api)
    date = utc_date(_need(commit, ["committed_date"], commit_api), commit_api)

    def read_file(name):
        try:
            return fetcher("%s/repository/files/%s/raw?ref=%s"
                           % (base, urllib.parse.quote(name, safe=""), sha), None)
        except NotFound:
            return None

    def owner_author(log):
        ns = info.get("namespace") or {}
        name = (ns.get("name") or "").strip() if isinstance(ns.get("name"), str) else ""
        if not name:
            raise BibError("unexpected response from %s: no namespace.name" % base)
        author = latex_escape(name)
        if ns.get("kind") != "user":
            author = "{" + author + "}"
        log("author: the namespace's name, %r (GitLab %s %s on %s)"
            % (name, ns.get("kind") or "namespace", ns.get("full_path") or "?", host))
        return author

    return ForgeRepo("GitLab (%s)" % host, repo_url, branch, sha, date,
                     _need(info, ["name"], base), info.get("description"),
                     bool(info.get("forked_from_project")), read_file, owner_author, tag)


def _cargo_author(repo, cargo_toml, log):
    """The BibTeX author from the crate's Cargo.toml at the pinned commit
    (`cargo_toml`, a path in the repository, or None for the root's
    Cargo.toml), following authors.workspace = true to the root's
    [workspace.package]; None when it gives no authors. Without
    `cargo_toml`, the root's Cargo.toml is read for every repository
    without a usable CITATION.cff, Rust or not: when it is missing, not
    text, or written in a way bibtool does not read (or gives authors it
    refuses), `add` says why and goes on to the forge owner (None). A file
    named with `cargo_toml` that is missing or unreadable is refused
    (BibError), since it was asked for."""
    if cargo_toml is not None:
        return _cargo_author_from(repo, cargo_toml, repo.read_file(cargo_toml), log)
    try:
        text = repo.read_file(CARGO_TOML)
    except NotText as err:  # any other failed fetch (a rate limit) still stops `add`
        log("the root %s is not used: %s" % (CARGO_TOML, err))
        return None
    try:
        # Reads no other file: every BibError here is about the text.
        return _cargo_author_from(repo, None, text, log)
    except BibError as err:
        log("the root %s at commit %s is not used: %s" % (CARGO_TOML, repo.sha, err))
    return None


def _cargo_author_from(repo, cargo_toml, text, log):
    """_cargo_author for the file `cargo_toml` (None: the root's), whose
    text at the pinned commit is `text` (None: missing)."""
    path = cargo_toml or CARGO_TOML
    if text is None:
        if cargo_toml:
            raise BibError("the repository has no %s at commit %s" % (path, repo.sha))
        log("the repository has no %s at its root" % CARGO_TOML)
        return None
    found = cargo_authors(text, path)
    names, source = found["package"], "%s's [package]" % path
    if names == CARGO_WORKSPACE:
        if path == CARGO_TOML:
            ws = found
        else:
            root = repo.read_file(CARGO_TOML)
            if root is None:
                raise BibError("%s has authors.workspace = true, but the repository has no %s "
                               "at its root; ask the owner for AUTHOR=" % (path, CARGO_TOML))
            ws = cargo_authors(root, CARGO_TOML)
        names = ws["workspace"]
        source = "%s's [workspace.package], which %s's authors.workspace = true names" % (
            CARGO_TOML, path)
        if not names:
            raise BibError("%s has authors.workspace = true, but %s's [workspace.package] has "
                           "no authors; ask the owner for AUTHOR=" % (path, CARGO_TOML))
    elif names is None and not found["has_package"] and found["workspace"]:
        names = found["workspace"]
        source = ("%s's [workspace.package] (a workspace root, no [package]: pass "
                  "CARGO_TOML=<crate>/Cargo.toml for the crate's own)" % path)
    if not names:
        log("%s at commit %s gives no authors" % (path, repo.sha))
        return None
    author = cargo_author_field(names, path)
    log("author: from %s at commit %s, emails dropped: %s" % (source, repo.sha, author))
    log("  if it is doubtful for this crate (one maintainer of a large project, an organisation "
        "for a personal crate), ask the owner and add again with AUTHOR=")
    return author


def fetch_url(url, bib, fetcher=fetch, log=None, author=None, tag=None, cargo_toml=None):
    """A software entry for a repository on GitHub or an allowed GitLab
    instance, pinned to `tag` (--tag) or else to the latest commit of its
    default branch. Source order for the authors: the repository's
    CITATION.cff at that commit, unless its preferred-citation DOI is
    already in `bib`; then (or without a CITATION.cff) the authors of the
    crate's Cargo.toml (`cargo_toml`, default the root's); then the forge's
    owner metadata. A CITATION.cff that gives the software a DOI is
    refused: add the DOI. `author` (--author, given by the owner) replaces
    Cargo.toml's authors and the owner's name; with a CITATION.cff it is
    refused, and so is `cargo_toml`."""
    log = log or (lambda msg: None)
    if author is not None:
        author = check_author(author)
    if tag is not None:
        tag = check_tag(tag)
    if cargo_toml is not None:
        cargo_toml = check_cargo_toml(cargo_toml)
        if author is not None:
            raise BibError("--cargo-toml names where the authors are read, and --author gives "
                           "them: give one")
    forge, host, path = parse_forge_url(url)
    if forge == "github":
        repo = _github_repo(path, fetcher, tag)
    else:
        repo = _gitlab_repo(host, path, fetcher, tag)
    sha, date = repo.sha, repo.date
    if tag is not None:
        log("pinned %s at tag %s: commit %s (%s)" % (repo.repo_url, tag, sha, date))
    else:
        log("pinned %s at commit %s (%s), the head of its default branch %s"
            % (repo.repo_url, sha, date, repo.branch))
        log("  no TAG= given: a crate the build uses is pinned to its release instead: its "
            "version in Cargo.lock, the matching tag in the repository's tag list, then TAG=")

    cff_text = repo.cff()
    if cff_text is not None:
        cff = cff_info(parse_cff(cff_text))
        dois = [d for d in [cff["doi"]] + cff["identifier_dois"] if d]
        if dois:
            raise BibError("the repository's CITATION.cff gives the software its own DOI (%s); "
                           "add it with `make -C tex bib-add DOI=%s` instead"
                           % (", ".join(dois), dois[0]))
        pref = normalize_doi(cff["preferred_doi"])
        cited = [e.key for e in bib.entries if pref and entry_doi(e) == pref]
        if cited:
            log("CITATION.cff's preferred-citation (DOI %s) is already in the bibliography as %s, "
                "so it describes a paper we cite, not the code; using Cargo.toml's authors, else %s "
                "metadata, instead"
                % (pref, cited[0], repo.forge))
        else:
            if author is not None:
                raise BibError("the repository's CITATION.cff names the authors; --author is "
                               "only for entries built from forge metadata")
            if cargo_toml is not None:
                raise BibError("the repository's CITATION.cff names the authors; --cargo-toml "
                               "is only for entries without one")
            if not cff["title"] or not cff["authors"]:
                raise BibError("the repository's CITATION.cff has no title or no authors")
            log("using the repository's CITATION.cff at commit %s" % sha)
            year = (cff["date_released"] or date)[:4]
            authors = " and ".join(cff_author(a) for a in cff["authors"])
            return software_entry(authors, latex_escape(cff["title"]), year, repo.repo_url,
                                  sha, date, tag)
    else:
        log("the repository has no CITATION.cff; using Cargo.toml's authors, else %s metadata"
            % repo.forge)

    if author is not None:
        log("author: %s (given with --author; Cargo.toml and the owner's name on %s are not "
            "used)" % (author, repo.forge))
    else:
        author = _cargo_author(repo, cargo_toml, log)
        if author is None:
            author = repo.owner_author(log)
            log("  the owner may be a maintainer, a group or a mirror's owner rather than the "
                "code's authors: ask the owner, and add again with AUTHOR= if it is not right")
    if repo.description:
        log("repository description (not written): %s" % repo.description)
    if repo.fork:
        log("note: %s marks this repository as a fork" % repo.forge)
    return software_entry(author, latex_escape(repo.name), date[:4], repo.repo_url, sha, date,
                          tag)


# ---------------------------------------------------------------------------
# PMLR proceedings pages (see "PMLR entries").

PMLR_HOSTS = ("proceedings.mlr.press",)
PMLR_PATH_RE = re.compile(r"^/v([0-9]+)/([A-Za-z0-9_-]+)\.html$")
PMLR_BIBTEX_RE = re.compile(r'<code[^>]*\bid="bibtex"[^>]*>(.*?)</code>', re.DOTALL)
PMLR_DROPPED = ("abstract", "pdf")


def is_pmlr_url(url):
    host = (urllib.parse.urlsplit((url or "").strip()).hostname or "").lower()
    return host in PMLR_HOSTS


def parse_pmlr_url(url):
    """The canonical https URL of a PMLR paper page,
    https://proceedings.mlr.press/v<volume>/<id>.html; anything else on
    the host is refused."""
    u = urllib.parse.urlsplit((url or "").strip())
    if (u.scheme not in ("http", "https") or (u.hostname or "").lower() not in PMLR_HOSTS
            or u.query or u.fragment or u.port or u.username or not PMLR_PATH_RE.match(u.path)):
        raise BibError("expected a PMLR paper page, https://proceedings.mlr.press/v<volume>/"
                       "<id>.html, got %r" % url)
    return "https://proceedings.mlr.press" + u.path


def _pmlr_month(raw, log):
    """PMLR's month is the conference's days ({06--11 Jul}): the BibTeX
    macro of its one month name, or None (dropped) when it names none or
    several."""
    names = set(MONTH_NAMES.get(w, w) for w in re.findall(r"[a-z]+", strip_delimiters(raw).lower())
                if w in MONTH_MACROS or w in MONTH_NAMES)
    new = names.pop() if len(names) == 1 else None
    log("converted month (PMLR gives the conference's days):\n    fetched: %s\n    written: %s"
        % (raw, new or "(dropped: not one month)"))
    return new


def fetch_pmlr(url, fetcher=fetch, log=None):
    """PMLR's own BibTeX for a paper, from its page's "Cite this paper"
    block (HTML-escaped BibTeX). The entry's url must be the page asked
    for. abstract and pdf are dropped and month becomes a macro; each is
    printed."""
    log = log or (lambda msg: None)
    page = parse_pmlr_url(url)
    m = PMLR_BIBTEX_RE.search(fetcher(page, None))
    if not m:
        raise BibError("unexpected response from %s: no BibTeX block (id=\"bibtex\")" % page)
    e = parse_one(html.unescape(m.group(1)))
    if normalize_url(e.value("url")) != normalize_url(page):
        raise BibError("unexpected response from %s: its BibTeX names url %r" % (page, e.value("url")))
    log("using PMLR's BibTeX from %s" % page)
    fields = []
    for n, v in e.fields:
        if n.lower() in PMLR_DROPPED:
            log("dropped %s (PMLR's %s field; not part of the citation)" % (n, n))
            continue
        if n.lower() == "month":
            v = _pmlr_month(v, log)
            if v is None:
                continue
        fields.append((n, v))
    e.fields = fields
    if e.entry_type != e.entry_type.lower():
        log("converted type: @%s -> @%s" % (e.entry_type, e.entry_type.lower()))
        e.entry_type = e.entry_type.lower()
    return e


# ---------------------------------------------------------------------------
# Manual entries backed by a PDF or, for a Shadertoy page, the owner's notes
# (see "Manual entries").

# --manual kind -> (entry type, required fields beyond author, title, year
# and url, optional fields). Another kind needs a test and the owner's
# agreement (webpage, talk and incollection: owner, 2026-12-13).
MANUAL_TYPES = {
    "inproceedings": ("inproceedings", ("booktitle",), ("pages",)),
    "incollection": ("incollection", ("booktitle", "publisher"), ("editor", "chapter", "pages")),
    "phdthesis": ("phdthesis", ("school",), ()),
    "mastersthesis": ("mastersthesis", ("school",), ()),
    "webpage": ("misc", ("howpublished", "note"), ()),
    "talk": ("misc", ("howpublished", "note"), ("month",)),
}
# The kind marker of a manual @misc entry: its howpublished, written by
# bibtool and never given, so `check` can tell the kinds apart. Both styles
# a project uses print howpublished (and note, url), so the reader sees it.
WEBPAGE_MARKER = "Web page"
TALK_MARKER = "Slides of a talk at "
NOTES_FIELD = "notessource"  # the owner's NOTES.md, from the project root
NOTES_NAME = "NOTES.md"
NOTES_PATH_RE = re.compile(r"^[A-Za-z0-9._+-]+(/[A-Za-z0-9._+-]+)*$")
ACCESSED_RE = re.compile(r"^Accessed ([0-9]{4}-[0-9]{2}-[0-9]{2})$")
HANDLE_HOSTS = ("hdl.handle.net",)
HANDLE_PATH_RE = re.compile(r"^/([0-9][0-9.]*/[^/?#\s]+)$")
SHADERTOY_HOSTS = ("shadertoy.com", "www.shadertoy.com")
SHADERTOY_PATH_RE = re.compile(r"^/view/([A-Za-z0-9]+)$")
WAYBACK_API = "https://archive.org/wayback/available?url="


class HttpStatus(BibError):
    """A site answered with an HTTP error status (raised by `probe`), as
    opposed to a network error: only this sends a url to the archive."""


def probe(url):
    """GET `url` and discard the body: BibError unless it answers (after
    redirects) with a 2xx status; HttpStatus for an HTTP error status. For
    a manual entry's url, which may be a PDF."""
    req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    try:
        with urllib.request.urlopen(req, timeout=TIMEOUT) as resp:
            resp.read(1)
    except urllib.error.HTTPError as err:
        raise HttpStatus("fetching %s failed: HTTP %d %s" % (url, err.code, err.reason))
    except (urllib.error.URLError, OSError) as err:
        raise BibError("fetching %s failed: %s" % (url, err))


def shadertoy_url(url):
    """The one form of a Shadertoy url, https://www.shadertoy.com/view/<id>,
    for a url on shadertoy.com (www. added when missing), so `check`'s
    duplicate rule sees the same shader added twice; None for another host.
    Raises BibError for any other path on shadertoy.com."""
    u = urllib.parse.urlsplit((url or "").strip())
    if (u.hostname or "").lower() not in SHADERTOY_HOSTS:
        return None
    m = SHADERTOY_PATH_RE.match(u.path.rstrip("/"))
    try:
        port = u.port
    except ValueError:  # a malformed port, shadertoy.com:abc
        port = True
    if u.scheme not in ("http", "https") or not m or u.query or u.fragment or port:
        raise BibError("a Shadertoy url must be https://www.shadertoy.com/view/<id>, got %r"
                       % url)
    return "https://www.shadertoy.com/view/" + m.group(1)


def archive_snapshot(url, fetcher=fetch):
    """The Internet Archive's closest snapshot of `url` with status 200, as
    (YYYY-MM-DD, snapshot url), or None, from its availability API. Only
    asks whether a snapshot exists; never archives. Raises BibError if the
    API does not answer."""
    api = WAYBACK_API + urllib.parse.quote(url, safe="")
    data = _json(fetcher(api, None), api)
    closest = (data.get("archived_snapshots") or {}).get("closest") if isinstance(data, dict) else None
    if not isinstance(closest, dict) or not closest.get("available") \
            or str(closest.get("status")) != "200":
        return None
    stamp = closest.get("timestamp") or ""
    if not re.match(r"^[0-9]{8}", stamp) or not isinstance(closest.get("url"), str):
        raise BibError("unexpected response from %s: %r" % (api, closest))
    return "%s-%s-%s" % (stamp[:4], stamp[4:6], stamp[6:8]), closest["url"]


def check_manual_url(url, fetcher=fetch, prober=probe, log=None, owner_checked=False):
    """Confirm a manual entry's url exists; return it stripped (a Shadertoy
    url in its one form, shadertoy_url). A handle
    (https://hdl.handle.net/<prefix>/<suffix>) is looked up through the
    Handle System's REST API, since repositories behind handles (DSpace)
    often refuse scripts. Any other url (owner, 2026-12-13):

    1. a GET that answers 2xx is accepted;
    2. if the site answers an HTTP error status (not a network error), the
       Internet Archive's availability API is asked, and a snapshot with
       status 200 is accepted and printed. It shows only that the archive
       once received the url with status 200; the saved PDF, read by the
       owner, ties the entry to the page;
    3. otherwise the url is refused, naming both answers and the owner's
       step: the owner opens it in their own browser and saves a PDF, then
       the entry is added with `owner_checked` (--owner-checked,
       OWNER_CHECKED=1), which is printed and named in the hand-over.

    This applies to every manual kind (owner, 2026-12-13).

    One request to the site and one to the archive's API: nothing tries to
    get past a site's refusal of robots or agents. Raises BibError."""
    log = log or (lambda msg: None)
    url = (url or "").strip()
    u = urllib.parse.urlsplit(url)
    if u.scheme not in ("http", "https") or not u.hostname or re.search(r"[\s{}\\]", url):
        raise BibError("--url must be an http(s) URL of the work, got %r" % url)
    if u.hostname.lower() in HANDLE_HOSTS:
        m = HANDLE_PATH_RE.match(u.path)
        if not m or u.query or u.fragment:
            raise BibError("expected a handle, https://hdl.handle.net/<prefix>/<suffix>, got %r"
                           % url)
        api = "https://hdl.handle.net/api/handles/" + m.group(1)
        try:
            data = _json(fetcher(api, None), api)
        except NotFound:
            raise BibError("the handle %s does not exist (%s answered 404)" % (m.group(1), api))
        targets = [v.get("data", {}).get("value") for v in data.get("values") or []
                   if isinstance(v, dict) and v.get("type") == "URL"]
        if data.get("responseCode") != 1 or not targets:
            raise BibError("unexpected response from %s: the handle names no URL" % api)
        log("url: the handle %s exists and points to %s" % (m.group(1), targets[0]))
        return url
    shader = shadertoy_url(url)
    if shader is not None and shader != url:
        log("url: %s written in Shadertoy's one form, %s" % (url, shader))
        url = shader
    try:
        prober(url)
    except HttpStatus as err:
        site = str(err)
        api = WAYBACK_API + urllib.parse.quote(url, safe="")
        try:
            snap = archive_snapshot(url, fetcher)
            archive = ("no snapshot with status 200 (%s)" % api) if snap is None else None
        except BibError as aerr:
            snap, archive = None, str(aerr)
        if snap is not None:
            log("url: the site answered: %s\n"
                "url: the Internet Archive has a snapshot of it with status 200, of %s: %s\n"
                "     (this shows the archive once received the url, not that the page exists "
                "today; the saved copy ties the entry to the page)" % (site, snap[0], snap[1]))
            if owner_checked:
                log("url: --owner-checked (OWNER_CHECKED=1) was given but not needed")
            return url
    except BibError as err:
        site, archive = str(err), "not asked (a network error, not an answer from the site)"
    else:
        log("url: %s answers" % url)
        if owner_checked:
            log("url: --owner-checked (OWNER_CHECKED=1) was given but not needed")
        return url
    if owner_checked:
        log("url: neither the site nor the Internet Archive confirms it:\n"
            "    the site: %s\n    the Internet Archive: %s\n"
            "url: OWNER_CHECKED=1 (--owner-checked): accepted because the owner opened it in "
            "their own browser and saved a copy; name this entry in the hand-over" % (site, archive))
        return url
    raise BibError("cannot confirm the url %s:\n    the site: %s\n    the Internet Archive: %s\n"
                   "bibtool does not try to get past a site that refuses scripts. Tell the "
                   "owner: they open the url in their own browser and save a PDF of the page "
                   "(if not done already); then add the entry again with OWNER_CHECKED=1 "
                   "(--owner-checked), and name it in the hand-over" % (url, site, archive))


def check_accessed(value):
    """Validate --accessed (the day the owner saved or read the page,
    YYYY-MM-DD, a real date, not after today); return it. Raises
    BibError."""
    value = (value or "").strip()
    problem = accessed_problem("Accessed " + value, None)
    if problem:
        raise BibError("--accessed: " + problem)
    return value


def accessed_problem(note, year):
    """Why a manual @misc entry's note is not `Accessed YYYY-MM-DD` (a real
    date, not after today and not before `year`), or None."""
    m = ACCESSED_RE.match((note or "").strip())
    if not m:
        return "note must be `Accessed YYYY-MM-DD` (the day the owner saved the page), got %r" % note
    try:
        day = datetime.datetime.strptime(m.group(1), "%Y-%m-%d").date()
    except ValueError:
        return "note: %s is not a date" % m.group(1)
    if day > datetime.date.today():
        return "note: the access date %s is after today" % m.group(1)
    if year and re.match(r"^[0-9]{4}$", year.strip()) and day.year < int(year):
        return "note: the access date %s is before the year %s" % (m.group(1), year.strip())
    return None


def project_root():
    """Where a notessource path starts: the project root (workflow.json's
    directory), else the current directory."""
    return ROOT or os.getcwd()


def notes_problem(path):
    """Why `path` is not a notessource: a relative path, from the project
    root, of an existing file named NOTES.md; or None."""
    path = (path or "").strip()
    if not NOTES_PATH_RE.match(path) or ".." in path.split("/") or "." in path.split("/"):
        return "%s must be a path from the project root (letters, digits, . _ + - and /), got %r" \
            % (NOTES_FIELD, path)
    if path.split("/")[-1] != NOTES_NAME:
        return "%s must name a file called %s, got %r" % (NOTES_FIELD, NOTES_NAME, path)
    if not os.path.isfile(os.path.join(project_root(), *path.split("/"))):
        return "%s names no file: %s (from %s)" % (NOTES_FIELD, path, project_root())
    return None


def check_notes(path):
    """Validate --notes: the owner's NOTES.md for a Shadertoy page, as a
    path from the project root (an absolute path inside the project is
    made relative). Returns the path the entry records. Raises BibError."""
    path = (path or "").strip()
    root = os.path.realpath(project_root())
    if os.path.isabs(path):
        rel = os.path.relpath(os.path.realpath(path), root)
        if rel == ".." or rel.startswith(".." + os.sep):
            raise BibError("--notes must be inside the project (%s), got %r" % (root, path))
        path = rel.replace(os.sep, "/")
    problem = notes_problem(path)
    if problem:
        raise BibError("--notes: " + problem)
    return path


def manual_entry(entry_type, pdf, author, title, year, url, booktitle=None, school=None,
                 pages=None, accessed=None, event=None, month=None, notes=None,
                 publisher=None, editor=None, chapter=None,
                 owner_checked=False, fetcher=fetch, prober=probe, log=None):
    """An entry for a work with no record to fetch, every field given by the
    owner from the local PDF `pdf` (a basename, from check_pdf), or for a
    Shadertoy page from the owner's NOTES.md `notes` (from check_notes), or
    from a web page the hand-over names, never from memory. `entry_type` is a kind
    of MANUAL_TYPES; `url` must be confirmed (check_manual_url). A web page
    or talk is @misc with a howpublished written here, never given (its kind
    marker), and note = {Accessed <accessed>}; a web page with no `year`
    takes the access year. The PDF_FIELD field is added by add_entry; the
    NOTES_FIELD field here. Raises BibError."""
    log = log or (lambda msg: None)
    if entry_type not in MANUAL_TYPES:
        raise BibError("--manual takes one of %s (another kind needs a test and the owner's "
                       "agreement)" % ", ".join(sorted(MANUAL_TYPES)))
    bib_type, required, optional = MANUAL_TYPES[entry_type]
    misc = bib_type == "misc"
    if pdf is not None and notes is not None:
        raise BibError("give --pdf or --notes, not both")
    if notes is not None and entry_type != "webpage":
        raise BibError("--notes is only for --manual webpage (a Shadertoy page)")
    if pdf is None and notes is None:
        raise BibError("--manual needs --pdf: the local PDF the fields were read from"
                       + (" (or, for a Shadertoy page, --notes: the owner's NOTES.md)"
                          if entry_type == "webpage" else ""))
    given = {"booktitle": booktitle, "school": school, "pages": pages, "month": month,
             "event": event, "accessed": accessed, "publisher": publisher, "editor": editor,
             "chapter": chapter}
    needs = [n for n in required if n not in ("howpublished", "note")]
    if misc:
        needs.append("accessed")
    if entry_type == "talk":
        needs.append("event")
    for name in needs:
        if given[name] is None:
            raise BibError("--manual %s needs --%s" % (entry_type, name))
    for name, value in given.items():
        if value is not None and name not in needs + list(optional):
            raise BibError("--%s is not a field of a --manual %s entry" % (name, entry_type))
    for name, value in (("author", author), ("title", title), ("url", url)):
        if value is None:
            raise BibError("--manual needs --%s" % name)
    if accessed is not None:
        accessed = check_accessed(accessed)
    if year is None and entry_type == "webpage":
        year = accessed[:4]
        log("year: none given (the page shows none), so the access year %s is written; whether "
            "the page is fit to cite as a primary source is the owner's decision: name this "
            "entry in the hand-over" % year)
    if year is None:
        raise BibError("--manual needs --year")
    author = check_author(author)
    title = _check_owner_field("--title", title, "'Cache-Oblivious Algorithms'")
    year = (year or "").strip()
    if not re.match(r"^[0-9]{4}$", year):
        raise BibError("--year must be four digits, got %r" % year)
    if accessed is not None:
        problem = accessed_problem("Accessed " + accessed, year)
        if problem:
            raise BibError("--accessed: " + problem)
    fields = [("author", author), ("title", title)]
    if notes is not None:
        fields.append((NOTES_FIELD, notes))
    for name in ("booktitle", "school"):
        if given[name] is not None:
            fields.append((name, _check_owner_field("--" + name, given[name], "'...'")))
    if editor is not None:
        fields.append(("editor", _check_owner_field("--editor", editor,
                                                    "'Testeditor, Ann and Other, Bob'")))
    if publisher is not None:
        fields.append(("publisher", _check_owner_field("--publisher", publisher,
                                                       "'Addison-Wesley'")))
    if entry_type == "webpage":
        fields.append(("howpublished", WEBPAGE_MARKER))
    elif entry_type == "talk":
        fields.append(("howpublished", TALK_MARKER
                       + _check_owner_field("--event", event, "'NVSCENE 08'")))
    fields.append(("year", year))
    if month is not None:
        month = month.strip().lower()
        if month not in MONTH_MACROS:
            raise BibError("--month must be one of BibTeX's month macros (%s), got %r"
                           % (", ".join(MONTH_MACROS), month))
        fields.append(("month", month))
    if chapter is not None:
        chapter = chapter.strip()
        if not re.match(r"^[0-9A-Za-z]+$", chapter):
            raise BibError("--chapter must be the chapter's number or letter as the book "
                           "gives it (1, A), got %r" % chapter)
        fields.append(("chapter", chapter))
    if pages is not None:
        pages = pages.strip()
        if not re.match(r"^[0-9]+(--[0-9]+)?$", pages):
            raise BibError("--pages must be N or N--M, got %r" % pages)
        fields.append(("pages", pages))
    if notes is not None and shadertoy_url(url) is None:  # before any request
        raise BibError("--notes is only for a Shadertoy page "
                       "(https://www.shadertoy.com/view/<id>); give --pdf for any other page")
    url = check_manual_url(url, fetcher, prober, log, owner_checked)
    fields.append(("url", url))
    if misc:
        fields.append(("note", "Accessed " + accessed))
    source = ("the owner's notes %s" % notes) if notes is not None else ("the PDF %s" % pdf)
    log("manual @%s entry (--manual %s): no record is fetched; every field below was given "
        "with --%s, read from %s or a page the hand-over names%s. Check each against its source:"
        % (bib_type, entry_type,
           "/--".join(n for n, _ in fields if n not in ("howpublished", "note", NOTES_FIELD)),
           source, " (howpublished is written by bibtool; note is --accessed)" if misc else ""))
    for n, v in fields:
        log("    %s = %s" % (n, v if n == "month" else "{%s}" % v))
    return Entry(bib_type, "new", [(n, v if n == "month" else "{%s}" % v) for n, v in fields])


def manual_kind(entry):
    """The --manual kind of a manual entry, or None if its type and
    howpublished match none."""
    t = entry.entry_type.lower()
    if t != "misc":
        return t if t in MANUAL_TYPES else None
    how = entry.value("howpublished")
    if how == WEBPAGE_MARKER:
        return "webpage"
    if how and how.startswith(TALK_MARKER) and how[len(TALK_MARKER):].strip():
        return "talk"
    return None


def is_manual(entry):
    """A manual entry: backed by a PDF or the owner's notes, with no doi or
    arXiv eprint and not from PMLR (whose page can be re-fetched)."""
    return bool((entry.value(PDF_FIELD) is not None or entry.value(NOTES_FIELD) is not None)
                and not entry.value("doi") and not entry.value("eprint")
                and not is_pmlr_url(entry.value("url")))


def insert_sorted(bib, entry):
    """Insert `entry` before the first entry with a larger key."""
    for i, e in enumerate(bib.entries):
        if entry.key < e.key:
            bib.entries.insert(i, entry)
            return
    bib.entries.append(entry)


def _prepare(rest, entry, title=None, log=None, convert=True, author=None, pdf=None):
    """Shared by add and refresh: refuse a duplicate of an entry in `rest`,
    convert markup and case, apply --title and --author, and record `pdf`
    (the basename given with --pdf) in the PDF_FIELD field. Returns the
    conversions made. Raises BibError."""
    doi, arx, url = entry_doi(entry), entry_arxiv(entry), entry_url(entry)
    for e in rest:
        hint = " (to re-fetch it: make -C tex bib-refresh KEY=%s)" % e.key
        if doi and entry_doi(e) == doi:
            raise BibError("DOI %s is already in the bibliography as %s%s" % (doi, e.key, hint))
        if arx and entry_arxiv(e) == arx:
            raise BibError("arXiv %s is already in the bibliography as %s%s" % (arx, e.key, hint))
        if url and entry_url(e) == url:
            raise BibError("url %s is already in the bibliography as %s"
                           % (entry.value("url").strip(), e.key))
    if not (entry.value("doi") or entry.value("eprint") or entry.value("url")):
        raise BibError("the fetched entry has no doi, eprint or url")
    changes = convert_entry(entry) if convert else []
    apply_corrections(entry, log)
    leftover = markup_problems(entry) + [m for m in [month_problem(entry)] if m]
    if leftover:
        raise BibError("the fetched entry has markup this tool does not convert; ask before "
                       "editing it by hand:\n  " + "\n  ".join(leftover))
    if log:
        for name, old, new in changes:
            log("converted %s:\n    fetched: %s\n    written: %s" % (name, old, new))
    if title is not None:
        apply_title(entry, title, log, pdf)
    if author is not None:
        apply_author(entry, author, pdf, log)
    if pdf is not None:
        _set_field(entry, PDF_FIELD, pdf)
        if log:
            log("%s: %s (the local PDF that backs the overrides above)" % (PDF_FIELD, pdf))
    return changes


def _require_clean(bib, grandfathered):
    problems = check_bib(bib, grandfathered)
    if problems:
        raise BibError("the bibliography fails `check`; fix it first:\n  " + "\n  ".join(problems))


def _commit_checked(bib, entries, grandfathered, what):
    """Replace bib's entries by `entries` only if the file they make passes
    `check` (written and read back, as the next `check` will read it), so
    `add` and `refresh` never write what `check` rejects. The file passed
    `check` before (_require_clean), so any problem is the change's. Raises
    BibError and leaves `bib` unchanged."""
    text = BibFile(bib.header, entries, bib.stray).text()
    problems = check_bib(parse(text), grandfathered)
    if problems:
        raise BibError("%s would fail `check`, so nothing is written:\n  %s"
                       % (what, "\n  ".join(problems)))
    bib.entries = entries


def add_entry(bib, entry, surname=None, grandfathered=frozenset(), log=None, convert=True,
              title=None, author=None, pdf=None):
    """Convert, key, de-duplicate and insert a fetched entry into `bib`.
    Returns the key. Raises BibError (and leaves `bib` unchanged), also
    when the file with the entry inserted would fail `check`.
    `convert=False` skips the HTML conversions, for entries that
    `fetch_url` built from plain text (already LaTeX-escaped). `title` is
    --title (see apply_title); `author` is --author for a DOI entry and
    `pdf` the basename of --pdf (see apply_author, check_pdf)."""
    _require_clean(bib, grandfathered)
    _prepare(bib.entries, entry, title, log, convert, author, pdf)
    entry.key = unique_key(derive_key(entry, surname), set(e.key for e in bib.entries))
    trial = BibFile(bib.header, list(bib.entries), bib.stray)
    insert_sorted(trial, entry)
    _commit_checked(bib, trial.entries, grandfathered, "the new entry %s" % entry.key)
    return entry.key


def citing_files(tex_dir, key):
    """The .tex, .sty and .cls files under `tex_dir` that mention `key` as
    a whole word (a citation, or anything else that would break)."""
    pat = re.compile(r"(?<![A-Za-z0-9])%s(?![A-Za-z0-9])" % re.escape(key))
    out = []
    for root, dirs, files in os.walk(tex_dir):
        dirs[:] = sorted(d for d in dirs if not d.startswith("."))
        for f in sorted(files):
            if f.endswith((".tex", ".sty", ".cls")):
                path = os.path.join(root, f)
                with open(path, encoding="utf-8", errors="replace") as fh:
                    if pat.search(fh.read()):
                        out.append(path)
    return out


def refresh_entry(bib, key, fetcher=fetch, surname=None, title=None, grandfathered=frozenset(),
                  log=None, rekey=False, citing=lambda key: [], author=None, pdf=None):
    """Re-fetch the entry `key` from the source it names (its doi, else its
    arXiv eprint) and replace it in place, with today's conversions. Returns
    the (possibly new) key. Raises BibError and leaves `bib` unchanged.

    The key is derived again, keeping the old key's surname choice (or
    `surname`); a grandfathered key is kept. A key change is refused unless
    `rekey`, and `citing(key)` names the files that mention the old key.
    When the fetched title is a cut-short form of the current one (its
    words are a leading part of the current title's), the current title is
    kept: it came from an earlier fetch or an owner's --title.

    An entry with a PDF_FIELD field has an author or title read from a
    local PDF: it is refreshed only with `pdf` given again, and refused if
    its current author or title would change without `author` or `title`
    given again (the override would be lost)."""
    log = log or (lambda msg: None)
    _require_clean(bib, grandfathered)
    old = [e for e in bib.entries if e.key == key]
    if not old:
        raise BibError("no entry with key %s" % key)
    old = old[0]
    doi, arx = entry_doi(old), entry_arxiv(old)
    if is_manual(old):
        raise BibError("%s is a manual entry (no doi, eprint or PMLR page; its fields were read "
                       "from the PDF %s): there is nothing to re-fetch. Ask the owner before "
                       "changing it" % (key, old.value(PDF_FIELD)))
    if doi:
        log("re-fetching %s from DOI %s" % (key, doi))
        new = fetch_doi(doi, fetcher, log)
        source = "doi"
    elif arx:
        log("re-fetching %s from arXiv %s" % (key, arx))
        new = fetch_arxiv(arx, fetcher, log)
        source = "arxiv"
    elif is_pmlr_url(old.value("url")):
        log("re-fetching %s from PMLR %s" % (key, old.value("url")))
        new = fetch_pmlr(old.value("url"), fetcher, log)
        source = "pmlr"
    elif old.value("howpublished") == "\\url{%s}" % old.value("url"):
        if title is not None or author is not None or pdf is not None:
            raise BibError("%s is a software entry: refresh only drops its howpublished field, "
                           "so --title, --author and --pdf do not apply" % key)
        new = Entry(old.entry_type, key,
                    [(n, v) for n, v in old.fields if n.lower() != "howpublished"])
        _log_diff(old, new, log)
        _commit_checked(bib, [new if e is old else e for e in bib.entries], grandfathered,
                        "the refreshed entry %s" % key)
        return key
    else:
        raise BibError("%s has no doi, arXiv eprint or PMLR page; refresh re-fetches only those "
                       "(a software entry pins a commit: add a new one only if the owner asks)"
                       % key)
    marker = old.value(PDF_FIELD)
    if marker and pdf is None:
        raise BibError("%s has an author or title read from the PDF %s (%s field): refresh it "
                       "only with --pdf (PDF=) and the same --author / --title given again, read "
                       "from that PDF" % (key, marker, PDF_FIELD))
    check_overrides(source, author, title, pdf)
    rest = [e for e in bib.entries if e is not old]
    _prepare(rest, new, title, log, author=author, pdf=pdf)
    if title is None:
        cur, got = old.value("title") or "", new.value("title") or ""
        cw, gw = title_words(cur), title_words(got)
        if len(gw) < len(cw) and cw[:len(gw)] == gw:
            log("the fetched title is a cut-short form of the current one; keeping the current "
                "title:\n    fetched: %s\n    kept:    %s" % (got, cur))
            new.fields = [(n, old.get("title") if n.lower() == "title" else v)
                          for n, v in new.fields]
    if marker:
        for name, given in (("author", author), ("title", title)):
            if given is None and old.get(name) is not None and old.get(name) != new.get(name):
                raise BibError("refresh would lose %s's %s, read from the PDF %s:\n"
                               "    current: %s\n    fetched: %s\npass --%s again (from the "
                               "PDF) to keep it" % (key, name, marker, old.value(name),
                                                   new.value(name) or "(none)", name))
    if old.key in grandfathered:
        new.key = old.key
    else:
        if surname is None:
            cands = key_parts(new)[0]
            used = [c for c in cands if old.key.startswith(c)]
            surname = max(used, key=len) if used else None
        new.key = unique_key(derive_key(new, surname), set(e.key for e in rest))
    if new.key != old.key:
        files = citing(old.key)
        where = ("; mentioned in: " + ", ".join(files)) if files else "; no file mentions it"
        if not rekey:
            raise BibError("refresh would change the key %s to %s%s. A key never changes once a "
                           "document cites it: rerun with --rekey (REKEY=1) only if no document "
                           "cites it, and update every citation in the same change"
                           % (old.key, new.key, where))
        log("key changed: %s -> %s%s" % (old.key, new.key, where))
    _log_diff(old, new, log)
    trial = BibFile(bib.header, list(rest), bib.stray)
    insert_sorted(trial, new)
    _commit_checked(bib, trial.entries, grandfathered, "the refreshed entry %s" % new.key)
    return new.key


def _log_diff(old, new, log):
    """Log each field that differs between the old and the new entry."""
    names = []
    for n, _ in old.fields + new.fields:
        if n.lower() not in [m.lower() for m in names]:
            names.append(n)
    diffs = []
    for n in names:
        a, b = old.get(n), new.get(n)
        if a != b:
            diffs.append("changed %s:\n    was: %s\n    now: %s" % (n, a, b))
    if old.entry_type.lower() != new.entry_type.lower():
        diffs.insert(0, "changed type: @%s -> @%s" % (old.entry_type, new.entry_type))
    for d in diffs or ["no field changed"]:
        log(d)


def read_bib(path):
    if not path:
        raise BibError("no --bib given, and no %s above %s names one" % (CONFIG_NAME, HERE))
    if not os.path.exists(path):
        return BibFile("", [], [])
    with open(path, encoding="utf-8") as f:
        return parse(f.read())


def write_bib(path, bib):
    tmp = path + ".tmp"
    with open(tmp, "w", encoding="utf-8") as f:
        f.write(bib.text())
    os.replace(tmp, path)


def _log(msg):
    print(msg, file=sys.stderr)


def cmd_add(args):
    if args.manual is not None:
        return cmd_add_manual(args)
    for opt in ("year", "booktitle", "school", "pages", "accessed", "event", "month", "notes",
                "publisher", "editor", "chapter"):
        if getattr(args, opt) is not None:
            raise BibError("--%s is only for --manual" % opt)
    if args.owner_checked:
        raise BibError("--owner-checked is only for --manual (its url check)")
    if [bool(args.doi), bool(args.arxiv), bool(args.url)].count(True) != 1:
        raise BibError("give exactly one of --doi, --arxiv, --url and --manual")
    pmlr = bool(args.url) and is_pmlr_url(args.url)
    source = "doi" if args.doi else "arxiv" if args.arxiv else "pmlr" if pmlr else "url"
    for opt in ("tag", "cargo_toml"):
        if getattr(args, opt) is not None and source != "url":
            raise BibError("--%s is only for a software --url" % opt.replace("_", "-"))
    check_overrides(source, args.author, args.title, args.pdf)
    pdf = check_pdf(args.pdf) if args.pdf is not None else None
    bib = read_bib(args.bib)
    grandfathered = load_grandfathered(args.bib)
    if args.doi:
        entry = fetch_doi(args.doi, log=_log)
    elif args.arxiv:
        entry = fetch_arxiv(args.arxiv, log=_log)
    elif pmlr:
        entry = fetch_pmlr(args.url, log=_log)
    else:
        entry = fetch_url(args.url, bib, log=_log, author=args.author, tag=args.tag,
                          cargo_toml=args.cargo_toml)
    software = source == "url"
    key = add_entry(bib, entry, args.surname or None, grandfathered, log=_log,
                    convert=not software, title=args.title,
                    author=None if software else args.author, pdf=pdf)
    write_bib(args.bib, bib)
    print(key)
    return 0


def cmd_add_manual(args):
    for opt in ("tag", "cargo_toml"):
        if getattr(args, opt) is not None:
            raise BibError("--%s is only for a software --url" % opt.replace("_", "-"))
    if args.doi or args.arxiv:
        raise BibError("--manual is for works with no DOI or arXiv id: give --url (the work's "
                       "landing page, handle or the authors' copy) instead")
    if args.url and is_pmlr_url(args.url):
        raise BibError("a PMLR page is fetched: use --url without --manual")
    pdf = check_pdf(args.pdf) if args.pdf is not None else None
    notes = check_notes(args.notes) if args.notes is not None else None
    bib = read_bib(args.bib)
    grandfathered = load_grandfathered(args.bib)
    _require_clean(bib, grandfathered)
    entry = manual_entry(args.manual, pdf, args.author, args.title, args.year, args.url,
                         booktitle=args.booktitle, school=args.school, pages=args.pages,
                         accessed=args.accessed, event=args.event, month=args.month,
                         notes=notes, publisher=args.publisher, editor=args.editor,
                         chapter=args.chapter, owner_checked=args.owner_checked, log=_log)
    key = add_entry(bib, entry, args.surname or None, grandfathered, log=_log, pdf=pdf)
    write_bib(args.bib, bib)
    print(key)
    return 0


def cmd_refresh(args):
    bib = read_bib(args.bib)
    tex_dir = os.path.dirname(os.path.dirname(os.path.abspath(args.bib)))
    pdf = check_pdf(args.pdf) if args.pdf is not None else None
    key = refresh_entry(bib, args.key, surname=args.surname or None, title=args.title,
                        author=args.author, pdf=pdf,
                        grandfathered=load_grandfathered(args.bib), log=_log, rekey=args.rekey,
                        citing=lambda k: [os.path.relpath(f) for f in citing_files(tex_dir, k)])
    write_bib(args.bib, bib)
    print(key)
    return 0


def cmd_check(args):
    bib = read_bib(args.bib)
    problems = check_bib(bib, load_grandfathered(args.bib))
    rel = os.path.relpath(args.bib)
    if rel.startswith(".."):
        rel = args.bib
    if problems:
        for p in problems:
            print("FAIL %s %s" % (rel, p), file=sys.stderr)
        return 1
    print("ok   %s (%d entries)" % (rel, len(bib.entries)))
    return 0


BIB_HELP = "the .bib file (default: workflow.json's bib)"


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = ap.add_subparsers(dest="cmd")
    a = sub.add_parser("add", help="fetch an entry by DOI, arXiv id, repository or PMLR URL "
                       "(or build a --manual one from a PDF) and insert it")
    a.add_argument("--doi")
    a.add_argument("--arxiv")
    a.add_argument("--url", help="a software repository, https://github.com/<owner>/<repo> or "
                   "https://<host>/<group>/.../<project> on a GitLab host in GITLAB_HOSTS; a "
                   "PMLR paper page, https://proceedings.mlr.press/v<N>/<id>.html; with "
                   "--manual, the work's url (not fetched, only checked to exist)")
    a.add_argument("--tag", help="with a software --url: pin the commit of this release tag "
                   "(the version Cargo.lock names, found in the repository's tag list) instead "
                   "of the default branch's head; the note names it")
    a.add_argument("--cargo-toml", metavar="PATH", help="with a software --url: the crate's "
                   "Cargo.toml, a path in the repository (default: Cargo.toml at its root), "
                   "whose authors are used when there is no CITATION.cff")
    a.add_argument("--manual", metavar="KIND", help="a work with no record to fetch: %s, every "
                   "field given from the --pdf or --notes (see manual_entry)"
                   % " | ".join(sorted(MANUAL_TYPES)))
    a.add_argument("--year", help="with --manual (optional for webpage: the access year)")
    a.add_argument("--accessed", metavar="YYYY-MM-DD", help="with --manual webpage or talk: the "
                   "day the owner saved or read the page, written as note = {Accessed ...}")
    a.add_argument("--event", help="with --manual talk: the event, written as howpublished = "
                   "{%s<event>}" % TALK_MARKER)
    a.add_argument("--month", help="with --manual talk: a BibTeX month macro (jan ... dec)")
    a.add_argument("--notes", help="with --manual webpage on www.shadertoy.com, instead of "
                   "--pdf: the owner's NOTES.md for the shader, a path from the project root")
    a.add_argument("--owner-checked", action="store_true", help="with --manual: accept a url "
                   "that neither the site nor the Internet Archive confirms, after the owner "
                   "opened it in their browser and saved a copy (printed; name it in the hand-over)")
    a.add_argument("--booktitle", help="with --manual inproceedings or incollection (the book)")
    a.add_argument("--pages", help="with --manual inproceedings or incollection (N or N--M)")
    a.add_argument("--publisher", help="with --manual incollection: the book's publisher")
    a.add_argument("--editor", help="with --manual incollection: the book's editors, a BibTeX "
                   "name list, as the book names them")
    a.add_argument("--chapter", help="with --manual incollection: the chapter's number")
    a.add_argument("--school", help="with --manual phdthesis or mastersthesis")
    a.add_argument("--surname", help="override the key's surname part (see the module docstring)")
    a.add_argument("--author", help="with --url and no usable CITATION.cff: the BibTeX author "
                   "field, given by the owner, instead of Cargo.toml's authors or the forge "
                   "owner's name; with "
                   "--doi and --pdf: the authors as the PDF lists them (see apply_author)")
    a.add_argument("--title", help="with --doi or --arxiv: the title, given by the owner from "
                   "the paper, when the fetched one is cut short or wrongly cased; any title "
                   "read from the PDF with --pdf (see apply_title)")
    a.add_argument("--pdf", help="with --doi, --arxiv or a PMLR --url: a local PDF of the paper "
                   "that the --author or --title was read from; with --manual, the PDF the "
                   "fields were read from. Its basename is recorded in the entry")
    a.add_argument("--bib", default=DEFAULT_BIB, help=BIB_HELP)
    r = sub.add_parser("refresh", help="re-fetch an entry in place from its doi, arXiv eprint "
                       "or PMLR page")
    r.add_argument("key")
    r.add_argument("--surname", help="as for add (default: the old key's surname part)")
    r.add_argument("--title", help="as for add")
    r.add_argument("--author", help="as for add (DOI entries, with --pdf)")
    r.add_argument("--pdf", help="as for add; required for an entry with a %s field" % PDF_FIELD)
    r.add_argument("--rekey", action="store_true",
                   help="allow the key to change (only if no document cites it)")
    r.add_argument("--bib", default=DEFAULT_BIB, help=BIB_HELP)
    c = sub.add_parser("check", help="check the bibliography")
    c.add_argument("--bib", default=DEFAULT_BIB, help=BIB_HELP)
    args = ap.parse_args(argv)
    try:
        if CONFIG_ERROR:
            raise BibError(CONFIG_ERROR)
        if args.cmd == "add":
            return cmd_add(args)
        if args.cmd == "refresh":
            return cmd_refresh(args)
        if args.cmd == "check":
            return cmd_check(args)
        ap.print_help()
        return 2
    except BibError as err:
        print("error: %s" % err, file=sys.stderr)
        return 1


# ---------------------------------------------------------------------------
# configuration (module docstring, "Configuration")

BIBTOOL_KEYS = ("user_agent", "gitlab_hosts", "corrections", "bst")
HOST_RE = re.compile(r"^[a-z0-9]([a-z0-9-]*[a-z0-9])?(\.[a-z0-9]([a-z0-9-]*[a-z0-9])?)+$")


def find_root(start):
    """The nearest directory at or above `start` holding workflow.json, or
    None."""
    d = os.path.abspath(start)
    while True:
        if os.path.isfile(os.path.join(d, CONFIG_NAME)):
            return d
        parent = os.path.dirname(d)
        if parent == d:
            return None
        d = parent


def _relative(root, value, what):
    """A path from workflow.json, which must stay inside the project."""
    if (not isinstance(value, str) or not value or os.path.isabs(value)
            or os.path.normpath(value).startswith("..")):
        raise BibError("%s: %s must be a relative path inside the project, got %r"
                       % (CONFIG_NAME, what, value))
    return os.path.join(root, value)


def read_config(root):
    """The settings bibtool reads from root/workflow.json, as a dict with
    the keys bib, user_agent, gitlab_hosts and corrections. Raises
    BibError for a malformed setting."""
    path = os.path.join(root, CONFIG_NAME)
    try:
        with open(path, encoding="utf-8") as f:
            config = json.load(f)
    except (OSError, ValueError) as err:
        raise BibError("cannot read %s: %s" % (path, err))
    if not isinstance(config, dict):
        raise BibError("%s must hold an object" % path)
    out = {"bib": None, "user_agent": DEFAULT_USER_AGENT, "gitlab_hosts": (),
           "corrections": None}
    if "bib" in config:
        out["bib"] = _relative(root, config["bib"], "bib")
    section = config.get("bibtool", {})
    if not isinstance(section, dict):
        raise BibError("%s: bibtool must be an object" % CONFIG_NAME)
    for k in section:
        if k not in BIBTOOL_KEYS:
            raise BibError("%s: unknown bibtool setting %r (settings: %s)"
                           % (CONFIG_NAME, k, ", ".join(BIBTOOL_KEYS)))
    ua = section.get("user_agent", DEFAULT_USER_AGENT)
    if not isinstance(ua, str) or not ua.strip() or "\n" in ua or "\r" in ua:
        raise BibError("%s: bibtool.user_agent must be one non-empty line" % CONFIG_NAME)
    out["user_agent"] = ua
    hosts = section.get("gitlab_hosts", [])
    if not isinstance(hosts, list) or not all(isinstance(h, str) and HOST_RE.match(h)
                                              for h in hosts):
        raise BibError("%s: bibtool.gitlab_hosts must be a list of lower-case host names"
                       % CONFIG_NAME)
    out["gitlab_hosts"] = tuple(h for i, h in enumerate(hosts)
                                if h not in BASE_GITLAB_HOSTS and h not in hosts[:i])
    if "corrections" in section:
        out["corrections"] = _relative(root, section["corrections"], "bibtool.corrections")
    if not isinstance(section.get("bst", False), bool):
        raise BibError("%s: bibtool.bst must be true or false" % CONFIG_NAME)
    return out


def configure(settings=None, root=None):
    """Set the module's settings: from `settings` (read_config's form; keys
    left out keep their defaults), else from the workflow.json above this
    file. Without one, the defaults hold."""
    global ROOT, DEFAULT_BIB, USER_AGENT, GITLAB_HOSTS, CORRECTIONS_PATH, CONFIG_ERROR
    CONFIG_ERROR = None
    if settings is None:
        root = find_root(HERE)
        settings = {}
        if root is not None:
            try:
                settings = read_config(root)
            except BibError as err:
                CONFIG_ERROR = str(err)
    ROOT = root
    DEFAULT_BIB = settings.get("bib")
    USER_AGENT = settings.get("user_agent", DEFAULT_USER_AGENT)
    GITLAB_HOSTS = BASE_GITLAB_HOSTS + tuple(settings.get("gitlab_hosts", ()))
    CORRECTIONS_PATH = settings.get("corrections")


configure()


if __name__ == "__main__":
    sys.exit(main())
