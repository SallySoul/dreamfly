<!-- Managed by sally_workflow (https://github.com/SallySoul/sally_workflow): do not edit it here; change it there and run tools/workflow/sync.py. -->
# Writing a topic: the workflow

How a topic in `tex/shards/<topic>/` goes from idea to reviewed long and
short forms. It records the routine the owner used for the first topics
written with this `tex/` setup. Rules for shards are in
[AGENTS.md](AGENTS.md), prose in [STYLE.md](STYLE.md), references in
[REFERENCES.md](REFERENCES.md). Claude Code runs one stage with
`/tex-topic <topic> [<stage>] [<request>]` (`.claude/skills/tex-topic/`).

This file is managed by sally_workflow and the same in every project. A
project's own additions (its figure vocabulary, open items, background a
stage must read, rules it decided for itself) are in
`tex/WORKFLOW-project.md` when it has one: read it with this file. Where
the two differ, the project's file is right for that project.

## Kinds of topic

Chosen at scope (stage 0) and recorded in the proposal's **Kind** line.

- **Design write-up** (the default): writes up our own design or existing
  text, with the literature it rests on. Proposal from
  [`_writing-template.md`](../design_docs/_writing-template.md).
- **Related work**: gathers what the literature and existing software do
  on a subject, and what of it is relevant to dreamfly. Proposal from
  [`_related-work-template.md`](../design_docs/_related-work-template.md).
  It has no code stage, adds a findings report (stage 6), and has no
  terms table: it states no result of ours, so there are no claims of
  ours to define, compare against or overstate. A request that says
  "related work" or "literature review", or gives seed papers or authors
  to search from, is this kind.

## Stages

Each stage is **one PR** and ends at an **owner gate**: stop, hand over,
and wait. Never start the next stage in the same PR. Never decide an open
question the owner has not decided; ask.

| # | Stage (`/tex-topic` arg) | Produces | Gate |
|---|---|---|---|
| 0 | Scope (`scope`) | `design_docs/proposals/<topic>-writing.md` | Owner accepts the proposal |
| 1 | References (`refs`) | `references.tex`, new `dreamfly.bib` entries | Owner reviews; missing sources found together |
| 2 | Code (optional) | Whatever the proposal names | That code's own review |
| 3 | Long form (`long`) | `long.tex` | Owner reviews |
| 4 | Short form (`short`) | `short.tex` | Owner reviews |
| 5 | Redundancy pass (optional, `redundancy`) | `\shardref`s in other topics | Owner reviews the diff |
| 6 | Findings report (related work only, `report`) | `design_docs/reports/<topic>.md` | Owner reviews |
| 7 | Hand-over (`handover`) | Proposal Implemented, index updated | — |

A design write-up skips stage 6; a related-work topic skips stage 2.

### Gates

A gate is the owner reading the stage's output, so each hand-over makes
that reading possible and records that it happened.

- **What the owner reads.** The rendered PDF, not only the diff. The
  hand-over gives its path and the command that builds it (`make -C tex
  check-shard SHARD=<topic>/<file>`, or `check-doc DOC=<document>` for a
  document that holds the topic). A stage the owner cannot read in one
  sitting is too large: say so and propose a split.
- **An independent read comes first** (stages 3, 4 and 6). Before handing
  over, start a subagent with a fresh context. Give it the file, the
  topic's `references.tex` and STYLE.md, and none of the session's own
  reasoning. Ask it to list each sentence that says more about a work than
  its annotation does, each claim with no citation, each claim about our
  own design that the design docs do not make, each remark about our own
  plans that reads as a research note, and each STYLE.md §3 miss. Fix
  what it finds or list it in the hand-over. The session that wrote a
  text is a poor judge of it; this is cheaper than the owner finding the
  same things later in the assembled document.
- **Where the hand-over goes.** Each stage's hand-over list below is the
  session's final message, in full, so the owner reads everything in one
  place. The PR description is two or three lines and the local-CI
  summary (workflow/AGENTS.md, "Pull requests"). Items a later session
  needs (the search log, works left out, failed fetches, values checked
  by hand, claims not verified) are also recorded, briefly, in the
  proposal's Step notes in the same PR.
