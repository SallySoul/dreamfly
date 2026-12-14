# Managed by sally_workflow (https://github.com/SallySoul/sally_workflow): do not edit it here; change it there and run tools/workflow/sync.py.
# tex/Makefile: build and check LaTeX shards and documents.
#
# Run from the repo root as `make -C tex <target>`, or from tex/.
# Must stay compatible with GNU Make 3.81 (the macOS system make): no
# .ONESHELL, $(file ...), grouped targets (&:) or .RECIPEPREFIX.
#
# Targets:
#   check                          check the bibliography, every shard file and document (the CI gate)
#   check STRICT=1                 the same, but overfull boxes fail (before submission)
#   check-shard SHARD=<topic>/<f>  check one shard file, e.g. example/long
#   check-doc DOC=<document>       build and check one document, e.g. example-acm
#   bib-add DOI=<doi> | ARXIV=<id> | URL=<repo>
#                                  fetch an entry into bib/dreamfly.bib and print its key;
#                                  URL= is a GitHub repository or one on a GitLab host
#                                  bibtool allows (its own and workflow.json's
#                                  bibtool.gitlab_hosts; a software entry pinned to a
#                                  commit); TAG=<tag> (URL= only) pins the commit of that
#                                  release tag (the version Cargo.lock names) instead of
#                                  the default branch's head; CARGO_TOML=<path> (URL=
#                                  only) names the crate's Cargo.toml in the repository
#                                  (default: Cargo.toml at its root), whose authors are
#                                  used when there is no CITATION.cff;
#                                  SURNAME=<s> overrides the key's surname part;
#                                  AUTHOR='<Last, First and ...>' (URL= only) replaces
#                                  Cargo.toml's authors or the forge owner's name when the
#                                  repository has no usable CITATION.cff (the owner
#                                  gives it, never memory);
#                                  TITLE='<title>' (DOI=/ARXIV= only) fixes a cut-short or
#                                  wrongly cased fetched title (the owner, from the paper);
#                                  PDF=<path/to/paper.pdf> (DOI=/ARXIV=) backs an AUTHOR=
#                                  (DOI=) or a TITLE= with other words: both read from that
#                                  PDF, never memory; Make expands $, so write $$ for TeX
#                                  maths in TITLE= (or run tools/bibtool/bibtool.py directly),
#                                  and brace it, {$$...$$}, or the style lowercases it
#   bib-add MANUAL=<kind> PDF=<pdf> AUTHOR= TITLE= YEAR= URL= ...
#                                  an entry with no record to fetch, from the owner's PDF:
#                                  inproceedings (BOOKTITLE= [PAGES=]), phdthesis or
#                                  mastersthesis (SCHOOL=), webpage (ACCESSED=YYYY-MM-DD;
#                                  YEAR= optional: the access year; NOTES=<NOTES.md> instead
#                                  of PDF= for a Shadertoy page), talk (EVENT= ACCESSED=
#                                  [MONTH=aug]), incollection, a book chapter online with no
#                                  DOI (BOOKTITLE= PUBLISHER= [EDITORS=] [CHAPTER=]
#                                  [PAGES=]; EDITORS=, since Make reads the environment's
#                                  EDITOR); OWNER_CHECKED=1 (any kind) after the owner
#                                  opened a URL= that neither the site nor the Internet
#                                  Archive confirms; any non-empty value, even 0, means yes
#   bib-refresh KEY=<key>          re-fetch an entry in place from its doi or arXiv eprint
#                                  [TITLE=, SURNAME= as above; REKEY=1 lets the key change;
#                                  an entry with a pdfsource field needs PDF= and its
#                                  AUTHOR= / TITLE= again]
#   bib-check                      check bib/dreamfly.bib (sources, keys, order, duplicates)
#   all-shards                     one reading PDF of every long, short and references
#                                  shard (templates left out), in build/tex/all-shards/
#   arxiv-smoke                    flatten example-acm as for arXiv and compile it with plain pdflatex
#   arxiv-smoke/<document>         the same for any document
#   selftest                       check that known-bad fixtures in selftest/ fail
#   clean                          remove build/tex/ (nothing else)
#
# Run `make -j check` (or `make -j check selftest arxiv-smoke`) to check in
# parallel; each shard and document has its own output directory, and
# selftest keeps its fixtures' builds apart (see the selftest section).

# The TeX Live release we build against. Moving to a new year: change this
# line (in sally_workflow), then run `make check`.
TEXLIVE_YEAR := 2025

# Output lives at the repo root, outside tex/ and outside Cargo's target/.
# BUILD, SHARD_DIR and DOC_DIR are overridden only by `selftest`, to run the
# same checks on the fixtures in selftest/.
BUILD := ../build/tex
SHARD_DIR := shards
DOC_DIR := docs

# Set STRICT=1 to make overfull boxes fail document checks.
STRICT :=
# Overfull boxes up to this many points are not reported.
OVERFULL_LIMIT := 1

