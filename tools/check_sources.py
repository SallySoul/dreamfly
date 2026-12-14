#!/usr/bin/env python3
"""Check the `Source:` lines in dreamfly's code against the bibliography.

Every Rust or WGSL function that implements a published technique names
its source in a comment (design_docs/proposals/app-mvp.md, "Sources in the
code"), in one of two forms:

    // Source: https://iquilezles.org/articles/morenoise/
    // Source: <key> https://doi.org/<doi>

This script fails when a `Source:` line names no link; names a key that
is not in tex/bib/dreamfly.bib; names a key whose entry's `url` or `doi`
is not the line's link; or names a link alone that is an entry's `url` or
`doi` (the line must name that entry's key). Links are compared loosely
(`link_id`: scheme, case, `www.`, `dx.`, a fragment and a trailing slash
ignored). It does not fetch links, and it cannot tell whether a function
that needs a `Source:` line lacks one (review does that). Standard library only; runs under macOS's /usr/bin/python3.

    python3 tools/check_sources.py             # check crates/ against the .bib
    python3 tools/check_sources.py -v          # and list every source found
"""

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_BIB = ROOT / "tex" / "bib" / "dreamfly.bib"
DEFAULT_DIRS = [ROOT / "crates"]
SUFFIXES = {".rs", ".wgsl"}

# A comment line holding `Source:`; what follows it is the source.
SOURCE_RE = re.compile(r"^\s*//+!?\s*Source:\s*(?P<rest>.*?)\s*$")
URL_RE = re.compile(r"^https?://\S+$")
# A BibTeX key, as `bibtool` writes them (letters, digits, `:_-.`).
KEY_RE = re.compile(r"^[A-Za-z][A-Za-z0-9:_.\-]*$")
ENTRY_RE = re.compile(r"^\s*@(?P<type>\w+)\s*\{\s*(?P<key>[^,\s]+)\s*,", re.MULTILINE)
# A `url` or `doi` field, braced or quoted, as bibtool writes them.
LINK_FIELD_RE = re.compile(r"^\s*(?P<field>url|doi)\s*=\s*[{\"](?P<value>[^}\"]*)[}\"]", re.MULTILINE | re.IGNORECASE)
SKIP_TYPES = {"string", "preamble", "comment"}


def bib_entries(text):
    """{key: set of link_id} for each entry of a .bib file's text (not
    @string/@preamble/@comment): the ids of its `url` and of its `doi`."""
    matches = [m for m in ENTRY_RE.finditer(text)]
    entries = {}
    for i, m in enumerate(matches):
        if m.group("type").lower() in SKIP_TYPES:
            continue
        body = text[m.end() : matches[i + 1].start() if i + 1 < len(matches) else len(text)]
        links = set()
        for f in LINK_FIELD_RE.finditer(body):
            value = f.group("value").strip()
            if f.group("field").lower() == "doi":
                value = "https://doi.org/" + value
            links.add(link_id(value))
        entries[m.group("key")] = links
    return entries


def bib_keys(text):
    """The entry keys of a .bib file's text (not @string/@preamble/@comment)."""
    return set(bib_entries(text))


def link_id(url):
    """A link reduced for comparison: no scheme, `www.` or fragment, `dx.doi.org`
    as `doi.org`, no trailing slash, lower case (DOIs are case-insensitive;
    the bibliography's URLs and the code's differ only in these)."""
    u = re.sub(r"^https?://", "", url.strip(), flags=re.IGNORECASE).split("#", 1)[0].rstrip("/").lower()
    u = re.sub(r"^www\.", "", u)
    return re.sub(r"^dx\.doi\.org/", "doi.org/", u)


def parse_source(rest):
    """Splits what follows `Source:` into (key or None, url); raises ValueError."""
    parts = rest.split()
    if len(parts) == 1 and URL_RE.match(parts[0]):
        return None, parts[0]
    if len(parts) == 2 and KEY_RE.match(parts[0]) and URL_RE.match(parts[1]):
        return parts[0], parts[1]
    raise ValueError("expected `Source: <url>` or `Source: <key> <url>`, got `Source: %s`" % rest)


def source_files(dirs):
    for d in dirs:
        if d.is_file():
            yield d
            continue
        for path in sorted(d.rglob("*")):
            if path.suffix in SUFFIXES and path.is_file() and "target" not in path.parts:
                yield path


def check(dirs, entries, root=ROOT):
    """Returns (sources, problems): sources as (where, key, url), problems as
    strings. `entries` is `bib_entries`'s {key: link ids}."""
    owner = {}  # link id -> the key whose entry has it
    for key in sorted(entries):
        for link in entries[key]:
            owner.setdefault(link, key)
    sources, problems = [], []
    for path in source_files(dirs):
        try:
            shown = path.relative_to(root)
        except ValueError:
            shown = path
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            m = SOURCE_RE.match(line)
            if not m:
                continue
            where = "%s:%d" % (shown, number)
            try:
                key, url = parse_source(m.group("rest"))
            except ValueError as e:
                problems.append("%s: %s" % (where, e))
                continue
            link = link_id(url)
            if key is None:
                if link in owner:
                    problems.append("%s: the link is `%s`'s; name its key: `Source: %s %s`" % (where, owner[link], owner[link], url))
            elif key not in entries:
                problems.append("%s: key `%s` is not in the bibliography" % (where, key))
            elif entries[key] and link not in entries[key]:
                problems.append("%s: the link is not `%s`'s url or doi" % (where, key))
            sources.append((where, key, url))
    return sources, problems


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("paths", nargs="*", type=Path, help="files or directories (default: crates/)")
    parser.add_argument("--bib", type=Path, default=DEFAULT_BIB, help="bibliography (default: tex/bib/dreamfly.bib)")
    parser.add_argument("-v", "--verbose", action="store_true", help="list every source found")
    args = parser.parse_args(argv)

    try:
        entries = bib_entries(args.bib.read_text(encoding="utf-8"))
    except OSError as e:
        print("check_sources: cannot read %s: %s" % (args.bib, e), file=sys.stderr)
        return 2
    dirs = [p.resolve() for p in args.paths] or [d for d in DEFAULT_DIRS if d.exists()]
    sources, problems = check(dirs, entries)
    if args.verbose:
        for where, key, url in sources:
            print("%s: %s%s" % (where, key + " " if key else "", url))
    for problem in problems:
        print(problem, file=sys.stderr)
    keyed = sum(1 for _, key, _ in sources if key)
    print("check_sources: %d Source: lines (%d with a key, %d with a link that has no entry), %d problem(s)" % (len(sources), keyed, len(sources) - keyed, len(problems)))
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