- **The record.** The owner's approval, and anything the owner decided
  while reviewing, go in the proposal's Decisions table with the date. A
  merged PR alone does not show that the text was approved. The row is
  written by the next stage's PR (the hand-over stage writes the last
  ones), since the approval comes after the stage's own PR is open.
- **One topic first.** When several topics of one kind start together,
  take one through stage 3 and its gate before the others start stage 3,
  and record what the review settled (spelling, terms, how remarks on
  dreamfly are worded) in `tex/STYLE-project.md` first (creating it if
  needed; `STYLE.md` is managed). Stages 0 and 1 may run in parallel.

### 0. Scope

1. Read the owner's request (often a file in `prompts/`, or the text after
   the stage in the `/tex-topic` line), `AGENTS.md`, `STYLE.md`, the
   design docs the topic writes about, and the relevant background in
   `design_docs/reports/`. For a related-work topic, also
   `design_docs/architecture.md` and the reports index
   `design_docs/reports/README.md` (an earlier findings report on the
   subject). Read too what `tex/WORKFLOW-project.md` adds for this stage.
2. **Choose the kind** (above). If the request does not make it clear, ask.
3. **Ask the owner before drafting**, only what the request does not
   already answer, and record each answer under "Owner constraints" with
   the date. For a design write-up:
   - **Topic name.** A new topic, or a rename of an existing one? List
     everything a rename would touch.
   - **Audience** and what may be assumed.
   - **Literature breadth**, and what is excluded.
   - **Short-form length** (e.g. half a column of a two-column page).
   - **Relation to other topics:** what this topic `\shardref`s, and
     whether a redundancy pass (stage 5) moves definitions here.
   - **Code:** whether any is needed between stages 1 and 3 (stage 2).

   For a related-work topic: topic name, short-form length and relation
   to other topics as above (audience defaults to the template's), and
   the **search setup**, recorded under its own heading:
   - **Seeds:** starting papers, authors or groups.
   - **Method:** citation chasing, backward (a paper's references; the
     Crossref `reference` field) and forward (works citing it;
     [REFERENCES.md](REFERENCES.md) §3), and to what depth.
   - **In and out of scope:** date range, fields, kinds of work.
   - **Stopping criterion:** if the owner leaves it open, it goes under
     the proposal's Open questions; do not choose one.
4. Draft the proposal from the kind's template, status Draft, filling
   every section, and add it to `design_docs/README.md`. For a design
   write-up of existing work or text, include the table of **terms used
   but not defined**, read line by line; it is the long form's minimum
   content. For a related-work topic, resolve each seed to its DOI or
   URL, list the `dreamfly.bib` keys it can reuse, and outline the long
   form by technique (provisional until stage 1).

### 1. References

Follow [REFERENCES.md](REFERENCES.md) §2 exactly:

- Find candidates.
- Read each abstract.
- `make -C tex bib-add` each work.
- Write `references.tex`.

Also:

- **Reuse keys.** `grep -l '<key>' tex/shards/*/references.tex` finds a
  work already cited elsewhere. Give it a new annotation with this
  topic's reason, and do not `bib-add` it again.
- **A source `bibtool` cannot add** (software outside GitHub and the
  allowed GitLab hosts, a book without a DOI, a technical report, a
  dataset; or a paper or thesis with no DOI whose PDF the owner has not
  supplied, which `MANUAL=` needs): do not work around the tool or write
  the entry by hand. List it in the hand-over and Step notes with what it
  is and why it matters, and propose a separate task to extend `bibtool`
  and update REFERENCES.md and AGENTS.md to match. The topic goes on
  without it; the work is added once that task lands.
- Add the topic to `design_docs/architecture.md` ("Writing").
- Move the proposal to Accepted only if the owner has accepted it.

For a related-work topic, also:

- **Run the search the proposal sets up**: chase each seed backward and
  forward to the stated depth, and stop at the stopping criterion. If
  that is still an open question, ask before starting. Prefer works with
  a DOI (version of record).
- **Group entries by technique**, under the long form's headings, and
  revise the proposal's outline in the same PR if the literature shows it
  wrong (say so in the hand-over).
- **Software counts as a source.** Software (GitHub repositories and the
  like) that implements a technique in scope is wanted:
  `make -C tex bib-add URL=…` (AGENTS.md, "Bibliography"). Its annotation
  says only what the repository's own description or README says.
- Reusing keys matters more here, since related-work topics overlap.
- **Keep a search log** in the proposal's Step notes: the seeds, which
  works were chased in which direction, and what was dropped and why.

**Hand-over:**

- keys added, each with its heading and a one-line reason;
- keys reused;
- works left out, and why;
- failed fetches;
- books without a DOI;
- titles or authors fixed with `TITLE=`/`AUTHOR=`/`PDF=`, and how each was
  checked;
- anything not verified;
- for a related-work topic, the **search log** (seeds; which works were
  chased in which direction; what was dropped and why) and the sources
  `bibtool` cannot add, with the task proposed for them.

At the gate, work with the owner on missing sources. The owner may supply
PDFs, which count as the publisher's text, or titles for `TITLE=`.

### 2. Code (optional)

Only if the proposal says so. Follow that code's own proposal and
component `AGENTS.md`, not this file. Writing never changes code: an
inconsistency between writing and code is reported, not fixed.

### 3. Long form

Thesis style: full definitions, statements and reasoning.

- Cite only keys annotated in this topic's `references.tex`. A new source
  goes back through stage 1's rules.
- Describe a work only as far as its annotation goes. If you read more of
  it (full text, repository files) and use that, widen the annotation in
  the same PR ([REFERENCES.md](REFERENCES.md) §5, "Reading past the
  abstract").
- Cover every term in the proposal's table.
- Follow the proposal's outline; when the outline is wrong, say so in the
  hand-over and Step notes rather than silently diverge.
- Each result cites where it is proved (STYLE.md §6).
- Figures are `\figureplaceholder`s with the caption and label the real
  figure will have (below).
- Claims about our own design must match the design docs; where they
  disagree, the design doc wins (AGENTS.md).
- **Related work:** a survey by technique, not paper by paper: each
  technique with its key results and the works that state them, the
  software that implements it, and what it might mean for dreamfly
  (a render pass, a technique, later work)
  in the terms the design docs use (`architecture.md`, and any that
  `tex/WORKFLOW-project.md` names), claiming nothing they do not plan.
  There is no terms table.

**Hand-over:**

- the terms checklist (design write-up), or each technique heading with
  its dreamfly remark (related work);
- claims not verified;
- the placeholder list;
- any design doc that looked stale against the code.

### 4. Short form

Written **only from the approved long form** (STYLE.md §7). It stands
alone: no `\shardref` to its own long form. Its labels are
`<topic>:short:…`. It may have figures: floats in `short.tex` itself
(not in the document's `main.tex`, not in a separate shard), labelled
`<topic>:short:fig:…`, `\figureplaceholder`s until made, in the topic's
figure vocabulary. The one exception is an `acmart` teaser: it is in the
document's `main.tex`, before `\maketitle`, labelled
`<topic>:short:fig:teaser`, and the short form does not `\ref` it
(AGENTS.md, "Topic files"). Aim for the proposal's length target; state the
measured length (columns of `acmart`) in the hand-over and Step notes.
A related-work short form is the related-work section of
a conference paper in the field
(`acmart`, two columns); it seeds a publication later and is not final
text.

### 5. Redundancy pass (optional)

Replace definitions in another topic with `\shardref`s to this one,
following the long→long / short→short rule (AGENTS.md, "Topic files").
Change no claim. The owner reviews the diff line by line.

### 6. Findings report (related work only)

A concise report in `design_docs/reports/<topic>.md`, written mostly for
later agent sessions, **only from the approved long form**: no new
sources, and only keys annotated in `references.tex`. Sections, as the
template's §7 gives them:

- techniques relevant to dreamfly, with keys and where they might apply;
- software worth looking at;
- open questions found during the search;
- gaps: what the literature does not seem to cover.

It opens with the date and links the proposal and the topic's shards.
Add its row to the "Related work" table in
`design_docs/reports/README.md`.

**Reports are not living documents.** Once merged, a findings report's
text is not rewritten, not even by a later stage or topic. A later
finding goes in a new report (e.g. `<topic>-2.md`) that links the old
one.

**Corrections are appended.** When later work shows that a merged report
points at the wrong place (a label, a section number, which topic
describes what) or states a fact that turned out wrong, the PR that finds
it adds a dated line to the report, next to the text it corrects or under
a final "Corrections" heading, naming the PR or proposal. The original
text stays, so a reader sees both.

**Hand-over:** the report's sections with their counts, and any claim in
it the owner should check against the long form.

### 7. Hand-over

Set the proposal's Status to Implemented and update its row in
`design_docs/README.md`. The Status line is one line; PR numbers are in
the Implementation steps. Add any gate approval still missing from the
Decisions table. Leave open questions open unless decided.

## Every stage

Before handing over:

```sh
make -C tex check-shard SHARD=<topic>/<file>   # each file touched
make -C tex check selftest arxiv-smoke
/usr/bin/python3 -m unittest discover tools/bibtool   # if tools/bibtool/ changed
```

and the STYLE.md cutting pass on every file touched, and for stages 3, 4
and 6 the independent read ("Gates"). Before a PR is opened, the
project's check,
`python3 tools/workflow/ci.py`,
runs these as its common `tex` job (tex/AGENTS.md, "Build"). The
hand-over and the PR description say which checks ran and passed. Tick the step in the proposal's Implementation steps with its PR
number; the Status line stays one line.
Commit and push only when the owner asks.

## Conventions

**Shard header.** Each file opens with a comment block before
`\shardtopic`:

```latex
% <Long form | Short form | Reference list> of the <topic> topic (design:
% design_docs/proposals/<topic>-writing.md, section N). <One sentence on
% what it covers and for whom.>
%
% Citations: only keys annotated in references.tex. Cross-references:
% long forms to long forms only (short forms to short forms only).
% Where this text and a design doc disagree, the design doc is right.
\shardtopic{<topic>}
```

In a related-work topic the last comment line reads: `Other works are
described only as far as they were read; remarks on dreamfly follow the
design docs.`

**Figure vocabulary.** The figures of one topic share one visual
vocabulary (what
a ray, a sample point, a distance bound or a surface
looks like), so readers learn it once. The scope proposal fixes it
(template §4); the first topic with figures sets it for later topics,
which reuse it until a figures proposal replaces it. Once set, it is
written in `tex/WORKFLOW-project.md`. State the vocabulary once, in the
caption of the topic's first figure, and repeat it in the long form's
header comment. A short form stands alone, so the caption of its first
figure states the vocabulary too (the teaser's, when there is one).

**Where a topic is.** To find a topic's current stage:

1. Read `design_docs/proposals/<topic>-writing.md`: its Kind line (none:
   a design write-up), its Status line, and which Implementation steps
   are ticked.
2. Check which files exist in `tex/shards/<topic>/`.
3. For a related-work topic, check whether `design_docs/reports/<topic>.md`
   exists (stage 6 done).
4. Look for open PRs: `gh pr list --search <topic>`.

When these disagree, ask.

## Known open items

These are not decided; do not decide them in a stage. Each project
records them where it decides them, and lists them, with any of its own,
in `tex/WORKFLOW-project.md`.

- Whether `arxiv-smoke` should fail on `\figureplaceholder`.
- Books without a DOI: a substitute source, or an ISBN source in
  `bibtool` (none met yet). Record any you meet and ask; a related-work
  topic also proposes the `bibtool` task (stage 1).
