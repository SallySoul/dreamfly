#!/usr/bin/env python3
"""Check the `Source:` lines in dreamfly's code against the bibliography.

Every Rust or WGSL function that implements a published technique names
its source in a comment (design_docs/proposals/app-mvp.md, "Sources in the
code"), in one of two forms:

    // Source: https://iquilezles.org/articles/morenoise/
    // Source: <key> https://doi.org/<doi>

This script fails when a `Source:` line names no link, or names a key that
is not in tex/bib/dreamfly.bib. It does not fetch links, and it cannot
tell whether a function that needs a `Source:` line lacks one (review
does that). Standard library only; runs under macOS's /usr/bin/python3.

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


def bib_keys(text):
    """The entry keys of a .bib file's text (not @string/@preamble/@comment)."""
    skip = {"string", "preamble", "comment"}
    return {m.group("key") for m in ENTRY_RE.finditer(text) if m.group("type").lower() not in skip}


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


def check(dirs, keys, root=ROOT):
    """Returns (sources, problems): sources as (where, key, url), problems as strings."""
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
            if key is not None and key not in keys:
                problems.append("%s: key `%s` is not in the bibliography" % (where, key))
            sources.append((where, key, url))
    return sources, problems


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("paths", nargs="*", type=Path, help="files or directories (default: crates/)")
    parser.add_argument("--bib", type=Path, default=DEFAULT_BIB, help="bibliography (default: tex/bib/dreamfly.bib)")
    parser.add_argument("-v", "--verbose", action="store_true", help="list every source found")
    args = parser.parse_args(argv)

    try:
        keys = bib_keys(args.bib.read_text(encoding="utf-8"))
    except OSError as e:
        print("check_sources: cannot read %s: %s" % (args.bib, e), file=sys.stderr)
        return 2
    dirs = [p.resolve() for p in args.paths] or [d for d in DEFAULT_DIRS if d.exists()]
    sources, problems = check(dirs, keys)
    if args.verbose:
        for where, key, url in sources:
            print("%s: %s%s" % (where, key + " " if key else "", url))
    for problem in problems:
        print(problem, file=sys.stderr)
    keyed = sum(1 for _, key, _ in sources if key)
    print("check_sources: %d Source: lines (%d with a key), %d problem(s)" % (len(sources), keyed, len(problems)))
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
