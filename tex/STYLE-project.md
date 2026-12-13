# Terms and notation for `dreamfly`

This project's own terms, read with `tex/STYLE.md` (it extends §6 there).
Seeded: the project keeps it, and sync never writes it. None of dreamfly's
own terms is settled yet; the first topic proposes them and the owner
decides. The rules for citing that follow are the owner's (2026-12-13,
`design_docs/proposals/citing-web-sources.md`, Decisions); they extend
`tex/REFERENCES.md` and `tex/AGENTS.md` ("Manual entries").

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

## Kept for the templates

`tex/shards/example*/` use this one; keep it while they do.

- **Orientation**, not "turn" or "side test", for the sign of the
  determinant of three points; in formulas, `\orient` (from
  `preamble/dreamfly-local.sty`), never a bare `\operatorname`.