# Keep TeX from wrapping log lines at 79 characters, so file paths and
# warnings stay on one line for grep and overfull.awk. (kpathsea reads
# texmf.cnf variables from the environment.)
export max_print_line := 10000

LATEXMK := latexmk
CHKTEX  := chktex
LATEXPAND := latexpand
PDFLATEX  := pdflatex

# The bibliography helper: Python 3.9+, standard library only, so the
# system python3 is enough (tools/bibtool/bibtool.py). BIB is overridden
# by `selftest`, and by a trial on a scratch copy (BIB=<absolute path>; a
# relative path is read from tex/; tex/AGENTS.md, "Trying an entry").
PYTHON  := python3
BIBTOOL := $(PYTHON) ../tools/bibtool/bibtool.py
BIB     := bib/dreamfly.bib

# Every shard file: shards/<topic>/<file>.tex -> <topic>/<file>.
SHARDS := $(patsubst $(SHARD_DIR)/%.tex,%,$(wildcard $(SHARD_DIR)/*/*.tex))
SHARD_CHECKS := $(addprefix check-shard/,$(SHARDS))

# Every document: docs/<document>/main.tex -> <document>.
DOCS := $(patsubst $(DOC_DIR)/%/main.tex,%,$(wildcard $(DOC_DIR)/*/main.tex))
DOC_CHECKS := $(addprefix check-doc/,$(DOCS))

