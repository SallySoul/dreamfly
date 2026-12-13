# Writing rules for `dreamfly`

This project's additions to `tex/WORKFLOW.md`, read with it. Seeded: the
project keeps it, and sync never writes it.

## The report

The one publication is the report: under 8 pages, citations not counted,
on how the application was built, with particular attention to, and
appreciation of, its sources (owner, 2026-12-12). A topic's scope proposal
says which part of it the topic becomes.

It is set as a SIGGRAPH technical paper, with `acmart` (owner,
2026-12-12): it will not be submitted, but it should look as if it
belongs there. The document uses the `sigconf` format, the SIGGRAPH
Conference Papers track (`\documentclass[sigconf]{acmart}`; owner,
2026-12-13, replacing `acmtog`: `design_docs/proposals/mvp-roadmap.md`,
Decisions); `docs/example-acm` shows the shards under `sigconf`.

## Figure vocabulary

Not set for dreamfly; the first topic with figures sets it. The templates
(`tex/shards/example*/`) draw each point as a filled dot labelled in math
italic ($a$, $b$, $c$), and a directed line as an arrow from its first
point to its second.

## Known open items

Not decided; do not decide them in a stage.

- Whether the report adds `nonacm` (no ACM journal block, copyright or
  reference format; nothing claims it was published). (`acmtog` or
  `sigconf`: decided by the owner, 2026-12-13, `sigconf`; roadmap,
  Decisions.)
- How figures taken from the running application (screenshots) are made
  so they can be reproduced: the commit, settings and camera they record
  (owner, 2026-12-12: later).
