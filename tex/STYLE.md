<!-- Managed by sally_workflow (https://github.com/SallySoul/sally_workflow): do not edit it here; change it there and run tools/workflow/sync.py. -->
# Prose style for `tex/`

Rules for all prose in shards and documents. This is a trial: revise it as
real writing shows what helps. The project's own terms and notation, if it
has settled any, are in `tex/STYLE-project.md`, which extends §6 below.

## 1. Defaults

- Active voice.
- "We" for the authors.
- One idea per sentence.
- Present tense for what the method does; past tense for what an experiment
  did.
- Numbers with units through `siunitx`: `\SI{0.5}{\milli\second}`,
  `\num{1e6}`.

## 2. No throat-clearing

- No "In this section, we…" openers.
- No restating the previous section.
- No closing summaries of a shard.

## 3. The cutting pass

Mandatory, and the last step of every edit. Reread each sentence and delete
every word that does not change the meaning. Checklist:

- **Filler:** *basically, actually, really, very, quite, clearly, simply,
  just, note that, it is important to note that, the fact that*.
- **Wordy phrases:** *in order to* → *to*; *due to the fact that* →
  *because*; *is able to* → *can*; *a number of* → *several* or the number;
  *each and every* → *each*.
- **Nominalisations:** *perform an insertion of* → *insert*.
- **Hedges stacked on hedges:** keep at most one, and only if true.
- **Repetition:** sentences that repeat a figure caption or the previous
  paragraph.

## 4. Before / after

> **Before (65 words).** In this section, we will basically describe the
> way in which the Delaunay triangulation is actually rebuilt at each and
> every timestep. It is important to note that this is done in order to
> ensure that the mesh remains valid, due to the fact that the generating
> points are able to move a significant distance relative to one another
> during the course of a step.
>
> **After (17 words).** We rebuild the Delaunay triangulation every
> timestep, because generating points can move far enough to invalidate it.

## 5. Precision over brevity

Cutting never removes a condition, a unit, a citation or a caveat that is
true. If a shorter sentence says less, keep the longer one.

## 6. Terms and citations

- Set a term in `\emph` where it is defined, once; use it plainly after.
- `\citet{key}` when the authors are the subject ("\citet{x} prove…");
  `\citep{key}` at the end of the claim it supports.
- Every result stated cites where it is proved. A result stated without a
  citation (elementary, or no source found) says so in a `%` comment
  beside it.
- Say nothing about another work beyond what was read from it
  (REFERENCES.md §1).
- No performance claims or numbers that were not measured.

A project's own terms and notation (spelling, names, symbols, how a remark
on the project is headed) are in `tex/STYLE-project.md` when it has one,
seeded and kept by the project. They apply to every topic, as this file
does.

## 7. Short forms

- Compress the approved long form; add no claim or citation it lacks.
- Keep each citation attached to the claim it supports.
- A figure shows nothing the long form does not state.
- Cut whole subjects before cutting conditions or caveats from the ones
  kept (§5).

## 8. chktex idioms

- `\@.` after an all-caps word that ends a sentence, as in
  `API\@.` or `3D\@.`.
- A `\label` on the same line as its `\section` or `\subsection`.
- No `--` between names; write them with "and": "Smith and Jones".
- No word directly after `)`; rewrite words such as `(sub)domain`.
- To silence one line, `% chktex N` with a reason (AGENTS.md).