# Year of the TeX Live that provides pdflatex, e.g. "2025"; empty if none.
TEXLIVE_SED := s/.*(TeX Live \([0-9][0-9]*\).*/\1/p
TEXLIVE_FOUND := $(shell pdflatex --version 2>/dev/null | sed -n '$(TEXLIVE_SED)' | head -n 1)

.PHONY: check check-shard check-doc all-shards arxiv-smoke bib-add bib-refresh bib-check selftest clean texlive-version
# The check-shard/<topic>/<file>, check-doc/<document> and
# arxiv-smoke/<document> targets are not
# .PHONY on purpose: Make skips implicit (pattern) rules for phony targets.
# No such files exist.

check: bib-check $(SHARD_CHECKS) $(DOC_CHECKS)
	@echo "tex: all checks passed ($(words $(SHARDS)) shard files, $(words $(DOCS)) documents)"

# Fetch one entry from its source (never from memory) and insert it sorted.
# The tool prints the new key, and every field it converted from source
# markup (HTML) to LaTeX; for URL=, the pinned commit (of TAG=, if given)
# and which source it used for the authors (CITATION.cff, Cargo.toml or the
# forge's metadata). If the fetch fails, record it and move on.
# PDF= names a local copy of the paper that an AUTHOR= (DOI=) or a TITLE= with
# other words than the fetched title was read from; its basename is recorded
# in the entry's pdfsource field. URL= is a code repository or a PMLR paper
# page. MANUAL=<kind> builds an entry with no record to fetch from the
# PDF= (and a page the PR names), or for a Shadertoy page from NOTES=, the
# owner's NOTES.md (a path from the project root); URL= is then the work's
# url, only checked to exist: by the site, else by the Internet Archive's
# availability API, else refused until the owner has opened it in their
# browser and saved a PDF (then OWNER_CHECKED=1, printed; name it in the
# hand-over). Any non-empty OWNER_CHECKED= means yes, even OWNER_CHECKED=0.
bib-add:
	@if [ "$(words $(if $(DOI),x) $(if $(ARXIV),x) $(if $(URL),x))" != 1 ]; then \
	  echo "usage: make bib-add DOI=<doi> | ARXIV=<id> | URL=<repository or PMLR page> [TAG=<tag>] [CARGO_TOML=<path>] [AUTHOR=<bibtex authors>] [TITLE=<title>] [PDF=<paper.pdf>] [SURNAME=<surname>]" >&2; \
	  echo "       make bib-add MANUAL=inproceedings|phdthesis|mastersthesis PDF=<paper.pdf> AUTHOR=... TITLE=... YEAR=... URL=<url> BOOKTITLE=... [PAGES=N--M] | SCHOOL=... [OWNER_CHECKED=1]" >&2; \
	  echo "       make bib-add MANUAL=webpage PDF=<saved page.pdf> | NOTES=<path/to/NOTES.md> AUTHOR=... TITLE=... [YEAR=...] ACCESSED=YYYY-MM-DD URL=<url> [OWNER_CHECKED=1]" >&2; \
	  echo "       make bib-add MANUAL=talk PDF=<slides.pdf> AUTHOR=... TITLE=... EVENT=... YEAR=... [MONTH=aug] ACCESSED=YYYY-MM-DD URL=<url> [OWNER_CHECKED=1]" >&2; \
	  echo "       make bib-add MANUAL=incollection PDF=<saved chapter.pdf> AUTHOR=... TITLE=... BOOKTITLE=... PUBLISHER=... YEAR=... URL=<url> [EDITORS=...] [CHAPTER=N] [PAGES=N--M] [OWNER_CHECKED=1]" >&2; \
	  exit 1; \
	fi
	@$(BIBTOOL) add --bib '$(BIB)' $(if $(MANUAL),--manual '$(MANUAL)') $(if $(DOI),--doi '$(DOI)') $(if $(ARXIV),--arxiv '$(ARXIV)') $(if $(URL),--url '$(URL)') $(if $(TAG),--tag '$(TAG)') $(if $(CARGO_TOML),--cargo-toml '$(CARGO_TOML)') $(if $(AUTHOR),--author '$(subst ','\'',$(AUTHOR))') $(if $(TITLE),--title '$(subst ','\'',$(TITLE))') $(if $(PDF),--pdf '$(subst ','\'',$(PDF))') $(if $(YEAR),--year '$(YEAR)') $(if $(BOOKTITLE),--booktitle '$(subst ','\'',$(BOOKTITLE))') $(if $(PAGES),--pages '$(PAGES)') $(if $(PUBLISHER),--publisher '$(subst ','\'',$(PUBLISHER))') $(if $(EDITORS),--editor '$(subst ','\'',$(EDITORS))') $(if $(CHAPTER),--chapter '$(CHAPTER)') $(if $(SCHOOL),--school '$(subst ','\'',$(SCHOOL))') $(if $(ACCESSED),--accessed '$(ACCESSED)') $(if $(EVENT),--event '$(subst ','\'',$(EVENT))') $(if $(MONTH),--month '$(MONTH)') $(if $(NOTES),--notes '$(subst ','\'',$(NOTES))') $(if $(OWNER_CHECKED),--owner-checked) $(if $(SURNAME),--surname '$(SURNAME)')

# Re-fetch an entry already in the bibliography from the source it names
# (doi, else arXiv eprint, else PMLR page), with today's conversions, and
# replace it in place. Prints every field that changed. A key change is
# refused unless REKEY=1 (never for a key a document cites); a cut-short
# fetched title keeps the longer current one. Software (URL=) and MANUAL=
# entries are not refreshed.
bib-refresh:
	@if [ -z "$(KEY)" ]; then \
	  echo "usage: make bib-refresh KEY=<key> [TITLE=<title>] [SURNAME=<surname>] [REKEY=1] [PDF=<paper.pdf> AUTHOR=<bibtex authors>]" >&2; \
	  exit 1; \
	fi
	@$(BIBTOOL) refresh --bib '$(BIB)' '$(KEY)' $(if $(TITLE),--title '$(subst ','\'',$(TITLE))') $(if $(AUTHOR),--author '$(subst ','\'',$(AUTHOR))') $(if $(PDF),--pdf '$(subst ','\'',$(PDF))') $(if $(SURNAME),--surname '$(SURNAME)') $(if $(REKEY),--rekey)

# Every entry names its source (doi, eprint or url), keys follow
# <surname><year><word> (or are in bib/grandfathered-keys.txt), entries are
# sorted, no DOI, arXiv id or url appears twice, a bare month is a BibTeX
# macro (jan ... dec), no HTML is left in a field, a pdfsource is a .pdf
# basename, a manual entry (pdfsource or notessource, no doi, eprint or PMLR
# url) is @inproceedings, @incollection, @phdthesis, @mastersthesis, or @misc marked Web page
# or Slides of a talk at <event> with note = {Accessed YYYY-MM-DD}, with its
# fields, a notessource names a NOTES.md (Shadertoy pages only), a Shadertoy
# url has one form, and a software entry pins a commit (Commit <sha>, <date>,
# or Version <tag>, commit <sha>, <date>), and no @misc has a journal (no style
# prints it; bib-add writes Eurographics records as @inproceedings). bib-add and
# bib-refresh apply the same rules before they write.
bib-check:
	@$(BIBTOOL) check --bib '$(BIB)'

# Fails before any TeX runs if pdflatex is missing or from the wrong year.
texlive-version:
	@if [ -z "$(TEXLIVE_FOUND)" ]; then \
	  echo "error: pdflatex not found, or not from TeX Live." >&2; \
	  echo "       This project builds with TeX Live $(TEXLIVE_YEAR) (TEXLIVE_YEAR in tex/Makefile)." >&2; \
	  exit 1; \
	fi
	@if [ "$(TEXLIVE_FOUND)" != "$(TEXLIVE_YEAR)" ]; then \
	  echo "error: pdflatex is from TeX Live $(TEXLIVE_FOUND), but this project pins TeX Live $(TEXLIVE_YEAR)." >&2; \
	  echo "       Put TeX Live $(TEXLIVE_YEAR)'s bin directory first on PATH, or change TEXLIVE_YEAR" >&2; \
	  echo "       in tex/Makefile (in sally_workflow) and run a full 'make check'." >&2; \
	  exit 1; \
	fi

check-shard:
	@if [ -z "$(SHARD)" ]; then \
	  echo "usage: make check-shard SHARD=<topic>/<file>   (e.g. SHARD=example/long)" >&2; \
	  exit 1; \
	fi
	@$(MAKE) --no-print-directory check-shard/$(SHARD:.tex=)

check-doc:
	@if [ -z "$(DOC)" ]; then \
	  echo "usage: make check-doc DOC=<document>   (e.g. DOC=example-acm)" >&2; \
	  exit 1; \
	fi
	@$(MAKE) --no-print-directory check-doc/$(DOC)

# The isolation check for one shard file, as described in tex/AGENTS.md
# ("Shards"):
#   1. compiles through the driver with -halt-on-error, no shell escape;
#   2. chktex reports nothing beyond .chktexrc's suppressions;
#   3. the final log has no undefined references or citations;
#   4. the first line that is not blank or a comment is \shardtopic{<topic>},
#      <topic> being the shard's directory (checked first, without TeX).
# Overfull boxes are deliberately ignored here: they depend on the line width
# of the document class, not of the driver's article.
# Make 3.81 runs each recipe line in its own shell, hence one long line.
check-shard/%: texlive-version
	@name='$(subst /,-,$*)'; out='$(BUILD)/shards/'"$$name"; \
	if [ ! -f '$(SHARD_DIR)/$*.tex' ]; then \
	  echo "error: no shard file tex/$(SHARD_DIR)/$*.tex" >&2; exit 1; \
	fi; \
	first=`grep -v -E '^[[:space:]]*(%|$$)' '$(SHARD_DIR)/$*.tex' | head -n 1`; \
	if ! echo "$$first" | grep -E -q '^[[:space:]]*\\shardtopic\{$(firstword $(subst /, ,$*))\}[[:space:]]*(%.*)?$$'; then \
	  echo "FAIL $* (shardtopic): the first line that is not a comment must be \\shardtopic{$(firstword $(subst /, ,$*))}, found:" >&2; \
	  echo "  $$first" >&2; exit 1; \
	fi; \
	mkdir -p "$$out"; \
	if ! $(LATEXMK) -pdf -silent -outdir="$$out" -jobname="$$name" \
	    -pretex='\def\ShardFile{$(SHARD_DIR)/$*}' \
	    preamble/shard-driver.tex >"$$out/latexmk.out" 2>&1; then \
	  echo "FAIL $* (compile): first errors from $$out/$$name.log:" >&2; \
	  grep -E -A 3 '^(!|[^ ]+:[0-9]+:)' "$$out/$$name.log" 2>/dev/null | head -n 20 >&2 \
	    || tail -n 20 "$$out/latexmk.out" >&2; \
	  exit 1; \
	fi; \
	lint=`$(CHKTEX) -q -I0 -l .chktexrc '$(SHARD_DIR)/$*.tex' 2>&1`; \
	if [ -n "$$lint" ]; then \
	  echo "FAIL $* (chktex):" >&2; echo "$$lint" >&2; exit 1; \
	fi; \
	undef=`grep -E '(Reference|Citation) .* undefined|There were undefined' "$$out/$$name.log"`; \
	if [ -n "$$undef" ]; then \
	  echo "FAIL $* (undefined references or citations):" >&2; echo "$$undef" >&2; exit 1; \
	fi; \
	echo "ok   $*"

# Logs the source file at the start of every paragraph, so overfull.awk can
# say which shard an overfull box comes from (see the comment there). Only
# the log changes, not the PDF.
PARA_MARKER := \AddToHook{para/begin}{\wlog{dreamfly-par: \CurrentFilePath|\CurrentFile}}

# Build one document and check it:
#   1. compiles with -halt-on-error, no shell escape (main.pdf in
#      build/tex/docs/<document>/);
#   2. chktex reports nothing for main.tex (shards are linted by their own
#      checks; -I0 does not follow \input);
#   3. no label is defined twice: two shard files of one topic in the same
#      document must not clash, and LaTeX only warns, so we fail here;
#   4. the final log has no undefined references or citations;
#   5. overfull boxes above OVERFULL_LIMIT pt are listed with file and line;
#      they fail the check only with STRICT=1;
#   6. \shardref placeholders (references to topics the document leaves
#      out) are listed with file and line; they never fail the check;
#   7. \figureplaceholder boxes (figures not made yet) are listed with file
#      and line; they never fail the check.
check-doc/%: texlive-version
	@doc='$*'; src='$(DOC_DIR)/$*/main.tex'; out='$(BUILD)/docs/$*'; \
	if [ ! -f "$$src" ]; then \
	  echo "error: no document tex/$$src" >&2; exit 1; \
	fi; \
	mkdir -p "$$out"; \
	if ! $(LATEXMK) -pdf -silent -outdir="$$out" -jobname=main \
	    -pretex='$(PARA_MARKER)' "$$src" >"$$out/latexmk.out" 2>&1; then \
	  echo "FAIL doc $$doc (compile): first errors from $$out/main.log:" >&2; \
	  grep -E -A 3 '^(!|[^ ]+:[0-9]+:)' "$$out/main.log" 2>/dev/null | head -n 20 >&2 \
	    || tail -n 20 "$$out/latexmk.out" >&2; \
	  exit 1; \
	fi; \
	lint=`$(CHKTEX) -q -I0 -l .chktexrc "$$src" 2>&1`; \
	if [ -n "$$lint" ]; then \
	  echo "FAIL doc $$doc (chktex):" >&2; echo "$$lint" >&2; exit 1; \
	fi; \
	multi=`grep -E 'multiply[- ]defined' "$$out/main.log"`; \
	if [ -n "$$multi" ]; then \
	  echo "FAIL doc $$doc (multiply defined labels):" >&2; echo "$$multi" >&2; exit 1; \
	fi; \
	undef=`grep -E '(Reference|Citation) .* undefined|There were undefined' "$$out/main.log"`; \
	if [ -n "$$undef" ]; then \
	  echo "FAIL doc $$doc (undefined references or citations):" >&2; echo "$$undef" >&2; exit 1; \
	fi; \
	over=`awk -v limit=$(OVERFULL_LIMIT) -f overfull.awk "$$out/main.log"`; \
	if [ -n "$$over" ]; then \
	  if [ -n "$(STRICT)" ]; then \
	    echo "FAIL doc $$doc (overfull boxes over $(OVERFULL_LIMIT)pt, STRICT=1):" >&2; \
	    echo "$$over" | sed 's/^/  /' >&2; exit 1; \
	  fi; \
	  echo "warn doc $$doc: overfull boxes over $(OVERFULL_LIMIT)pt (fatal with STRICT=1):"; \
	  echo "$$over" | sed 's/^/  /'; \
	fi; \
	holes=`sed -n 's/^dreamfly-shardref: //p' "$$out/main.log"`; \
	if [ -n "$$holes" ]; then \
	  echo "note doc $$doc: \\shardref placeholders (topic not in this document):"; \
	  echo "$$holes" | sed 's/^/  /'; \
	fi; \
	figs=`sed -n 's/^dreamfly-figureplaceholder: //p' "$$out/main.log"`; \
	if [ -n "$$figs" ]; then \
	  echo "note doc $$doc: figure placeholders (figures not made yet):"; \
	  echo "$$figs" | sed 's/^/  /'; \
	fi; \
	echo "ok   doc $$doc ($$out/main.pdf)"

# ---------------------------------------------------------------------------
# all-shards: one PDF to read every shard file in, not a document to submit
# (so it is not under docs/, and `check` does not build it). Writes
# build/tex/all-shards/main.tex, an article with three parts: every
# shards/<topic>/long.tex, then every short.tex, then every references.tex,
# topics in alphabetical order, leaving out the templates (example*). Other
# shard file names are not included. Compiles it into
# build/tex/all-shards/main.pdf, failing on compile errors; multiply defined
# labels and undefined references or citations are reported but do not
# fail (`make check` is the gate for those).
ALL_SHARDS_KINDS := long short references
ALL_SHARDS_TITLE_long := Long form
ALL_SHARDS_TITLE_short := Short form
ALL_SHARDS_TITLE_references := References
ALL_SHARDS_FILES = $(filter-out example%,$(sort $(patsubst $(SHARD_DIR)/%.tex,%,$(wildcard $(SHARD_DIR)/*/$(1).tex))))

all-shards: texlive-version
	@out='$(BUILD)/all-shards'; src="$$out/main.tex"; mkdir -p "$$out"; \
	{ \
	  printf '%s\n' '% Generated by `make -C tex all-shards`; do not edit.' \
	    '\documentclass{article}' '\usepackage[T1]{fontenc}' '\usepackage{lmodern}' '\usepackage{dreamfly}' \
	    '\title{dreamfly: all shards (long form, short form, references)}' \
	    '\author{The dreamfly authors}' '\date{\today}' \
	    '\begin{document}' '\maketitle' '\tableofcontents'; \
	  $(foreach k,$(ALL_SHARDS_KINDS),$(if $(call ALL_SHARDS_FILES,$(k)),printf '%s\n' '\part{$(ALL_SHARDS_TITLE_$(k))}' $(foreach f,$(call ALL_SHARDS_FILES,$(k)),'\input{$(SHARD_DIR)/$(f)}');)) \
	  printf '%s\n' '\bibliographystyle{workflow-plainnat}' '\bibliography{dreamfly}' '\end{document}'; \
	} >"$$src"; \
	if ! $(LATEXMK) -pdf -silent -outdir="$$out" -jobname=main "$$src" >"$$out/latexmk.out" 2>&1; then \
	  echo "FAIL all-shards (compile): first errors from $$out/main.log:" >&2; \
	  grep -E -A 3 '^(!|[^ ]+:[0-9]+:)' "$$out/main.log" 2>/dev/null | head -n 20 >&2 \
	    || tail -n 20 "$$out/latexmk.out" >&2; \
	  exit 1; \
	fi; \
	warn=`grep -E 'multiply[- ]defined|(Reference|Citation) .* undefined' "$$out/main.log"`; \
	if [ -n "$$warn" ]; then \
	  echo "warn all-shards: run 'make check' for details:"; echo "$$warn" | sed 's/^/  /'; \
	fi; \
	echo "ok   all-shards ($$out/main.pdf: $(words $(call ALL_SHARDS_FILES,long)) long, $(words $(call ALL_SHARDS_FILES,short)) short, $(words $(call ALL_SHARDS_FILES,references)) references)"

# ---------------------------------------------------------------------------
# arxiv-smoke: proof that nothing blocks an arXiv bundle (tex/AGENTS.md,
# "Documents"). Not a bundler: it
# builds no tarball. For one document it
#   1. runs the document check (check-doc), which leaves main.bbl;
#   2. flattens main.tex with latexpand --expand-bbl into one main.tex in
#      build/tex/arxiv-smoke/<document>/ (every \input inlined, the .bbl in
#      place of \bibliography, comments removed); --fatal makes a missing
#      \input file an error;
#   3. copies in what the flat file still reads: the preamble's .sty files,
#      dreamfly.sty and the project's dreamfly-local.sty if it has one
#      (arXiv accepts them next to main.tex), and every graphics file
#      latexpand reports; a graphics path outside tex/ (absolute or ../)
#      fails, since a bundle must hold it in its own tree;
#   4. compiles it there with plain pdflatex, as arXiv does: no latexmk, no
#      BibTeX, no shell escape, TEXINPUTS and BIBINPUTS unset so nothing
#      outside the directory is read; re-run (up to 5 passes) while the log
#      asks for a rerun (and fail if it never settles);
#   5. fails if the final log has undefined references or citations, or any
#      \shardref placeholder: placeholders are allowed in check-doc but must
#      be resolved (add the topic) or rewritten as prose before bundling.
ARXIV_DOC := example-acm
# Log lines that ask for another pass (LaTeX's labels, rerunfilecheck, ...).
RERUN_RE := Rerun to get|[Pp]lease rerun|Label\(s\) may have changed

arxiv-smoke: arxiv-smoke/$(ARXIV_DOC)

arxiv-smoke/%: check-doc/%
	@doc='$*'; src='$(DOC_DIR)/$*/main.tex'; bbl='$(BUILD)/docs/$*/main.bbl'; out='$(BUILD)/arxiv-smoke/$*'; \
	rm -rf "$$out"; mkdir -p "$$out"; settled=; \
	expandbbl=; if [ -f "$$bbl" ]; then expandbbl="--expand-bbl $$bbl"; fi; \
	if ! $(LATEXPAND) --fatal --show-graphics $$expandbbl -o "$$out/main.tex" "$$src" 2>"$$out/latexpand.err"; then \
	  echo "FAIL arxiv $$doc (latexpand):" >&2; cat "$$out/latexpand.err" >&2; exit 1; \
	fi; \
	cp preamble/*.sty "$$out/"; \
	while IFS= read -r line; do \
	  [ -n "$$line" ] || continue; \
	  if [ ! -f "$$line" ]; then echo "note arxiv $$doc (latexpand): $$line"; continue; fi; \
	  rel=`echo "$$line" | sed 's|^\./||'`; \
	  case "$$rel" in /*|../*) \
	    echo "FAIL arxiv $$doc (graphics outside tex/): $$rel; a bundle needs it inside its own tree" >&2; exit 1;; \
	  esac; \
	  mkdir -p "$$out/`dirname "$$rel"`" && cp "$$rel" "$$out/$$rel" || exit 1; \
	done <"$$out/latexpand.err"; \
	for pass in 1 2 3 4 5; do \
	  if ! (cd "$$out" && env -u TEXINPUTS -u BIBINPUTS $(PDFLATEX) -no-shell-escape \
	      -interaction=nonstopmode -halt-on-error -file-line-error main.tex >pdflatex.out 2>&1); then \
	    echo "FAIL arxiv $$doc (compile): first errors from $$out/main.log:" >&2; \
	    grep -E -A 3 '^(!|[^ ]+:[0-9]+:)' "$$out/main.log" 2>/dev/null | head -n 20 >&2 \
	      || tail -n 20 "$$out/pdflatex.out" >&2; \
	    exit 1; \
	  fi; \
	  if ! grep -E -q '$(RERUN_RE)' "$$out/main.log"; then settled=1; break; fi; \
	done; \
	if [ -z "$$settled" ]; then \
	  echo "FAIL arxiv $$doc (rerun): still asks for a rerun after 5 pdflatex passes:" >&2; \
	  grep -E '$(RERUN_RE)' "$$out/main.log" >&2; exit 1; \
	fi; \
	undef=`grep -E '(Reference|Citation) .* undefined|There were undefined' "$$out/main.log"`; \
	if [ -n "$$undef" ]; then \
	  echo "FAIL arxiv $$doc (undefined references or citations):" >&2; echo "$$undef" >&2; exit 1; \
	fi; \
	holes=`sed -n 's/^dreamfly-shardref: //p' "$$out/main.log"`; \
	if [ -n "$$holes" ]; then \
	  echo "FAIL arxiv $$doc (shardref placeholders): resolve or rewrite as prose before bundling" >&2; \
	  echo "  (check-doc above lists their source lines; these are lines of the flat file)" >&2; \
	  echo "$$holes" | sed 's/^/  /' >&2; exit 1; \
	fi; \
	echo "ok   arxiv $$doc ($$out/main.pdf, $$pass pdflatex passes)"

# ---------------------------------------------------------------------------
# selftest: the checks above must reject known-bad input, for the right
# reason. Each fixture in selftest/ is run through the same rules (with
# SHARD_DIR, DOC_DIR and BUILD pointed at the fixtures), and its output must
# contain the expected FAIL tag and log message. selftest passes only if
# every fixture behaves as expected.
#
# The selftest/* targets run in parallel under -j, each in its own sub-make:
# two of them must never build the same fixture shard or document into the
# same directory. A target that needs a fixture another target also builds
# passes its own BUILD (see selftest/arxiv-shardref-placeholder). Builds of
# one fixture within one recipe are fine: recipe lines run in order.

SELFTEST_MAKE = $(MAKE) --no-print-directory SHARD_DIR=selftest/shards \
  DOC_DIR=selftest/docs BUILD=$(BUILD)/selftest

# $(call expect-fail,<target>,<FAIL tag (fixed string)>,<log pattern (grep -E)>)
# Arguments must not contain commas or single quotes.
expect-fail = out=`$(SELFTEST_MAKE) $(1) 2>&1`; status=$$?; \
	if [ $$status -eq 0 ]; then \
	  echo "FAIL selftest $(1): passed, but should have failed" >&2; \
	  echo "$$out" | sed 's/^/  | /' >&2; exit 1; \
	fi; \
	if ! echo "$$out" | grep -F -q '$(2)' || ! echo "$$out" | grep -E -q '$(3)'; then \
	  echo "FAIL selftest $(1): failed, but not with \"$(2)\" and /$(3)/:" >&2; \
	  echo "$$out" | sed 's/^/  | /' >&2; exit 1; \
	fi; \
	echo "ok   selftest $(1) fails: $(2)"

# $(call expect-pass,<target>,<extra make arguments>)
expect-pass = out=`$(SELFTEST_MAKE) $(2) $(1) 2>&1`; status=$$?; \
	if [ $$status -ne 0 ]; then \
	  echo "FAIL selftest $(strip $(1) $(2)): failed, but should have passed" >&2; \
	  echo "$$out" | sed 's/^/  | /' >&2; exit 1; \
	fi; \
	echo "ok   selftest $(strip $(1) $(2)) passes"

# $(call expect-output,<target>,<output pattern (grep -E)>): passes, and its
# output matches the pattern. Arguments must not contain commas or quotes.
expect-output = out=`$(SELFTEST_MAKE) $(1) 2>&1`; status=$$?; \
	if [ $$status -ne 0 ] || ! echo "$$out" | grep -E -q '$(2)'; then \
	  echo "FAIL selftest $(1): should pass with output /$(2)/:" >&2; \
	  echo "$$out" | sed 's/^/  | /' >&2; exit 1; \
	fi; \
	echo "ok   selftest $(1) passes and reports /$(2)/"

SELFTESTS := selftest/undefined-ref selftest/undefined-cite selftest/chktex selftest/usepackage \
  selftest/duplicate-label selftest/overfull selftest/no-shardtopic \
  selftest/shardref-missing-label selftest/shardref-placeholder \
  selftest/arxiv-shardref-placeholder selftest/figureplaceholder selftest/teaser \
  selftest/bib-no-source selftest/bib-unsorted selftest/bib-bad-key \
  selftest/bib-duplicate-url selftest/bib-manual-webpage
.PHONY: $(SELFTESTS)

selftest: $(SELFTESTS)
	@echo "tex: selftest passed ($(words $(SELFTESTS)) fixtures behaved as expected)"

# A \ref to a label that does not exist.
selftest/undefined-ref: texlive-version
	@$(call expect-fail,check-shard/undefined-ref/long,(undefined references or citations),Reference .*undefined)

# A \citep of a key that is not in the bibliography.
selftest/undefined-cite: texlive-version
	@$(call expect-fail,check-shard/undefined-cite/long,(undefined references or citations),Citation .*nobody1900nothing.* undefined)

# Text that compiles but that chktex warns about.
selftest/chktex: texlive-version
	@$(call expect-fail,check-shard/chktex/long,(chktex),Warning [0-9]+ in )

# A shard that loads a package.
selftest/usepackage: texlive-version
	@$(call expect-fail,check-shard/usepackage/long,(compile),Can be used only in preamble)

# Two shard files of one topic that each pass alone but define the same
# label: only the document that \inputs both catches the clash.
selftest/duplicate-label: texlive-version
	@$(call expect-pass,check-shard/duplicate-label/a)
	@$(call expect-pass,check-shard/duplicate-label/b)
	@$(call expect-fail,check-doc/duplicate-label,(multiply defined labels),Label .*duplicate-label:sec:clash.* multiply defined)

# A line that cannot be broken: reported but passing by default, fatal with
# STRICT=1. STRICT is passed explicitly so `make selftest STRICT=1` works.
selftest/overfull: texlive-version
	@$(call expect-pass,check-doc/overfull,STRICT=)
	@$(call expect-fail,check-doc/overfull STRICT=1,overfull boxes over $(OVERFULL_LIMIT)pt,selftest/shards/overfull/long.tex:[0-9]+)

# A shard file whose first line is not \shardtopic{<topic>}.
selftest/no-shardtopic: texlive-version
	@$(call expect-fail,check-shard/no-shardtopic/long,(shardtopic),found:)

# A \shardref to a topic that is present but lacks the label: an ordinary
# undefined reference in the document. Alone the shard passes (placeholder).
selftest/shardref-missing-label: texlive-version
	@$(call expect-pass,check-shard/shardref-missing-label/long)
	@$(call expect-fail,check-doc/shardref-missing-label,(undefined references or citations),Reference .*shardref-target:sec:missing.* undefined)

# A \shardref to a topic the document leaves out: passes, and the check
# lists the placeholder with its file and line.
selftest/shardref-placeholder: texlive-version
	@$(call expect-output,check-doc/shardref-placeholder,placeholder \[shardref-target\] for shardref-target:sec:missing at .*shardref-missing-label/long.tex:[0-9]+)

# The same document flattened for arXiv: a placeholder must fail there.
# arxiv-smoke/<document> first runs check-doc/<document>, so this would build
# the shardref-placeholder fixture into the same directory as
# selftest/shardref-placeholder; under -j, two latexmk runs would then write
# one main.log at once. Its own BUILD keeps the two apart.
selftest/arxiv-shardref-placeholder: texlive-version
	@$(call expect-fail,arxiv-smoke/shardref-placeholder BUILD=$(BUILD)/selftest/arxiv-shardref-placeholder,(shardref placeholders),placeholder \[shardref-target\] for shardref-target:sec:missing)

# A \figureplaceholder whose description spans lines: passes, and the
# check lists it at the line of the macro, not of the description's end.
selftest/figureplaceholder: texlive-version
	@$(call expect-output,check-doc/figureplaceholder,^  at selftest/docs/figureplaceholder/main.tex:13$$)

# An acmart teaser: a \figureplaceholder in a teaserfigure before \maketitle
# passes, the abstract's \ref to it resolves, and it is listed at the line of
# \maketitle, where acmart typesets it.
selftest/teaser: texlive-version
	@$(call expect-output,check-doc/teaser,^  at selftest/docs/teaser/main.tex:26$$)

# Hand-broken bibliographies (made-up entries, not real references): an
# entry without doi, eprint or url; two entries out of order; a key that
# does not follow the convention; two entries with the same url; a manual
# web page whose note is not its access date.
selftest/bib-no-source:
	@$(call expect-fail,bib-check BIB=selftest/bib/no-source.bib,FAIL selftest/bib/no-source.bib,no doi. eprint or url)

selftest/bib-unsorted:
	@$(call expect-fail,bib-check BIB=selftest/bib/unsorted.bib,FAIL selftest/bib/unsorted.bib,not sorted: comes after testauthor2020meshes)

selftest/bib-bad-key:
	@$(call expect-fail,bib-check BIB=selftest/bib/bad-key.bib,FAIL selftest/bib/bad-key.bib,expected testauthor2020meshes)

selftest/bib-duplicate-url:
	@$(call expect-fail,bib-check BIB=selftest/bib/duplicate-url.bib,FAIL selftest/bib/duplicate-url.bib,duplicate url http://example.org/meshes/ .also otherauthor2020meshes.)

selftest/bib-manual-webpage:
	@$(call expect-fail,bib-check BIB=selftest/bib/manual-webpage-bad.bib,FAIL selftest/bib/manual-webpage-bad.bib,testauthor2020meshes: note must be .Accessed YYYY-MM-DD.)

# Only TeX output. Future figure and experiment outputs under build/ are
# never removed by a general clean.
clean:
	rm -rf $(BUILD)
