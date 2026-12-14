<!-- Managed by sally_workflow (https://github.com/SallySoul/sally_workflow): do not edit it here; change it there and run tools/workflow/sync.py. -->
# selftest fixtures

Known-bad input for `make -C tex selftest`, which runs the same shard and
document checks as `make check` on these files and requires each to fail for
the stated reason (see the `selftest/*` targets in `../Makefile`); one,
`shardref-placeholder`, must instead pass `check-doc` and report its
placeholder (and fail `arxiv-smoke`), and one, `figureplaceholder`, must
pass and report its figure placeholder, as must `teaser`, an `acmart`
teaser. They are
not real shards or documents: `make check` does not see them. The `bib/`
fixtures are hand-broken bibliographies of made-up entries, run through
`bib-check`.

| Fixture | Must fail with |
|---------|----------------|
| `shards/undefined-ref/long.tex` | undefined reference |
| `shards/undefined-cite/long.tex` | undefined citation (key not in `bib/dreamfly.bib`) |
| `shards/chktex/long.tex` | a `chktex` warning |
| `shards/usepackage/long.tex` | compile error: `\usepackage` in a shard |
| `docs/duplicate-label/` (`shards/duplicate-label/a.tex`, `b.tex`) | multiply defined label in the document; each shard file passes alone |
| `docs/overfull/` (`shards/overfull/long.tex`) | overfull box, only with `STRICT=1`; passes (reported) without |
| `shards/no-shardtopic/long.tex` | first line is not `\shardtopic{no-shardtopic}` |
| `docs/shardref-missing-label/` (`shards/shardref-target/long.tex`, `shards/shardref-missing-label/long.tex`) | undefined reference: `\shardref` to a present topic but a missing label; the referring shard passes alone (placeholder) |
| `docs/shardref-placeholder/` (`shards/shardref-missing-label/long.tex`) | does not fail: must pass and list the placeholder with file and line |
| `docs/shardref-placeholder/`, via `arxiv-smoke` | `arxiv-smoke`: a `\shardref` placeholder left in the flattened document |
| `docs/figureplaceholder/` | does not fail: must pass and list the `\figureplaceholder` at the line of the macro (13), not of its description's end |
| `docs/teaser/` | does not fail: an `acmart` `teaserfigure` placeholder before `\maketitle` must pass and be listed, at the line of `\maketitle` (26), where `acmart` typesets it |
| `bib/no-source.bib` | `bib-check`: entry with no `doi`, `eprint` or `url` |
| `bib/unsorted.bib` | `bib-check`: entries not sorted by key |
| `bib/bad-key.bib` | `bib-check`: key does not follow `<surname><year><word>` |
