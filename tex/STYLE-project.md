# Terms and notation for `dreamfly`

This project's own terms, read with `tex/STYLE.md` (it extends §6 there).
Seeded: the project keeps it, and sync never writes it. dreamfly's own
terms were proposed by the first topic and accepted by the owner (below).
The rules for citing that follow are the owner's (2026-12-13,
`design_docs/proposals/citing-web-sources.md`, Decisions); they extend
`tex/REFERENCES.md` and `tex/AGENTS.md` ("Manual entries").

## Terms and spelling

Accepted by the owner, 2026-12-14 ("Approve, accept all";
`design_docs/proposals/procedural-landscape-writing.md`, Decisions, Q4):

- **Spelling:** US English throughout (color, neighbor, traveled).
- *distance function*; "SDF" in the short form only, defined once.
- *ray marching* for the general method; *sphere tracing* for marching
  by a distance bound.
- *fbm* in prose once "fractional Brownian motion" is defined.
- *height field*, two words.
- The author as *Quilez* in prose; *iq* only as a Shadertoy user name.

## Citing

### Videos: a footnote, never an entry

A video is not a primary source and is never a bibliography entry
(`tex/REFERENCES.md` §1). In dreamfly a relevant video may be noted in
a footnote written by hand, outside `bibtool` (owner, Q10: "A footnote
bypassing bibtool is fine, at least for this project."). When one is,
it takes this form:

```latex
\footnote{Video: \emph{I painted a Landscape with Mathematics}, Inigo
  Quilez on YouTube, 2022,
  \url{https://www.youtube.com/watch?v=BFld4EBO2RE}.}
```

- The form is: `Video:`, the title in `\emph`, the channel, the
  platform, the upload year, and the URL.
- Every field is read from the video's page when the footnote is
  written, never from memory: YouTube's oEmbed
  (`https://www.youtube.com/oembed?url=<video url>&format=json`: title,
  channel) and the page's JSON (upload date) answer scripts
  (`tex/REFERENCES.md` §3). The shard's hand-over names what was read.
- A video on both YouTube and Bilibili is noted by its YouTube copy
  (readable by script, and its title is in English). A video only on
  Bilibili (which refuses scripts) is read in the owner's browser, and a
  title pdfLaTeX cannot set is given translated, in brackets.
- A talk known only as a recording is a video. A talk with slides or
  published notes is cited from those, as `MANUAL=talk`.
- A talk's recording on a host that does not show a channel or upload
  date (GDC Vault, members only) gives, in their place, the speaker,
  their company and the event (owner, 2026-12-14, "Approve, accept all";
  `sally_workflow-issues.md`, issue 42):

  ```latex
  \footnote{Video: \emph{<title>}, Bill Bilodeau (AMD), GDC Vault,
    GDC 2014, \url{https://www.gdcvault.com/play/1020624/...}.}
  ```

### Shadertoy authors: user names, except iq

A Shadertoy shader is cited as a web page whose author is the Shadertoy
user name, braced (`AUTHOR='{lerrain}'`, key `lerrain<year><word>`). The
one exception is iq, whose shaders are cited under his real name (owner,
Q6: "Shader author, prefer shadertoy author in most examples. Really only
iq I think we should tie to his real name."). Any other user is tied to a
real name only if the owner says so; record it here when they do.

### iq's name: one spelling, his own

Every entry by iq (shaders, articles, talks) is written
`AUTHOR='Quilez, Iñigo'`, his own spelling, as his slides print it, even
where a page prints "Inigo" (iquilezles.org's headings and
`<meta name="author">`), so that all his work sorts and prints as one
author (owner, 2026-12-13: "Let's use his own spelling."). The key is
unchanged (`quilez<year><word>`).

### Software authors: "<Project> contributors" by default

When a project's `Cargo.toml` names no authors, or names one that does
not stand for the project (a maintainer of a large project, or the
GitHub organisation `bib-add` falls back to), its author is
"<Project> contributors", braced as an organisation
(`AUTHOR='{gfx-rs contributors}'` for wgpu), unless the owner says
otherwise (owner, 2026-12-13: "When in doubt, a sensible default for
<SoftwareProject> authors is <SoftwareProject Contributors>."). Authors
that `Cargo.toml` gives and that stand for the project are kept as given
(`{The winit contributors}`).

Not every dependency is cited: the report cites the software it
discusses (owner, 2026-12-13: "I don't think we need to include every
software dependency in the pdf file. WGPU sure, but env_logger I'm not
so sure."). Which ones it discusses is decided per dependency, by the
owner: so far wgpu, winit and egui (owner, 2026-12-13: "Yes, they
stand").

### Demoscene authors: the handle as the work shows it

A demoscene work (a demo's slides, a production) is cited under the
author's handle, written as the work shows it and braced
(`AUTHOR='{Seven/Fulcrum}'`, handle and group, as the slides' title
page prints it; key `sevenfulcrum<year><word>`), not tied to a real
name unless the owner says so (owner, 2026-12-13: "Sounds good.").

## Kept for the templates

`tex/shards/example*/` use this one; keep it while they do.

- **Orientation**, not "turn" or "side test", for the sign of the
  determinant of three points; in formulas, `\orient` (from
  `preamble/dreamfly-local.sty`), never a bare `\operatorname`.
