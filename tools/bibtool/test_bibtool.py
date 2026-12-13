# Managed by sally_workflow (https://github.com/SallySoul/sally_workflow):
# do not edit it here; change it there and run tools/workflow/sync.py.
"""Unit tests for bibtool. No network: fetches go through a stub, and
nothing here opens a socket (setUpModule makes urlopen fail the test).

Run from a project's root:  /usr/bin/python3 -m unittest discover tools/bibtool
(in sally_workflow:         /usr/bin/python3 -m unittest discover)

The tests run with bibtool's default settings, whatever the project's
workflow.json says (setUpModule), so they pass the same in every project;
ProjectConfigTest checks the project's own settings, and ConfigTest how
they are read.

fixtures/doi-*.bib and fixtures/arxiv-*.bib are real responses from doi.org
and arxiv.org, saved as fetched. fixtures/github-*.json are real GitHub REST
API responses for https://github.com/dnelson/arepo (repository, head commit
of its default branch, owner), and fixtures/cff-*.cff real CITATION.cff
files (matplotlib/matplotlib and citation-file-format/citation-file-format,
default branch), all saved as fetched on 2026-12-04.
fixtures/gitlab-*.json are real GitLab REST API (v4) responses from FAU's
i10git.cs.fau.de for pycodegen/pystencils and pycodegen/lbmpy (project,
head commit of the default branch), and fixtures/cff-pystencils.cff the
CITATION.cff of pystencils at that commit (lbmpy has none: HTTP 404), saved
as fetched on 2026-12-08. The DOI fixtures for
devillers2002, blandford2005, guibas1985, rycroft2009, pakmor2015 and
marot2018 are the Crossref quirks that the case, punctuation, --title,
refresh and print-date tests cover (all-caps fields, a title cut short at
the source, a space left before a colon, an online date a year before the
print issue); celik2008 and tang1995 (saved 2026-12-05) are the records
with no author or title and with a Unicode-maths title that the --pdf
tests cover. fixtures/csl-*.json are doi.org's CSL JSON for the same
records (Accept: application/vnd.citationstyles.csl+json), saved as
fetched on 2026-12-04. The software tests serve a CFF fixture as if it were AREPO's CITATION.cff, to exercise each
source-order case. Saved as fetched on 2026-12-08:
doi-jiawei1981complexity.bib and csl-jiawei1981complexity.json (Hong and
Kung's STOC 1981 paper, whose Crossref record swaps Hong Jia-Wei's names),
pmlr-v306-afshani26a.html (a PMLR paper page, with its BibTeX block) and
handle-2152-3170.json (the Handle System's REST API answer for a UT Austin
thesis handle). Saved as fetched on 2026-12-13: wayback-available-*.json,
the Internet Archive's availability API answers for an iquilezles.org
article and a Shadertoy page (a snapshot with status 200 each) and for a
made-up page (none); and, for --tag and Cargo.toml, GitHub's answers for
gfx-rs/wgpu at tag v31.0.1 and Lokathor/bytemuck at tag v1.25.2
(github-repo-*, github-ref-* for /git/ref/tags/<tag>, github-commit-*-<tag>
for /commits/<tag>, github-user-gfx-rs.json), gitlab.com's for
tspiteri/rug at tag v1.30.0 (gitlab-project-*, gitlab-tag-*), and the
Cargo.toml files at those commits (cargo-wgpu-root.toml, cargo-wgpu.toml
for wgpu/Cargo.toml, cargo-bytemuck.toml, cargo-rug.toml), saved as
fetched with bibtool's default user agent. Entries, CFF and TOML text
written inline below are made up
(authors "Testauthor" and the like) and exist only to exercise the code.
"""

import contextlib
import importlib.util
import io
import json
import os
import subprocess
import sys
import tempfile
import unittest
import urllib.error
import urllib.parse
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURES = os.path.join(HERE, "fixtures")

# bibtool.py beside this file, by path: in sally_workflow the directory is
# itself a package named bibtool.
_spec = importlib.util.spec_from_file_location("bibtool_under_test",
                                               os.path.join(HERE, "bibtool.py"))
bibtool = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(bibtool)


def fixture(name):
    with open(os.path.join(FIXTURES, name), encoding="utf-8") as f:
        return f.read()


def entry(author="Testauthor, Ann", year="2020", title="A Method for Things", key="k", **extra):
    fields = [("author", "{%s}" % author), ("title", "{%s}" % title), ("year", "{%s}" % year)]
    fields += [(k, "{%s}" % v) for k, v in extra.items()]
    return bibtool.Entry("article", key, fields)


def bib_of(*entries):
    """A parsed bib file holding `entries`, as if read from disk."""
    return bibtool.parse("\n\n".join(e.text() for e in entries) + "\n")


_URLOPEN = urllib.request.urlopen


def _no_network(*args, **kwargs):
    raise AssertionError("a test tried to open a connection: serve it from a stub")


def setUpModule():
    bibtool.configure({})
    urllib.request.urlopen = _no_network  # no test reaches the network


def tearDownModule():
    urllib.request.urlopen = _URLOPEN
    bibtool.configure()


@contextlib.contextmanager
def configured(**settings):
    """Run with these settings (read_config's form), then the defaults."""
    bibtool.configure(settings)
    try:
        yield
    finally:
        bibtool.configure({})


def doi_responses(doi, name):
    """Stub responses for a DOI: its BibTeX fixture doi-<name>.bib and the
    same record's CSL JSON, csl-<name>.json."""
    url = "https://doi.org/" + doi
    return {url: fixture("doi-%s.bib" % name),
            (url, bibtool.CSL_JSON): fixture("csl-%s.json" % name)}


class ConvertStructureTest(unittest.TestCase):
    """Conversions that depend on more than one field, or on name syntax."""

    def test_inbook_with_booktitle(self):
        e = entry(booktitle="Things 2020")
        e.entry_type = "inbook"
        self.assertEqual(bibtool.convert_entry(e), [("type", "@inbook", "@incollection")])
        self.assertEqual(e.entry_type, "incollection")
        e = entry()
        e.entry_type = "inbook"  # no booktitle: the title is the book's
        self.assertEqual(bibtool.convert_entry(e), [])

    def test_booktitle_repeats_series(self):
        e = entry(series="SODA \u201906", booktitle="Proceedings of Things  - SODA \u201906")
        bibtool.convert_entry(e)
        self.assertEqual(e.value("booktitle"), "Proceedings of Things")
        self.assertEqual(e.value("series"), "SODA \u201906")
        e = entry(series="SC \u201911", booktitle="Proceedings of Things - SODA \u201906")
        self.assertEqual(bibtool.convert_entry(e), [])

    def test_venue_names(self):
        for got, want in (
                ("Proceedings of the twenty-third annual ACM symposium on Theory of computing",
                 "Proceedings of the Twenty-Third Annual ACM Symposium on Theory of Computing"),
                ("2008 SC - International Conference (Cat. No.99CB37039) \\& things",
                 "2008 SC - International Conference (Cat. No.99CB37039) \\& Things")):
            e = entry(booktitle=got)
            bibtool.convert_entry(e)
            self.assertEqual(e.value("booktitle"), want)
        for got, want in (("SPAA00", "SPAA \u201900"), ("SPAA 10", "SPAA \u201910"),
                          ("ICS'15", "ICS \u201915"), ("ICS\u203215", "ICS \u201915"),
                          ("PPoPP \u201924", "PPoPP \u201924"), ("ASPLOS-IV", "ASPLOS-IV"),
                          ("19MEOS", "19MEOS")):
            e = entry(series=got, collection=got)
            bibtool.convert_entry(e)
            self.assertEqual((e.value("series"), e.value("collection")), (want, want))

    def test_corrections(self):
        table = {"10.1/x": [("author", "Wrong, Ann", "Right, Ann", "test"),
                            ("pages", None, "e1", "test")]}
        e = entry(author="Wrong, Ann", doi="10.1/X")
        bibtool.apply_corrections(e, corrections=table)
        self.assertEqual((e.value("author"), e.value("pages")), ("Right, Ann", "e1"))
        bibtool.apply_corrections(e, corrections=table)  # nothing left to do
        with self.assertRaises(bibtool.BibError):  # the source changed
            bibtool.apply_corrections(entry(author="Other, Ann", doi="10.1/x"), corrections=table)

    def test_initial_after_stray_comma(self):
        e = entry(author="Aggarwal, Alok and Vitter, Jeffrey,S.")
        bibtool.convert_entry(e)
        self.assertEqual(e.value("author"), "Aggarwal, Alok and Vitter, Jeffrey S.")
        for same in ("King, Jr., M. L.", "King, Jr.,M.", "Doe, III,J.", "Kung, H. T.",
                     "{Group, The,X.}"):
            e = entry(author=same)
            self.assertEqual(bibtool.convert_entry(e), [], same)


class StubFetcher(object):
    """Serves `responses` by (URL, Accept), else by URL; a None response is
    an HTTP 404."""

    def __init__(self, responses):
        self.responses = responses
        self.urls = []

    def __call__(self, url, accept):
        self.urls.append((url, accept))
        r = self.responses.get((url, accept), self.responses.get(url))
        if r is None:
            raise bibtool.NotFound("fetching %s failed: HTTP 404 Not Found" % url)
        return r


class FoldTest(unittest.TestCase):
    def test_accents(self):
        self.assertEqual(bibtool.fold("Müller"), "muller")
        self.assertEqual(bibtool.fold("Gödel Erdős Čech"), "godel erdos cech")

    def test_letters_that_do_not_decompose(self):
        self.assertEqual(bibtool.fold("Weiß"), "weiss")
        self.assertEqual(bibtool.fold("Søren"), "soren")
        self.assertEqual(bibtool.fold("Łukasiewicz"), "lukasiewicz")
        self.assertEqual(bibtool.fold("Đoković"), "dokovic")
        self.assertEqual(bibtool.fold("Ærø"), "aero")

    def test_latex_accents_and_letters(self):
        self.assertEqual(bibtool.fold(r'M{\"u}ller'), "muller")
        self.assertEqual(bibtool.fold(r"Erd{\H{o}}s"), "erdos")
        self.assertEqual(bibtool.fold(r"Wei{\ss}"), "weiss")
        self.assertEqual(bibtool.fold(r"{\L}ukasiewicz"), "lukasiewicz")
        self.assertEqual(bibtool.fold(r"S{\o}ren"), "soren")
        self.assertEqual(bibtool.fold(r"Fran\c{c}ois"), "francois")


class KeyTest(unittest.TestCase):
    def test_simple(self):
        e = entry(author="Testauthor, Ann", year="2020", title="A Method for Things")
        self.assertEqual(bibtool.derive_key(e), "testauthor2020method")

    def test_first_last_order_and_several_authors(self):
        e = entry(author="Ann Testauthor and Bob Other", title="Fast Things")
        self.assertEqual(bibtool.derive_key(e), "testauthor2020fast")

    def test_hyphen_apostrophe_accent(self):
        e = entry(author="Müller-Lüdenscheidt, Hans", title="Things")
        self.assertEqual(bibtool.derive_key(e), "mullerludenscheidt2020things")
        e = entry(author="O'Testauthor, Ann", title="Things")
        self.assertEqual(bibtool.derive_key(e), "otestauthor2020things")

    def test_braced_family_name(self):
        e = entry(author="{van der Testauthor}, Ann", title="Things")
        self.assertEqual(bibtool.derive_key(e), "vandertestauthor2020things")
        e = entry(author="Ann {Test Author}", title="Things")
        self.assertEqual(bibtool.derive_key(e), "testauthor2020things")

    def test_stop_words_and_single_letters(self):
        self.assertEqual(bibtool.key_word("The Use of a Mesh"), "use")
        self.assertEqual(bibtool.key_word("On the Theory of Meshes"), "theory")
        self.assertEqual(bibtool.key_word("And Yet: Meshes"), "meshes")
        self.assertEqual(bibtool.key_word("<i>E pur si muove:</i> moving meshes"), "pur")
        self.assertEqual(bibtool.key_word(r"\emph{E pur si muove:} moving"), "pur")

    def test_title_word_accent_and_hyphen(self):
        self.assertEqual(bibtool.key_word("Über-schnelle Netze"), "uber")

    def test_year_from_field(self):
        e = entry(year="Oct. 1997")
        self.assertEqual(bibtool.key_year(e), "1997")

    def test_surname_override(self):
        e = entry(author="Richard Shewchuk, Jonathan", year="1997", title="Adaptive Precision")
        self.assertEqual(bibtool.derive_key(e), "richardshewchuk1997adaptive")
        self.assertEqual(bibtool.derive_key(e, surname="shewchuk"), "shewchuk1997adaptive")
        with self.assertRaises(bibtool.BibError):
            bibtool.derive_key(e, surname="jonathan")

    def test_key_ok(self):
        e = entry(author="Richard Shewchuk, Jonathan", year="1997", title="Adaptive Precision")
        for k in ("richardshewchuk1997adaptive", "shewchuk1997adaptive", "shewchuk1997adaptiveb"):
            e.key = k
            self.assertTrue(bibtool.key_ok(e), k)
        for k in ("jonathan1997adaptive", "shewchuk1998adaptive", "shewchuk1997precision",
                  "shewchuk1997adaptivea", "Shewchuk1997adaptive", "hewchuk1997adaptive"):
            e.key = k
            self.assertFalse(bibtool.key_ok(e), k)

    def test_clash_suffix(self):
        self.assertEqual(bibtool.unique_key("x2020y", set()), "x2020y")
        self.assertEqual(bibtool.unique_key("x2020y", {"x2020y"}), "x2020yb")
        self.assertEqual(bibtool.unique_key("x2020y", {"x2020y", "x2020yb"}), "x2020yc")


class ParseTest(unittest.TestCase):
    def test_crossref_response(self):
        e = bibtool.parse_one(fixture("doi-shewchuk1997.bib"))
        self.assertEqual(e.entry_type, "article")
        self.assertEqual(e.key, "Richard_Shewchuk_1997")
        self.assertEqual(e.value("doi"), "10.1007/pl00009321")
        self.assertEqual(e.get("month"), "Oct")
        self.assertEqual(e.value("pages"), "305–363")
        self.assertEqual(e.value("author"), "Richard Shewchuk, Jonathan")

    def test_multiline_value(self):
        e = bibtool.parse_one(fixture("doi-springel2010.bib"))
        self.assertIn("Galilean-invariant", e.value("title"))
        self.assertEqual(e.value("volume"), "401")

    def test_arxiv_response(self):
        e = bibtool.parse_one(fixture("arxiv-0901.4107.bib"))
        self.assertEqual(bibtool.entry_arxiv(e), "0901.4107")
        self.assertEqual(bibtool.entry_doi(e), "10.1111/j.1365-2966.2009.15715.x")

    def test_nested_braces_quotes_and_concatenation(self):
        text = '@book{k1,\n  title = {The {B}ig {\\"U}ber {Book}},\n  note = "a {"} b" # " c",\n  year = 2001\n}\n'
        e = bibtool.parse(text).entries[0]
        self.assertEqual(e.value("title"), 'The {B}ig {\\"U}ber {Book}')
        self.assertEqual(e.get("note"), '"a {"} b" # " c"')
        self.assertEqual(e.get("year"), "2001")

    def test_round_trip_keeps_text(self):
        text = "% header comment\n\n@article{a2020x,\n   odd   =  {spacing} ,\n}\n\n@misc{b2020y, url={u}}\n"
        bib = bibtool.parse(text)
        self.assertEqual([e.key for e in bib.entries], ["a2020x", "b2020y"])
        self.assertEqual(bib.text(), text)

    def test_stray_text_between_entries(self):
        bib = bibtool.parse("@misc{a, url={u}}\nstray words\n@misc{b, url={u}}\n")
        self.assertEqual(len(bib.stray), 1)

    def test_errors(self):
        for bad in ("@article{k, title = {open", "@article{k title={x}}", "@string{x = {y}}"):
            with self.assertRaises(bibtool.BibError, msg=bad):
                bibtool.parse(bad)


class ConvertTest(unittest.TestCase):
    def test_entities_and_ampersand(self):
        self.assertEqual(bibtool.convert_value("{Discrete &amp; Computational Geometry}"),
                         r"{Discrete \& Computational Geometry}")

    def test_primes(self):
        self.assertEqual(bibtool.convert_value("{ICS\u203215}"), "{ICS'15}")
        self.assertEqual(bibtool.convert_value("{ICS&#8242;15, 5\u2033}"), "{ICS'15, 5''}")
        e = entry(series="ICS\u203215", doi="10.1/x\u2032")
        self.assertEqual(bibtool.convert_entry(e),
                         [("series", "{ICS\u203215}", "{ICS \u201915}")])

    def test_already_escaped_kept(self):
        self.assertEqual(bibtool.convert_value(r"{A \& B, 5\%}"), r"{A \& B, 5\%}")

    def test_tags_and_whitespace(self):
        self.assertEqual(bibtool.convert_value("{<i>E pur si muove:</i>\n      Galilean}"),
                         r"{\emph{E pur si muove:} Galilean}")
        self.assertEqual(bibtool.convert_value("{H<sub>2</sub>O and x<sup>2</sup>}"),
                         r"{H\textsubscript{2}O and x\textsuperscript{2}}")
        self.assertEqual(bibtool.convert_value("{<i>a <b>b</b></i>}"), r"{\emph{a \textbf{b}}}")

    def test_month_names(self):
        self.assertEqual(bibtool.convert_month("June"), "jun")
        self.assertEqual(bibtool.convert_month("SEPT"), "sep")
        self.assertEqual(bibtool.convert_month("Jan"), "Jan")  # already a macro
        self.assertEqual(bibtool.convert_month("{June}"), "{June}")  # text, not a macro
        self.assertEqual(bibtool.convert_month("6"), "6")
        e = bibtool.Entry("article", "k", [("month", "June"), ("year", "2020")])
        self.assertEqual(bibtool.convert_entry(e), [("month", "June", "jun")])
        self.assertEqual(e.get("month"), "jun")

    def test_month_problem(self):
        for ok in ("jan", "Oct", "6", "{June}", '"June"'):
            e = bibtool.Entry("article", "k", [("month", ok)])
            self.assertIsNone(bibtool.month_problem(e), ok)
        e = bibtool.Entry("article", "k", [("month", "June")])
        self.assertIn("not a BibTeX month macro", bibtool.month_problem(e))

    def test_bare_values_untouched(self):
        self.assertEqual(bibtool.convert_value("Oct"), "Oct")

    def test_identifier_fields_untouched(self):
        e = entry(url="https://x.org/?a=1&amp;b=2", journal="A &amp; B")
        changes = bibtool.convert_entry(e)
        self.assertEqual([c[0] for c in changes], ["journal"])
        self.assertEqual(e.value("url"), "https://x.org/?a=1&amp;b=2")

    def test_unknown_tag_left_for_check(self):
        e = entry(title="A <span>thing</span>")
        bibtool.convert_entry(e)
        self.assertTrue(bibtool.markup_problems(e))


class CaseTest(unittest.TestCase):
    def test_title_case(self):
        nc = bibtool.normalize_case
        self.assertEqual(nc("title", "{WALKING IN A TRIANGULATION}"), "{Walking in a Triangulation}")
        self.assertEqual(nc("title", "{THE N-BODY PROBLEM: A STUDY, PART II}"),
                         "{The N-Body Problem: A Study, Part II}")
        self.assertEqual(nc("title", "{MESHES IN 3D WITH \\textsc{VORO++} OF}"),
                         "{Meshes in 3D with \\textsc{VORO++} Of}")  # last word capitalised
        self.assertEqual(nc("booktitle", '"PROC. OF THE TEST"'), '"Proc. of the Test"')

    def test_acronyms_become_words(self):
        # Documented limit: an all-caps title cannot tell an acronym from a word.
        self.assertEqual(bibtool.normalize_case("title", "{GPU MESHING}"), "{Gpu Meshing}")

    def test_left_alone(self):
        nc = bibtool.normalize_case
        for raw in ("{A Method for GPU Meshing}", "{VORO++}", "{PART A}", "{GPU}", "2020"):
            self.assertEqual(nc("title", raw), raw)
        self.assertEqual(nc("journal", "{IJFCS}"), "{IJFCS}")
        self.assertEqual(nc("journal", "{THE JOURNAL OF THINGS}"), "{THE JOURNAL OF THINGS}")

    def test_names(self):
        nc = bibtool.normalize_case
        self.assertEqual(nc("author", "{TESTAUTHOR, ANN B. and O'OTHER, JEAN-LUC}"),
                         "{Testauthor, Ann B. and O'Other, Jean-Luc}")
        self.assertEqual(nc("author", "{LI, X}"), "{Li, X}")
        self.assertEqual(nc("editor", "{DON'T, BOB}"), "{Don't, Bob}")
        # Any lower-case letter in the field: left alone, all of it.
        self.assertEqual(nc("author", "{Li, X and SMITH, J}"), "{Li, X and SMITH, J}")
        self.assertEqual(nc("author", "{X, Y}"), "{X, Y}")

    def test_world_scientific_fixture(self):
        e = bibtool.parse_one(fixture("doi-blandford2005compact.bib"))
        changes = dict((c[0], c[2]) for c in bibtool.convert_entry(e))
        self.assertEqual(changes["title"],
                         "{Compact Representations of Simplicial Meshes in Two and Three Dimensions}")
        self.assertEqual(changes["author"], "{Blandford, Daniel K. and Blelloch, Guy E. and "
                                            "Cardoze, David E. and Kadow, Clemens}")
        self.assertEqual(changes["journal"],
                         r"{International Journal of Computational Geometry \& Applications}")


class PunctuationTest(unittest.TestCase):
    def test_space_before_punctuation_after_tag(self):
        cv = bibtool.convert_value
        self.assertEqual(cv("{<scp>VORO++</scp>\n                    : A library}"),
                         r"{\textsc{VORO++}: A library}")
        self.assertEqual(cv("{(<i>N</i> )}"), r"{(\emph{N})}")
        self.assertEqual(cv("{<i>a</i> , b}"), r"{\emph{a}, b}")
        # Only after a converted tag: other spaces before a colon are kept.
        self.assertEqual(cv("{Le maillage : une étude}"), "{Le maillage : une étude}")
        self.assertEqual(cv("{<i>E pur si muove:</i>\n Galilean}"), r"{\emph{E pur si muove:} Galilean}")

    def test_rycroft_fixture(self):
        bib = bibtool.BibFile("", [], [])
        key = bibtool.add_entry(bib, bibtool.parse_one(fixture("doi-rycroft2009voro.bib")))
        self.assertEqual(key, "rycroft2009voro")
        self.assertEqual(bib.entries[0].value("title"),
                         r"\textsc{VORO++}: A three-dimensional Voronoi cell library in C++")


class TitleOverrideTest(unittest.TestCase):
    def guibas(self):
        return bibtool.parse_one(fixture("doi-guibas1985primitives.bib"))

    def test_completes_cut_short_title(self):
        bib = bibtool.BibFile("", [], [])
        log = []
        full = ("Primitives for the manipulation of general subdivisions and the computation of "
                "Voronoi diagrams")  # test input exercising the prefix rule
        key = bibtool.add_entry(bib, self.guibas(), title=full, log=log.append)
        self.assertEqual(key, "guibas1985primitives")
        self.assertEqual(bib.entries[0].value("title"), full)
        self.assertTrue(any("--title" in m and "fetched" in m for m in log))

    def test_case_and_braces_allowed(self):
        e = bibtool.parse_one(fixture("doi-devillers2002walking.bib"))
        bibtool.convert_entry(e)
        bibtool.apply_title(e, "Walking in a {T}riangulation")
        self.assertEqual(e.value("title"), "Walking in a {T}riangulation")

    def test_refuses_other_words(self):
        for bad in ("Primitives for the manipulation of general subdivisions",  # shorter
                    "Primitives for manipulating general subdivisions and the computation of "
                    "Voronoi diagrams",  # different words
                    "Some Primitives for the manipulation of general subdivisions and the "
                    "computation of Voronoi",  # word added in front
                    "Primitives <i>for</i> the manipulation", "Unbalanced {title", ""):
            with self.assertRaises(bibtool.BibError, msg=bad):
                bibtool.apply_title(self.guibas(), bad)

    def test_refused_for_url_and_leaves_bib_unchanged(self):
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            rc = bibtool.main(["add", "--url", "https://github.com/a/b", "--title", "X",
                               "--bib", os.devnull])
        self.assertEqual(rc, 1)
        self.assertIn("--title is only for --doi, --arxiv and a PMLR --url", err.getvalue())
        bib = bibtool.BibFile("", [], [])
        with self.assertRaises(bibtool.BibError):
            bibtool.add_entry(bib, self.guibas(), title="Other words entirely")
        self.assertEqual(bib.entries, [])


class RefreshTest(unittest.TestCase):
    def setUp(self):
        r = {"https://arxiv.org/bibtex/0901.4107": fixture("arxiv-0901.4107.bib")}
        for doi, name in (("10.1142/s0129054102001047", "devillers2002walking"),
                          ("10.1145/282918.282923", "guibas1985primitives"),
                          ("10.1093/mnras/stv2380", "pakmor2015improving"),
                          ("10.1002/nme.5987", "marot2018one"),
                          ("10.1007/pl00009321", "shewchuk1997"),
                          ("10.1111/j.1365-2966.2009.15715.x", "springel2010")):
            r.update(doi_responses(doi, name))
        self.fetcher = StubFetcher(r)
        self.log = []

    def added(self, doi, **kw):
        """A bib holding `doi` as `add` wrote it before this change: fetched,
        with only the markup conversions (no case conversion)."""
        e = bibtool.fetch_doi(doi, self.fetcher)
        changes = bibtool.convert_entry(e)
        for name, old, new in changes:
            if name in ("title", "author"):
                e.fields = [(n, old if n == name else v) for n, v in e.fields]
        e.key = bibtool.derive_key(e, kw.get("surname"))
        return bibtool.parse(bibtool.BibFile("", [e], []).text())

    def refresh(self, bib, key, **kw):
        return bibtool.refresh_entry(bib, key, self.fetcher, log=self.log.append, **kw)

    def test_refresh_applies_case(self):
        bib = self.added("10.1142/S0129054102001047")
        self.assertEqual(bib.entries[0].value("author"),
                         "DEVILLERS, OLIVIER and PION, SYLVAIN and TEILLAUD, MONIQUE")
        self.assertEqual(self.refresh(bib, "devillers2002walking"), "devillers2002walking")
        e = bibtool.parse(bib.text()).entries[0]
        self.assertEqual(e.value("title"), "Walking in a Triangulation")
        self.assertEqual(e.value("author"), "Devillers, Olivier and Pion, Sylvain and Teillaud, Monique")
        self.assertTrue(any("was: {WALKING IN A TRIANGULATION}" in m for m in self.log))
        self.assertEqual(bibtool.check_bib(bibtool.parse(bib.text())), [])

    def test_refresh_unchanged_and_sorted_in_place(self):
        bib = bibtool.BibFile("", [], [])
        for d in ("10.1111/j.1365-2966.2009.15715.x", "10.1093/mnras/stv2380"):
            bibtool.add_entry(bib, bibtool.fetch_doi(d, self.fetcher))
        before = bib.text()
        self.assertEqual(self.refresh(bib, "pakmor2016improving"), "pakmor2016improving")
        self.assertEqual(bib.text(), before)
        self.assertIn("no field changed", self.log)

    def test_refresh_keeps_surname_choice(self):
        bib = bibtool.BibFile("", [], [])
        bibtool.add_entry(bib, bibtool.fetch_doi("10.1007/PL00009321", self.fetcher), surname="shewchuk")
        self.assertEqual(self.refresh(bib, "shewchuk1997adaptive"), "shewchuk1997adaptive")

    def test_refresh_keeps_longer_title(self):
        bib = bibtool.BibFile("", [], [])
        full = ("Primitives for the manipulation of general subdivisions and the computation of "
                "Voronoi diagrams")  # test input, as an owner's --title
        bibtool.add_entry(bib, bibtool.fetch_doi("10.1145/282918.282923", self.fetcher), title=full)
        self.refresh(bib, "guibas1985primitives")
        self.assertEqual(bib.entries[0].value("title"), full)
        self.assertTrue(any("cut-short" in m for m in self.log))

    def test_refresh_refuses_key_change_unless_rekey(self):
        e = bibtool.fetch_doi("10.1093/mnras/stv2380", self.fetcher)
        bibtool.convert_entry(e)
        e.fields = [(n, "{2014}" if n == "year" else v) for n, v in e.fields]  # made-up old year
        e.key = "pakmor2014improving"
        bib = bibtool.parse(bibtool.BibFile("", [e], []).text())
        cites = lambda k: ["shards/x/long.tex"] if k == "pakmor2014improving" else []
        with self.assertRaises(bibtool.BibError) as cm:
            self.refresh(bib, "pakmor2014improving", citing=cites)
        self.assertIn("pakmor2014improving to pakmor2016improving", str(cm.exception))
        self.assertIn("shards/x/long.tex", str(cm.exception))
        self.assertEqual(bib.entries[0].key, "pakmor2014improving")
        self.assertEqual(self.refresh(bib, "pakmor2014improving", rekey=True, citing=cites),
                         "pakmor2016improving")
        self.assertEqual([x.key for x in bib.entries], ["pakmor2016improving"])

    def test_refresh_grandfathered_key_kept(self):
        bib = self.added("10.1142/S0129054102001047")
        bib = bibtool.parse(bib.text().replace("devillers2002walking", "dpt2002"))
        self.assertEqual(self.refresh(bib, "dpt2002", grandfathered={"dpt2002"}), "dpt2002")

    def test_refresh_software_drops_repeated_url(self):
        url = "https://github.com/testowner/thing"
        e = bibtool.Entry("misc", "testauthor2020thing", [
            ("author", "{Testauthor, Ann}"), ("title", "{thing}"), ("year", "{2020}"),
            ("howpublished", "{\\url{%s}}" % url), ("url", "{%s}" % url),
            ("note", "{Commit %s, 2020-01-01}" % ("0123abcd" * 5))])
        bib = bib_of(e)
        self.assertEqual(self.refresh(bib, e.key), e.key)
        self.assertEqual(bibtool.parse(bib.text()).entries[0].fields,
                         [f for f in e.fields if f[0] != "howpublished"])
        with self.assertRaises(bibtool.BibError):  # nothing left to do: the pin stays
            self.refresh(bib, e.key)

    def test_refresh_arxiv_entry(self):
        arx = bibtool.parse_one(fixture("arxiv-0901.4107.bib"))
        arx.fields = [f for f in arx.fields if f[0].lower() != "doi"]
        bibtool.convert_entry(arx)
        arx.key = bibtool.derive_key(arx)
        bib = bibtool.parse(bibtool.BibFile("", [arx], []).text())
        key = self.refresh(bib, arx.key, rekey=True)
        self.assertEqual(bibtool.entry_doi(bib.entries[0]), "10.1111/j.1365-2966.2009.15715.x")
        self.assertEqual(key, "springel2010pur")

    def test_refresh_refusals(self):
        bib = bib_of(entry(author="Gamma, C", title="Meshes", key="gamma2020meshes", url="https://g"))
        with self.assertRaises(bibtool.BibError):
            self.refresh(bib, "nosuchkey")
        with self.assertRaises(bibtool.BibError) as cm:
            self.refresh(bib, "gamma2020meshes")
        self.assertIn("software", str(cm.exception))

    def test_add_duplicate_names_refresh(self):
        bib = bibtool.BibFile("", [], [])
        bibtool.add_entry(bib, bibtool.fetch_doi("10.1093/mnras/stv2380", self.fetcher))
        with self.assertRaises(bibtool.BibError) as cm:
            bibtool.add_entry(bib, bibtool.fetch_doi("10.1093/mnras/stv2380", self.fetcher))
        self.assertIn("bib-refresh KEY=pakmor2016improving", str(cm.exception))

    def test_citing_files(self):
        with tempfile.TemporaryDirectory() as d:
            os.makedirs(os.path.join(d, "shards", "t"))
            with open(os.path.join(d, "shards", "t", "long.tex"), "w") as f:
                f.write("see \\citet{alpha2020meshesb} and \\citep{x,alpha2020meshes}\n")
            with open(os.path.join(d, "shards", "t", "short.tex"), "w") as f:
                f.write("\\citet{alpha2020meshesb}\n")
            found = bibtool.citing_files(d, "alpha2020meshes")
            self.assertEqual([os.path.basename(p) for p in found], ["long.tex"])


class PdfOverrideTest(unittest.TestCase):
    """--author and --title backed by a local PDF (--pdf). The fixtures are
    real records with the faults that motivate it: Celik et al. 2008 has no
    author and no title in its BibTeX, Tang & Teng 1995 has a title in
    Unicode maths. The override values here are made-up test inputs."""

    CELIK, TANG = "10.1115/1.2960953", "10.1090/s0025-5718-1995-1270625-9"
    AUTHOR = "Testauthor, Ann and Other, Bob"
    TITLE = "Procedure for testing things in {CFD}"
    MATHS = r"The sharpness of {Testname}'s {$O(\sqrt{\Delta x})L^1$}-error estimate"

    def setUp(self):
        r = {}
        r.update(doi_responses(self.CELIK, "celik2008"))
        r.update(doi_responses(self.TANG, "tang1995"))
        self.fetcher = StubFetcher(r)
        self.log = []

    def fetch(self, doi):
        return bibtool.fetch_doi(doi, self.fetcher)

    def add(self, doi, bib=None, **kw):
        bib = bib if bib is not None else bibtool.BibFile("", [], [])
        key = bibtool.add_entry(bib, self.fetch(doi), log=self.log.append, **kw)
        return bib, key

    def test_author_and_title_for_record_without_them(self):
        bib, key = self.add(self.CELIK, author=self.AUTHOR, title=self.TITLE, pdf="x.pdf")
        self.assertEqual(key, "testauthor2008procedure")
        e = bibtool.parse(bib.text()).entries[0]
        self.assertEqual([n for n, _ in e.fields][:2], ["author", "title"])
        self.assertEqual(e.value("author"), self.AUTHOR)
        self.assertEqual(e.value("title"), self.TITLE)
        self.assertEqual(e.value(bibtool.PDF_FIELD), "x.pdf")
        self.assertEqual(bibtool.check_bib(bibtool.parse(bib.text())), [])
        self.assertTrue(any("from the PDF x.pdf" in m and "fetched: (none)" in m for m in self.log))

    def test_author_needs_pdf(self):
        with self.assertRaises(bibtool.BibError) as cm:
            self.add(self.CELIK, author=self.AUTHOR)
        self.assertIn("needs --pdf", str(cm.exception))
        with self.assertRaises(bibtool.BibError):  # a record with authors: still needs --pdf
            self.add(self.TANG, author=self.AUTHOR)
        resplit = "Tao, Tang and Teng, Zhen Huan"
        bib, _ = self.add(self.TANG, author=resplit, pdf="x.pdf")  # with it, accepted
        self.assertEqual(bib.entries[0].value("author"), resplit)
        self.assertTrue(any("Tang, Tao and Teng, Zhen Huan" in m for m in self.log))

    def test_title_without_fetched_title_needs_pdf(self):
        with self.assertRaises(bibtool.BibError) as cm:
            bibtool.apply_title(self.fetch(self.CELIK), self.TITLE)
        self.assertIn("unless --pdf", str(cm.exception))

    def test_title_with_other_words_needs_pdf(self):
        with self.assertRaises(bibtool.BibError):
            self.add(self.TANG, title=self.MATHS)
        bib, key = self.add(self.TANG, title=self.MATHS, pdf="x.pdf")
        self.assertEqual(key, "tang1995sharpness")
        self.assertEqual(bib.entries[0].value("title"), self.MATHS)
        msg = [m for m in self.log if m.startswith("title:")][0]
        self.assertIn("check it against the PDF", msg)
        self.assertIn("fetched: The sharpness of Kuznetsov", msg)
        self.assertIn("written: " + self.MATHS, msg)

    def test_title_keeping_words_with_pdf_recorded(self):
        bib, _ = self.add(self.TANG, title="The sharpness of {Kuznetsov}'s",  # prefix test
                          pdf="x.pdf")
        self.assertEqual(bib.entries[0].value(bibtool.PDF_FIELD), "x.pdf")

    def test_option_combinations(self):
        ok = bibtool.check_overrides
        ok("doi", author="A, B", pdf="x.pdf")
        ok("doi", title="T", pdf="x.pdf")
        ok("arxiv", title="T", pdf="x.pdf")
        ok("url", author="A, B")
        for source, kw in (("doi", {"author": "A, B"}), ("arxiv", {"author": "A, B", "pdf": "x.pdf"}),
                           ("doi", {"pdf": "x.pdf"}), ("url", {"author": "A, B", "pdf": "x.pdf"}),
                           ("url", {"title": "T"})):
            with self.assertRaises(bibtool.BibError, msg=(source, kw)):
                ok(source, **kw)

    def test_check_pdf(self):
        with tempfile.TemporaryDirectory() as d:
            good = os.path.join(d, "test2020paper.pdf")
            for name in ("test2020paper.pdf", "notes.txt", "bad name.pdf"):
                with open(os.path.join(d, name), "w") as f:
                    f.write("x")
            self.assertEqual(bibtool.check_pdf(good), "test2020paper.pdf")
            for bad in (os.path.join(d, "missing.pdf"), os.path.join(d, "notes.txt"),
                        os.path.join(d, "bad name.pdf"), d, ""):
                with self.assertRaises(bibtool.BibError, msg=bad):
                    bibtool.check_pdf(bad)
            quiet = io.StringIO()
            with contextlib.redirect_stderr(quiet):
                rc = bibtool.main(["add", "--doi", self.CELIK, "--author", "A, B", "--pdf",
                                   os.path.join(d, "missing.pdf"), "--bib", os.devnull])
            self.assertEqual(rc, 1)
            self.assertIn("--pdf names no file", quiet.getvalue())

    def test_refresh_keeps_overrides_only_when_given_again(self):
        bib, key = self.add(self.CELIK, author=self.AUTHOR, title=self.TITLE, pdf="x.pdf")
        bib = bibtool.parse(bib.text())
        before = bib.text()

        def refresh(**kw):
            return bibtool.refresh_entry(bib, key, self.fetcher, log=self.log.append, **kw)

        with self.assertRaises(bibtool.BibError) as cm:
            refresh()
        self.assertIn("only with --pdf", str(cm.exception))
        with self.assertRaises(bibtool.BibError) as cm:
            refresh(title=self.TITLE, pdf="x.pdf")
        self.assertIn("would lose %s's author" % key, str(cm.exception))
        with self.assertRaises(bibtool.BibError):
            refresh(author=self.AUTHOR, pdf="x.pdf")  # would lose the title
        self.assertEqual(bib.text(), before)
        self.assertEqual(refresh(author=self.AUTHOR, title=self.TITLE, pdf="x.pdf"), key)
        self.assertEqual(bib.text(), before)

    def test_refresh_needs_pdf_for_author(self):
        bib, key = self.add(self.TANG)
        with self.assertRaises(bibtool.BibError):
            bibtool.refresh_entry(bib, key, self.fetcher, author=self.AUTHOR)

    def test_check_marker(self):
        es = [entry(author="Alpha, A", title="Meshes", key="alpha2020meshes", doi="10.1/a",
                    pdfsource="a b.pdf"),
              entry(author="Beta, B", title="Meshes", key="beta2020meshes", url="https://b",
                    pdfsource="b.pdf")]
        problems = bibtool.check_bib(bib_of(*es))
        self.assertEqual(len(problems), 2, problems)
        self.assertIn("basename of a .pdf", problems[0])
        self.assertIn("a manual entry", problems[1])


class PrintDateTest(unittest.TestCase):
    def fetch(self, doi, name):
        log = []
        e = bibtool.fetch_doi(doi, StubFetcher(doi_responses(doi, name)), log=log.append)
        return e, log

    def test_print_year_over_online(self):
        e, log = self.fetch("10.1093/mnras/stv2380", "pakmor2015improving")
        self.assertEqual((e.value("year"), e.get("month")), ("2016", "jan"))
        self.assertTrue(any("published-print 2016-01" in m and "year 2015" in m for m in log))
        self.assertEqual(bibtool.add_entry(bibtool.BibFile("", [], []), e), "pakmor2016improving")
        e, _ = self.fetch("10.1002/nme.5987", "marot2018one")
        self.assertEqual((e.value("year"), e.get("month")), ("2019", "mar"))
        self.assertEqual(bibtool.add_entry(bibtool.BibFile("", [], []), e), "marot2019one")

    def test_same_print_date_unchanged(self):
        # World Scientific: online 2011 (a scan), print 2002-04 = issued.
        e, log = self.fetch("10.1142/s0129054102001047", "devillers2002walking")
        self.assertEqual((e.value("year"), e.get("month")), ("2002", "Apr"))
        self.assertEqual(log, [])

    def test_rules(self):
        def run(csl, year="2015", month="Nov"):
            e = entry(year=year)
            if month:
                e.fields.append(("month", month))
            bibtool.apply_print_date(e, csl)
            return e.value("year"), e.get("month")
        pp = lambda *parts: {"published-print": {"date-parts": [list(parts)]}}
        self.assertEqual(run({}), ("2015", "Nov"))  # no print date: issued kept
        self.assertEqual(run(pp(2016)), ("2016", None))  # online month dropped
        self.assertEqual(run(pp(2015)), ("2015", "Nov"))  # same year, no print month
        self.assertEqual(run(pp(2016, 2, 3)), ("2016", "feb"))
        self.assertEqual(run(pp(2016, 2), month=None), ("2016", "feb"))
        for bad in (pp("2016"), pp(2016, 13), pp(), {"published-print": None}):
            self.assertEqual(run(bad), ("2015", "Nov"), bad)


class CheckTest(unittest.TestCase):
    def good(self):
        return [entry(author="Alpha, A", title="Meshes", key="alpha2020meshes", doi="10.1/a"),
                entry(author="Beta, B", title="Meshes", key="beta2020meshes", eprint="2001.00001",
                      archivePrefix="arXiv"),
                entry(author="Gamma, C", title="Meshes", key="gamma2020meshes", url="https://g")]

    def test_good(self):
        self.assertEqual(bibtool.check_bib(bib_of(*self.good())), [])

    def test_missing_source(self):
        es = self.good()
        es[0].fields = [f for f in es[0].fields if f[0] != "doi"]
        problems = bibtool.check_bib(bib_of(*es))
        self.assertEqual(len(problems), 1)
        self.assertIn("no doi, eprint or url", problems[0])

    def test_unsorted(self):
        es = self.good()
        problems = bibtool.check_bib(bib_of(es[1], es[0], es[2]))
        self.assertEqual(len(problems), 1)
        self.assertIn("not sorted", problems[0])

    def test_bad_key(self):
        es = self.good()
        es[2].key = "gamma2020things"
        problems = bibtool.check_bib(bib_of(*es))
        self.assertEqual(len(problems), 1)
        self.assertIn("expected gamma2020meshes", problems[0])

    def test_grandfathered_key(self):
        es = self.good()
        es[2].key = "oldkey"
        self.assertEqual(bibtool.check_bib(bib_of(*es), {"oldkey"}), [])

    def test_duplicates(self):
        es = self.good()
        dup_doi = entry(author="Delta, D", title="Meshes", key="delta2020meshes", doi="https://doi.org/10.1/A")
        dup_arx = entry(author="Eps, E", title="Meshes", key="eps2020meshes", eprint="2001.00001v2")
        dup_key = entry(author="Gamma, C", title="Meshes", key="gamma2020meshes", url="https://h")
        problems = bibtool.check_bib(bib_of(es[0], es[1], dup_doi, dup_arx, es[2], dup_key))
        text = "\n".join(problems)
        self.assertIn("duplicate DOI", text)
        self.assertIn("duplicate arXiv id", text)
        self.assertIn("duplicate key", text)

    def test_unknown_month(self):
        es = self.good()
        es[0].fields.append(("month", "June"))
        problems = bibtool.check_bib(bib_of(*es))
        self.assertEqual(len(problems), 1)
        self.assertIn("month = June is not a BibTeX month macro", problems[0])

    def test_html_left(self):
        es = self.good()
        es[0].fields.append(("journal", "{A &amp; B}"))
        self.assertIn("HTML", bibtool.check_bib(bib_of(*es))[0])


class AddTest(unittest.TestCase):
    def setUp(self):
        r = {"https://arxiv.org/bibtex/0901.4107": fixture("arxiv-0901.4107.bib")}
        r.update(doi_responses("10.1007/pl00009321", "shewchuk1997"))
        r.update(doi_responses("10.1111/j.1365-2966.2009.15715.x", "springel2010"))
        self.fetcher = StubFetcher(r)

    def test_add_doi_converts_and_keys(self):
        bib = bibtool.BibFile("", [], [])
        log = []
        e = bibtool.fetch_doi("10.1007/PL00009321", self.fetcher)
        key = bibtool.add_entry(bib, e, surname="shewchuk", log=log.append)
        self.assertEqual(key, "shewchuk1997adaptive")
        self.assertEqual(self.fetcher.urls, [("https://doi.org/10.1007/pl00009321", "application/x-bibtex"),
                                             ("https://doi.org/10.1007/pl00009321", bibtool.CSL_JSON)])
        self.assertEqual(e.value("journal"), r"Discrete \& Computational Geometry")
        self.assertEqual(e.value("pages"), "305–363")  # not converted: no markup
        self.assertTrue(any("journal" in m for m in log))
        self.assertEqual(bibtool.check_bib(bibtool.parse(bib.text())), [])

    def test_add_arxiv_prefers_doi(self):
        bib = bibtool.BibFile("", [], [])
        log = []
        e = bibtool.fetch_arxiv("0901.4107v2", self.fetcher, log=log.append)
        self.assertEqual(bibtool.entry_doi(e), "10.1111/j.1365-2966.2009.15715.x")
        self.assertEqual(e.value("year"), "2010")
        self.assertEqual(bibtool.add_entry(bib, e), "springel2010pur")
        self.assertIn(r"\emph{E pur si muove:} Galilean-invariant", e.value("title"))
        self.assertTrue(log)

    def test_add_maps_crossref_month(self):
        bib = bibtool.BibFile("", [], [])
        log = []
        e = bibtool.parse_one(fixture("doi-weinberger2020.bib"))
        self.assertEqual(e.get("month"), "June")
        self.assertEqual(bibtool.add_entry(bib, e, log=log.append), "weinberger2020arepo")
        self.assertEqual(e.get("month"), "jun")
        self.assertTrue(any("month" in m for m in log))
        self.assertEqual(bibtool.check_bib(bibtool.parse(bib.text())), [])

    def test_sorted_insertion_and_clash(self):
        bib = bib_of(entry(author="Alpha, A", title="Meshes", key="alpha2020meshes", url="u"),
                     entry(author="Zeta, Z", title="Meshes", key="zeta2020meshes", url="z"))
        mid = entry(author="Mu, M", title="Meshes", key="x", url="v")
        self.assertEqual(bibtool.add_entry(bib, mid), "mu2020meshes")
        clash = entry(author="Mu, M", title="Meshes", key="x", url="w")
        self.assertEqual(bibtool.add_entry(bib, clash), "mu2020meshesb")
        self.assertEqual([e.key for e in bib.entries],
                         ["alpha2020meshes", "mu2020meshes", "mu2020meshesb", "zeta2020meshes"])
        self.assertEqual(bibtool.check_bib(bibtool.parse(bib.text())), [])

    def test_existing_entries_unchanged(self):
        text = "% header\n\n@article{alpha2020meshes,\n  author={Alpha, A},  title={Meshes}, year=2020, url={u}}\n"
        bib = bibtool.parse(text)
        bibtool.add_entry(bib, entry(author="Beta, B", title="Meshes", url="v"))
        self.assertTrue(bib.text().startswith(text.rstrip("\n")))

    def test_refuses_duplicates(self):
        bib = bibtool.BibFile("", [], [])
        bibtool.add_entry(bib, bibtool.fetch_doi("10.1111/j.1365-2966.2009.15715.x", self.fetcher))
        with self.assertRaises(bibtool.BibError):
            bibtool.add_entry(bib, bibtool.fetch_arxiv("0901.4107", self.fetcher))
        arx = entry(author="Beta, B", title="Meshes", eprint="2001.00001", archivePrefix="arXiv")
        bibtool.add_entry(bib, arx)
        again = entry(author="Beta, B", title="Meshes", eprint="arXiv:2001.00001v3")
        with self.assertRaises(bibtool.BibError):
            bibtool.add_entry(bib, again)

    def test_refuses_into_broken_file(self):
        bib = bib_of(entry(author="Alpha, A", title="Meshes", key="wrong", url="u"))
        with self.assertRaises(bibtool.BibError):
            bibtool.add_entry(bib, entry(author="Beta, B", title="Meshes", url="v"))

    def test_refuses_unknown_markup(self):
        bib = bibtool.BibFile("", [], [])
        with self.assertRaises(bibtool.BibError):
            bibtool.add_entry(bib, entry(title="A <span>thing</span>", url="u"))
        self.assertEqual(bib.entries, [])


class CffParseTest(unittest.TestCase):
    def test_real_files(self):
        d = bibtool.parse_cff(fixture("cff-matplotlib.cff"))
        self.assertEqual(d["title"], "Matplotlib: Visualization with Python")
        self.assertEqual(d["authors"], [{"name": "The Matplotlib Development Team",
                                         "website": "https://matplotlib.org/"}])
        self.assertEqual(d["preferred-citation"]["doi"], "10.1109/MCSE.2007.55")
        self.assertEqual(d["preferred-citation"]["publisher"]["name"], "IEEE Computer Society")
        self.assertEqual(d["preferred-citation"]["year"], "2007")  # scalars stay strings
        self.assertTrue(d["message"].startswith("If Matplotlib contributes"))
        d = bibtool.parse_cff(fixture("cff-citation-file-format.cff"))
        self.assertEqual(len(d["authors"]), 9)
        self.assertEqual(d["authors"][7]["family-names"], "Pérez-Suárez")
        self.assertEqual(d["date-released"], "2021-08-09")
        self.assertEqual(d["references"][1]["conference"]["name"][:8], "Workshop")
        self.assertEqual(d["references"][3]["authors"][2]["family-names"], "döt Net")
        self.assertEqual(d["keywords"][1], "CFF")

    def test_subset(self):
        text = (
            "# comment\n"
            "---\n"
            "cff-version: 1.2.0\n"
            "title: 'It''s a \"tool\"'  # trailing comment\n"
            'message: "Tab\\tand \\u00e9"\n'
            "authors:\n"
            "- family-names: Testauthor\n"
            "  given-names: Ann\n"
            "\n"
            "- name: Test Group\n"
            "keywords: [one, 'two, three', \"four\"]\n"
            "abstract: a plain scalar\n"
            "  continued here\n"
            "literal: |\n"
            "  line one\n"
            "    indented\n"
            "\n"
            "folded: >-\n"
            "  folded\n"
            "  text\n"
            "\n"
            "  new paragraph\n"
            "empty:\n"
            "nested:\n"
            "  - - a\n"
            "    - b\n"
        )
        d = bibtool.parse_cff(text)
        self.assertEqual(d["title"], 'It\'s a "tool"')
        self.assertEqual(d["message"], "Tab\tand é")
        self.assertEqual(d["authors"], [{"family-names": "Testauthor", "given-names": "Ann"},
                                        {"name": "Test Group"}])
        self.assertEqual(d["keywords"], ["one", "two, three", "four"])
        self.assertEqual(d["abstract"], "a plain scalar continued here")
        self.assertEqual(d["literal"], "line one\n  indented\n")
        self.assertEqual(d["folded"], "folded text\nnew paragraph")
        self.assertIsNone(d["empty"])
        self.assertEqual(d["nested"], [["a", "b"]])

    def test_refuses(self):
        bad = [
            "",
            "- a list\n",
            "title: x\ntitle: y\n",  # duplicate key
            "title: &anchor x\n",
            "title: *alias\n",
            "title: !tag x\n",
            "authors: {name: x}\n",  # flow mapping
            "title: 'not closed\n  here'\n",
            "title: a: b\n",
            "title: x\n---\ntitle: y\n",  # second document
            "%YAML 1.2\n---\ntitle: x\n",
            "title: x\n\tversion: 1\n",
            "title: x\n  version: 1\n",  # bad indentation
            "authors:\n  - name: x\n    - y\n",
            "keywords: [a, [b]]\n",
            "title: \"\\q\"\n",
            "? complex\n",
        ]
        for text in bad:
            with self.assertRaises(bibtool.BibError, msg=repr(text)):
                bibtool.parse_cff(text)

    def test_info_shapes(self):
        info = bibtool.cff_info(bibtool.parse_cff(fixture("cff-citation-file-format.cff")))
        self.assertEqual(info["doi"], "10.5281/zenodo.5171937")
        self.assertEqual(info["identifier_dois"], ["10.5281/zenodo.1003149", "10.5281/zenodo.5171937"])
        for text in ("title: [a]\n", "authors: x\n", "date-released: 2021\n",
                     "preferred-citation: x\n", "identifiers: x\n"):
            with self.assertRaises(bibtool.BibError, msg=text):
                bibtool.cff_info(bibtool.parse_cff(text))

    def test_authors(self):
        self.assertEqual(bibtool.cff_author({"family-names": "Testauthor", "given-names": "Ann"}),
                         "Testauthor, Ann")
        self.assertEqual(bibtool.cff_author({"family-names": "Testauthor", "given-names": "Ann",
                                             "name-particle": "van der", "name-suffix": "Jr."}),
                         "van der Testauthor, Jr., Ann")
        self.assertEqual(bibtool.cff_author({"name": "R&D Group_1"}), r"{R\&D Group\_1}")
        with self.assertRaises(bibtool.BibError):
            bibtool.cff_author({"given-names": "Ann"})


AREPO = "https://api.github.com/repos/dnelson/arepo"
AREPO_SHA = "d924fb39f2933129614d9a36296099b8137b2cde"
AREPO_CFF = AREPO + "/contents/CITATION.cff?ref=" + AREPO_SHA
MPL_DOI = "10.1109/MCSE.2007.55"


class SoftwareTest(unittest.TestCase):
    def fetcher(self, cff):
        return StubFetcher({
            AREPO: fixture("github-repo-dnelson-arepo.json"),
            AREPO + "/commits/master": fixture("github-commit-dnelson-arepo-master.json"),
            AREPO_CFF: cff,
            "https://api.github.com/users/dnelson": fixture("github-user-dnelson.json"),
        })

    def add(self, cff, bib=None, url="https://github.com/dnelson/arepo", author=None, **kw):
        bib = bib if bib is not None else bibtool.BibFile("", [], [])
        f = self.fetcher(cff)
        log = []
        e = bibtool.fetch_url(url, bib, f, log=log.append, author=author)
        key = bibtool.add_entry(bib, e, log=log.append, convert=False, **kw)
        self.assertEqual(bibtool.check_bib(bibtool.parse(bib.text())), [])
        return key, e, f, log

    def test_no_cff_uses_forge_metadata(self):
        key, e, f, log = self.add(None)
        self.assertEqual(key, "nelson2020arepo")
        self.assertEqual(e.entry_type, "misc")
        self.assertEqual(e.fields, [
            ("author", "{Dylan Nelson}"),
            ("title", "{arepo}"),
            ("year", "{2020}"),
            ("url", "{https://github.com/dnelson/arepo}"),
            ("note", "{Commit %s, 2020-01-01}" % AREPO_SHA),
        ])
        self.assertEqual([u for u, _ in f.urls], [AREPO, AREPO + "/commits/master", AREPO_CFF,
                                                  AREPO + "/contents/Cargo.toml?ref=" + AREPO_SHA,
                                                  "https://api.github.com/users/dnelson"])
        self.assertEqual(f.urls[2][1], "application/vnd.github.raw")
        self.assertTrue(any("no CITATION.cff" in m for m in log))

    def test_cff_used(self):
        key, e, f, log = self.add(fixture("cff-matplotlib.cff"))
        self.assertEqual(e.value("author"), "{The Matplotlib Development Team}")
        self.assertEqual(e.value("title"), "Matplotlib: Visualization with Python")
        self.assertEqual(e.value("year"), "2020")  # no date-released: the commit's year
        self.assertEqual(e.value("note"), "Commit %s, 2020-01-01" % AREPO_SHA)
        self.assertEqual(key, "thematplotlibdevelopmentteam2020matplotlib")
        self.assertNotIn("https://api.github.com/users/dnelson", [u for u, _ in f.urls])

    def test_cff_persons_and_date_released(self):
        cff = ("cff-version: 1.2.0\ntitle: The_Mesh Code\ndate-released: 2018-05-01\n"
               "authors:\n  - family-names: Müller-Testauthor\n    given-names: Ann\n"
               "  - family-names: Other\n    given-names: Bob\n")
        key, e, _, _ = self.add(cff)
        self.assertEqual(e.value("author"), "Müller-Testauthor, Ann and Other, Bob")
        self.assertEqual(e.value("title"), r"The\_Mesh Code")
        self.assertEqual(e.value("year"), "2018")
        self.assertEqual(key, "mullertestauthor2018mesh")

    def test_cff_pointing_at_cited_doi_falls_back(self):
        bib = bib_of(entry(author="Hunter, John D.", year="2007", title="Matplotlib",
                           key="hunter2007matplotlib", doi=MPL_DOI.lower()))
        key, e, f, log = self.add(fixture("cff-matplotlib.cff"), bib)
        self.assertEqual(key, "nelson2020arepo")
        self.assertEqual(e.value("author"), "Dylan Nelson")
        self.assertTrue(any("hunter2007matplotlib" in m for m in log))

    def test_cff_with_software_doi_refused(self):
        with self.assertRaises(bibtool.BibError) as cm:
            self.add(fixture("cff-citation-file-format.cff"))
        self.assertIn("bib-add DOI=10.5281/zenodo.5171937", str(cm.exception))
        with self.assertRaises(bibtool.BibError):  # identifiers only
            self.add("title: x\nauthors:\n- name: y\nidentifiers:\n- type: doi\n  value: 10.1/x\n")

    def test_unparsable_cff_refused(self):
        with self.assertRaises(bibtool.BibError):
            self.add("title: &a x\nauthors:\n- name: y\n")

    def test_surname_override(self):
        key, _, _, _ = self.add(fixture("cff-matplotlib.cff"), surname="matplotlibdevelopmentteam")
        self.assertEqual(key, "matplotlibdevelopmentteam2020matplotlib")

    def test_author_override(self):
        key, e, f, log = self.add(None, author="Testauthor, Ann and Other, Bob")
        self.assertEqual(key, "testauthor2020arepo")
        self.assertEqual(e.value("author"), "Testauthor, Ann and Other, Bob")
        self.assertNotIn("https://api.github.com/users/dnelson", [u for u, _ in f.urls])
        self.assertTrue(any("--author" in m for m in log))
        # with a cited preferred-citation, GitHub metadata is used: allowed
        bib = bib_of(entry(author="Hunter, John D.", year="2007", title="Matplotlib",
                           key="hunter2007matplotlib", doi=MPL_DOI))
        key, _, _, _ = self.add(fixture("cff-matplotlib.cff"), bib, author="{Test Group}")
        self.assertEqual(key, "testgroup2020arepo")

    def test_author_override_refused(self):
        with self.assertRaises(bibtool.BibError):  # the CITATION.cff names the authors
            self.add(fixture("cff-matplotlib.cff"), author="Testauthor, Ann")
        for bad in ("", "  ", "{Testauthor, Ann", "Testauthor}, {Ann", "A<i>b</i>",
                    "Test &amp; Author", "Testauthor,\nAnn"):
            with self.assertRaises(bibtool.BibError, msg=bad):
                bibtool.check_author(bad)

    def test_author_only_with_url(self):
        quiet = io.StringIO()
        with contextlib.redirect_stderr(quiet):
            self.assertEqual(bibtool.main(["add", "--doi", "10.1/x", "--author", "A, B",
                                           "--bib", os.devnull]), 1)
        self.assertIn("--author with --doi needs --pdf", quiet.getvalue())
        quiet = io.StringIO()
        with contextlib.redirect_stderr(quiet):
            self.assertEqual(bibtool.main(["add", "--arxiv", "0901.4107", "--author", "A, B",
                                           "--bib", os.devnull]), 1)
        self.assertIn("--author is only for a software --url, or for --doi with --pdf", quiet.getvalue())

    def test_urls(self):
        for url in ("https://github.com/dnelson/arepo", "http://www.github.com/dnelson/arepo/",
                    "https://github.com/dnelson/arepo.git"):
            self.assertEqual(bibtool.parse_forge_url(url),
                             ("github", "github.com", "dnelson/arepo"), url)
        for url in ("https://github.com/dnelson", "https://github.com/dnelson/arepo/tree/master",
                    "https://github.com/a/b/c", "https://github.com/../b",
                    "https://github.com/dnelson/arepo?x=1", "ftp://github.com/a/b",
                    "github.com/a/b"):
            with self.assertRaises(bibtool.BibError, msg=url):
                bibtool.parse_forge_url(url)

    def test_unknown_host_refused(self):
        with self.assertRaises(bibtool.BibError) as cm:
            bibtool.fetch_url("https://gitlab.example.org/vrs/arepo", bibtool.BibFile("", [], []),
                              StubFetcher({}))
        self.assertIn("unknown host gitlab.example.org", str(cm.exception))
        self.assertIn("GITLAB_HOSTS", str(cm.exception))
        self.assertIn("bibtool.gitlab_hosts in workflow.json", str(cm.exception))
        # A host one project configures is unknown to a project that does not.
        with self.assertRaises(bibtool.BibError) as cm:
            bibtool.fetch_url("https://gitlab.mpcdf.mpg.de/vrs/arepo", bibtool.BibFile("", [], []),
                              StubFetcher({}))
        self.assertIn("unknown host gitlab.mpcdf.mpg.de", str(cm.exception))
        with self.assertRaises(bibtool.BibError):  # not GitHub, not an allowed GitLab
            bibtool.parse_forge_url("https://svn.csail.mit.edu/sct/trunk/Pochoir")

    def test_duplicate_url_refused(self):
        bib = bibtool.BibFile("", [], [])
        self.add(None, bib)
        with self.assertRaises(bibtool.BibError) as cm:
            self.add(None, bib, url="http://github.com/dnelson/arepo/")
        self.assertIn("already in the bibliography as nelson2020arepo", str(cm.exception))

    def test_check_duplicate_urls(self):
        self.assertEqual(bibtool.normalize_url("http://www.GitHub.com/A/b.git/"), "github.com/a/b")
        self.assertEqual(bibtool.normalize_url("https://Example.org/A/"), "example.org/A")
        es = [entry(author="Alpha, A", title="Meshes", key="alpha2020meshes", url="https://example.org/x"),
              entry(author="Beta, B", title="Meshes", key="beta2020meshes", url="http://example.org/x/")]
        problems = bibtool.check_bib(bib_of(*es))
        self.assertEqual(len(problems), 1)
        self.assertIn("duplicate url http://example.org/x/ (also alpha2020meshes)", problems[0])


FAU = "https://i10git.cs.fau.de/api/v4/projects/pycodegen%2F"
PYSTENCILS_SHA = "dedc0c4948e02a70e4c9bb43c781f9d4cd3fbda0"
LBMPY_SHA = "0afc9d52896e23210874b4d56d2d11f4f934e0e8"


def gitlab_fetcher(extra=None):
    """Stub of FAU's GitLab API for pycodegen/pystencils and pycodegen/lbmpy;
    lbmpy has no CITATION.cff (404, as fetched)."""
    responses = {}
    for name, sha, cff in (("pystencils", PYSTENCILS_SHA, fixture("cff-pystencils.cff")),
                           ("lbmpy", LBMPY_SHA, None)):
        base = FAU + name
        responses[base] = fixture("gitlab-project-pycodegen-%s.json" % name)
        responses[base + "/repository/commits/master"] = fixture(
            "gitlab-commit-pycodegen-%s-master.json" % name)
        responses[base + "/repository/files/CITATION.cff/raw?ref=" + sha] = cff
    responses.update(extra or {})
    return StubFetcher(responses)


class GitLabTest(unittest.TestCase):
    def add(self, url, bib=None, fetcher=None, author=None):
        bib = bib if bib is not None else bibtool.BibFile("", [], [])
        f = fetcher or gitlab_fetcher()
        log = []
        e = bibtool.fetch_url(url, bib, f, log=log.append, author=author)
        key = bibtool.add_entry(bib, e, log=log.append, convert=False)
        self.assertEqual(bibtool.check_bib(bibtool.parse(bib.text())), [])
        return key, e, f, log

    def test_cff_used(self):
        key, e, f, log = self.add("https://i10git.cs.fau.de/pycodegen/pystencils")
        self.assertEqual(key, "bauer2026pystencils")
        self.assertEqual(e.entry_type, "misc")
        authors = e.value("author").split(" and ")
        self.assertEqual(len(authors), 14)
        self.assertEqual(authors[:2], ["Bauer, Martin", "Holzer, Markus"])
        self.assertIn("Hönig, Jan", authors)
        self.assertEqual(e.value("title"), "pystencils")
        self.assertEqual(e.value("year"), "2026")  # no date-released: the commit's year
        self.assertEqual(e.value("url"), "https://i10git.cs.fau.de/pycodegen/pystencils")
        self.assertIsNone(e.value("howpublished"))  # would print the url twice
        # committed 2026-08-03T17:50:02+02:00
        self.assertEqual(e.value("note"), "Commit %s, 2026-08-03" % PYSTENCILS_SHA)
        base = FAU + "pystencils"
        self.assertEqual(f.urls, [(base, None), (base + "/repository/commits/master", None),
                                  (base + "/repository/files/CITATION.cff/raw?ref="
                                   + PYSTENCILS_SHA, None)])
        self.assertTrue(any("using the repository's CITATION.cff" in m for m in log))

    def test_no_cff_uses_namespace(self):
        key, e, f, log = self.add("https://i10git.cs.fau.de/pycodegen/lbmpy.git/")
        self.assertEqual(key, "pycodegen2026lbmpy")
        self.assertEqual(e.fields, [
            ("author", "{{pycodegen}}"),
            ("title", "{lbmpy}"),
            ("year", "{2026}"),
            ("url", "{https://i10git.cs.fau.de/pycodegen/lbmpy}"),
            ("note", "{Commit %s, 2026-07-22}" % LBMPY_SHA),
        ])
        self.assertTrue(any("no CITATION.cff; using Cargo.toml's authors, else GitLab (i10git.cs.fau.de) "
                            "metadata" in m
                            for m in log))
        self.assertTrue(any("namespace's name, 'pycodegen' (GitLab group" in m for m in log))
        self.assertTrue(any("description (not written): Run fluid simulations" in m
                            for m in log))

    def test_configured_host_user_namespace(self):
        # A host added in workflow.json (bibtool.gitlab_hosts). The fields
        # bibtool reads from MPCDF's answers for vrs/arepo (2026-12-09),
        # which has no CITATION.cff and whose namespace is a user, so the
        # name is not braced.
        url = "https://gitlab.mpcdf.mpg.de/vrs/arepo"
        sha = "351aa8111a32e2e7433866bf8367ab7eba155d39"
        base = "https://gitlab.mpcdf.mpg.de/api/v4/projects/vrs%2Farepo"
        f = StubFetcher({
            base: json.dumps({"name": "Arepo", "web_url": url, "default_branch": "master",
                              "namespace": {"name": "Volker Springel", "kind": "user",
                                            "full_path": "vrs"}}),
            base + "/repository/commits/master": json.dumps(
                {"id": sha, "committed_date": "2026-08-24T17:44:43.000+02:00"}),
            base + "/repository/files/CITATION.cff/raw?ref=" + sha: None})
        with configured(gitlab_hosts=("gitlab.mpcdf.mpg.de",)):
            key, e, _, _ = self.add(url, fetcher=f)
            # Duplicate urls on the host compare without case and .git.
            self.assertEqual(bibtool.normalize_url(url.upper().replace("HTTPS", "https") + ".git"),
                             "gitlab.mpcdf.mpg.de/vrs/arepo")
        self.assertEqual(key, "springel2026arepo")
        self.assertEqual(e.value("author"), "Volker Springel")
        self.assertEqual(e.value("url"), url)
        self.assertIsNone(e.value("howpublished"))
        self.assertEqual(e.value("note"), "Commit %s, 2026-08-24" % sha)

    def test_author_override(self):
        key, e, _, log = self.add("https://i10git.cs.fau.de/pycodegen/lbmpy",
                                  author="Testauthor, Ann and Other, Bob")
        self.assertEqual(key, "testauthor2026lbmpy")
        self.assertEqual(e.value("author"), "Testauthor, Ann and Other, Bob")
        with self.assertRaises(bibtool.BibError) as cm:  # the CITATION.cff names the authors
            self.add("https://i10git.cs.fau.de/pycodegen/pystencils", author="Testauthor, Ann")
        self.assertIn("--author is only for entries built from forge metadata", str(cm.exception))

    def test_cff_with_software_doi_refused(self):
        cff_url = FAU + "pystencils/repository/files/CITATION.cff/raw?ref=" + PYSTENCILS_SHA
        f = gitlab_fetcher({cff_url: fixture("cff-citation-file-format.cff")})
        with self.assertRaises(bibtool.BibError) as cm:
            self.add("https://i10git.cs.fau.de/pycodegen/pystencils", fetcher=f)
        self.assertIn("bib-add DOI=10.5281/zenodo.5171937", str(cm.exception))

    def test_cff_pointing_at_cited_doi_falls_back(self):
        cff_url = FAU + "pystencils/repository/files/CITATION.cff/raw?ref=" + PYSTENCILS_SHA
        f = gitlab_fetcher({cff_url: fixture("cff-matplotlib.cff")})
        bib = bib_of(entry(author="Hunter, John D.", year="2007", title="Matplotlib",
                           key="hunter2007matplotlib", doi=MPL_DOI.lower()))
        key, e, _, log = self.add("https://i10git.cs.fau.de/pycodegen/pystencils", bib, f)
        self.assertEqual(key, "pycodegen2026pystencils")
        self.assertTrue(any("hunter2007matplotlib" in m for m in log))

    def test_duplicate_url_refused(self):
        bib = bibtool.BibFile("", [], [])
        self.add("https://i10git.cs.fau.de/pycodegen/lbmpy", bib)
        with self.assertRaises(bibtool.BibError) as cm:
            self.add("http://i10git.cs.fau.de/pycodegen/lbmpy.git/", bib)
        self.assertIn("already in the bibliography as pycodegen2026lbmpy", str(cm.exception))
        self.assertEqual(bibtool.normalize_url("https://i10git.cs.fau.de/PyCodeGen/LBMpy.git/"),
                         "i10git.cs.fau.de/pycodegen/lbmpy")

    def test_urls(self):
        ok = {"https://i10git.cs.fau.de/pycodegen/lbmpy": "pycodegen/lbmpy",
              "http://I10GIT.cs.fau.de/pycodegen/lbmpy.git/": "pycodegen/lbmpy",
              "https://gitlab.com/group/sub.group/my_project": "group/sub.group/my_project"}
        for url, path in ok.items():
            self.assertEqual(bibtool.parse_forge_url(url),
                             ("gitlab", url.split("/")[2].lower(), path), url)
        for url in ("https://i10git.cs.fau.de/pycodegen",
                    "https://i10git.cs.fau.de/pycodegen/lbmpy/-/tree/master",
                    "https://i10git.cs.fau.de/pycodegen/lbmpy#readme",
                    "https://i10git.cs.fau.de:8443/pycodegen/lbmpy",
                    "https://i10git.cs.fau.de/pycodegen/../lbmpy"):
            with self.assertRaises(bibtool.BibError, msg=url):
                bibtool.parse_forge_url(url)

    def test_nested_group_path_encoded(self):
        f = StubFetcher({})
        with self.assertRaises(bibtool.NotFound):
            bibtool.fetch_url("https://gitlab.com/a/b/c", bibtool.BibFile("", [], []), f)
        self.assertEqual(f.urls, [("https://gitlab.com/api/v4/projects/a%2Fb%2Fc", None)])

    def test_unexpected_responses_refused(self):
        base = FAU + "lbmpy"
        foreign = fixture("gitlab-project-pycodegen-lbmpy.json").replace(
            "https://i10git.cs.fau.de/pycodegen/lbmpy", "https://example.org/pycodegen/lbmpy")
        for extra in ({base: foreign},
                      {base: "<html>not json</html>"},
                      {base + "/repository/commits/master": '{"id": "abc", '
                       '"committed_date": "2026-07-22T14:00:55.000+02:00"}'},
                      {base + "/repository/commits/master": '{"id": "%s", '
                       '"committed_date": "2026-07-22 14:00"}' % LBMPY_SHA}):
            with self.assertRaises(bibtool.BibError, msg=str(extra)[:80]):
                self.add("https://i10git.cs.fau.de/pycodegen/lbmpy", fetcher=gitlab_fetcher(extra))

    def test_utc_date(self):
        self.assertEqual(bibtool.utc_date("2026-07-22T14:00:55.000+02:00", "u"), "2026-07-22")
        self.assertEqual(bibtool.utc_date("2026-01-01T01:30:00+02:00", "u"), "2025-12-31")
        self.assertEqual(bibtool.utc_date("2025-12-31T23:30:00-01:00", "u"), "2026-01-01")
        self.assertEqual(bibtool.utc_date("2020-01-01T00:00:00Z", "u"), "2020-01-01")
        for bad in ("2026-07-22T14:00:55", "2026-07-22", "yesterday", None):
            with self.assertRaises(bibtool.BibError, msg=bad):
                bibtool.utc_date(bad, "u")


WGPU = "https://api.github.com/repos/gfx-rs/wgpu"
WGPU_SHA = "c1581b33f57e9fa48a2fa9dcaa2f7d367abd4951"
GCG = "https://api.github.com/repos/googleapis/google-cloud-go"
GCG_SHA = "25e96227eb30c48c88fa7a2805fdfd98b813b48b"
BYTEMUCK = "https://api.github.com/repos/Lokathor/bytemuck"
BYTEMUCK_SHA = "f363643e951a7ac9e4b9921de982f2b0918902e3"
RUG = "https://gitlab.com/api/v4/projects/tspiteri%2Frug"
RUG_SHA = "6e410756a18234db98a881637f474e0b2c8fadd2"


def wgpu_fetcher(extra=None):
    """Stub of GitHub's API for gfx-rs/wgpu at tag v31.0.1 (as fetched): no
    CITATION.cff, a workspace root Cargo.toml and wgpu/Cargo.toml, neither
    with authors."""
    responses = {
        WGPU: fixture("github-repo-gfx-rs-wgpu.json"),
        WGPU + "/git/ref/tags/v31.0.1": fixture("github-ref-gfx-rs-wgpu-v31.0.1.json"),
        WGPU + "/commits/refs/tags/v31.0.1": fixture("github-commit-gfx-rs-wgpu-v31.0.1.json"),
        WGPU + "/contents/Cargo.toml?ref=" + WGPU_SHA: fixture("cargo-wgpu-root.toml"),
        WGPU + "/contents/wgpu/Cargo.toml?ref=" + WGPU_SHA: fixture("cargo-wgpu.toml"),
        "https://api.github.com/users/gfx-rs": fixture("github-user-gfx-rs.json"),
    }
    responses.update(extra or {})
    return StubFetcher(responses)


def bytemuck_fetcher():
    """Stub of GitHub's API for Lokathor/bytemuck at tag v1.25.2 (as
    fetched): no CITATION.cff; Cargo.toml's authors give one name."""
    return StubFetcher({
        BYTEMUCK: fixture("github-repo-lokathor-bytemuck.json"),
        BYTEMUCK + "/git/ref/tags/v1.25.2": fixture("github-ref-lokathor-bytemuck-v1.25.2.json"),
        BYTEMUCK + "/commits/refs/tags/v1.25.2": fixture("github-commit-lokathor-bytemuck-v1.25.2.json"),
        BYTEMUCK + "/contents/Cargo.toml?ref=" + BYTEMUCK_SHA: fixture("cargo-bytemuck.toml"),
    })


def rug_fetcher(extra=None):
    """Stub of gitlab.com's API for tspiteri/rug at tag v1.30.0 (as fetched):
    no CITATION.cff; a Cargo.toml without authors; a user namespace."""
    responses = {
        RUG: fixture("gitlab-project-tspiteri-rug.json"),
        RUG + "/repository/tags/v1.30.0": fixture("gitlab-tag-tspiteri-rug-v1.30.0.json"),
        RUG + "/repository/files/Cargo.toml/raw?ref=" + RUG_SHA: fixture("cargo-rug.toml"),
    }
    responses.update(extra or {})
    return StubFetcher(responses)


class TagTest(unittest.TestCase):
    """--tag (TAG=): software pinned to a release tag."""

    def add(self, url, fetcher, **kw):
        bib = bibtool.BibFile("", [], [])
        log = []
        e = bibtool.fetch_url(url, bib, fetcher, log=log.append, **kw)
        key = bibtool.add_entry(bib, e, log=log.append, convert=False)
        self.assertEqual(bibtool.check_bib(bibtool.parse(bib.text())), [])
        return key, e, log

    def test_github_tag_pins_its_commit(self):
        f = wgpu_fetcher()
        key, e, log = self.add("https://github.com/gfx-rs/wgpu", f, tag="v31.0.1",
                               cargo_toml="wgpu/Cargo.toml")
        self.assertEqual(e.fields, [
            ("author", "{{Rust Graphics Mages}}"),
            ("title", "{wgpu}"),
            ("year", "{2026}"),
            ("url", "{https://github.com/gfx-rs/wgpu}"),
            ("note", "{Version v31.0.1, commit %s, 2026-12-05}" % WGPU_SHA),
        ])
        self.assertEqual(key, "rustgraphicsmages2026wgpu")
        self.assertEqual([u for u, _ in f.urls], [
            WGPU, WGPU + "/git/ref/tags/v31.0.1", WGPU + "/commits/refs/tags/v31.0.1",
            WGPU + "/contents/CITATION.cff?ref=" + WGPU_SHA,
            WGPU + "/contents/wgpu/Cargo.toml?ref=" + WGPU_SHA,
            "https://api.github.com/users/gfx-rs"])
        self.assertIn("pinned https://github.com/gfx-rs/wgpu at tag v31.0.1: commit %s "
                      "(2026-12-05)" % WGPU_SHA, log)
        self.assertIn("wgpu/Cargo.toml at commit %s gives no authors" % WGPU_SHA, log)
        self.assertTrue(any("ask the owner" in m for m in log))
        self.assertFalse(any("no TAG= given" in m for m in log))

    def test_github_tag_cargo_authors(self):
        key, e, log = self.add("https://github.com/Lokathor/bytemuck", bytemuck_fetcher(),
                               tag="v1.25.2")
        self.assertEqual(key, "lokathor2026bytemuck")
        self.assertEqual(e.value("author"), "Lokathor")
        self.assertEqual(e.value("note"),
                         "Version v1.25.2, commit %s, 2026-07-19" % BYTEMUCK_SHA)
        self.assertIn("author: from Cargo.toml's [package] at commit %s, emails dropped: Lokathor"
                      % BYTEMUCK_SHA, log)

    def test_gitlab_tag(self):
        f = rug_fetcher()
        key, e, log = self.add("https://gitlab.com/tspiteri/rug", f, tag="v1.30.0")
        self.assertEqual(key, "spiteri2026rug")
        self.assertEqual(e.value("author"), "Trevor Spiteri")
        # committed 2026-04-27T17:23:01.000+02:00
        self.assertEqual(e.value("note"), "Version v1.30.0, commit %s, 2026-04-27" % RUG_SHA)
        self.assertEqual([u for u, _ in f.urls], [
            RUG, RUG + "/repository/tags/v1.30.0",
            RUG + "/repository/files/CITATION.cff/raw?ref=" + RUG_SHA,
            RUG + "/repository/files/Cargo.toml/raw?ref=" + RUG_SHA])
        self.assertIn("Cargo.toml at commit %s gives no authors" % RUG_SHA, log)

    def test_unknown_tag_refused(self):
        # GitHub answers 404 for /git/ref/tags/<name> unless the tag exists,
        # also for the default branch's name (measured for trunk).
        for tag in ("v99.0.0", "trunk"):
            f = wgpu_fetcher()
            with self.assertRaises(bibtool.BibError) as cm:
                self.add("https://github.com/gfx-rs/wgpu", f, tag=tag)
            self.assertIn("the repository has no tag %r" % tag, str(cm.exception))
            self.assertIn("https://github.com/gfx-rs/wgpu/tags", str(cm.exception))
            self.assertNotIn(WGPU + "/commits/refs/tags/" + tag, [u for u, _ in f.urls])
        with self.assertRaises(bibtool.BibError) as cm:
            self.add("https://gitlab.com/tspiteri/rug", rug_fetcher(), tag="v9.9.9")
        self.assertIn("https://gitlab.com/tspiteri/rug/-/tags", str(cm.exception))

    def test_tag_names(self):
        self.assertEqual(bibtool.check_tag(" wgpu-v0.19.1 "), "wgpu-v0.19.1")
        self.assertEqual(bibtool.check_tag("release/1.3_rc+1"), "release/1.3_rc+1")
        for bad in ("", "v 1", "../v1", "v1/../x", "v1/", "v1?x", "v1#x"):
            with self.assertRaises(bibtool.BibError, msg=bad):
                bibtool.check_tag(bad)
        # A tag with / and _ : its / kept in the API paths, _ escaped in the note.
        tag = "release/1_0"
        f = wgpu_fetcher({
            WGPU + "/git/ref/tags/release/1_0": "{}",
            WGPU + "/commits/refs/tags/release/1_0":
                fixture("github-commit-gfx-rs-wgpu-v31.0.1.json")})
        _, e, _ = self.add("https://github.com/gfx-rs/wgpu", f, tag=tag)
        self.assertEqual(e.value("note"), r"Version release/1\_0, commit %s, 2026-12-05" % WGPU_SHA)

    def test_tag_with_slash_real(self):
        # googleapis/google-cloud-go tags its modules <module>/v<version>;
        # GitHub's answers for storage/v1.30.0 are as fetched (2026-12-13),
        # with the / unencoded. A Go repository: no CITATION.cff, no
        # Cargo.toml (both 404), so the author is the forge owner's name.
        f = StubFetcher({
            GCG: fixture("github-repo-googleapis-google-cloud-go.json"),
            GCG + "/git/ref/tags/storage/v1.30.0":
                fixture("github-ref-googleapis-google-cloud-go-storage-v1.30.0.json"),
            GCG + "/commits/refs/tags/storage/v1.30.0":
                fixture("github-commit-googleapis-google-cloud-go-storage-v1.30.0.json"),
            "https://api.github.com/users/googleapis": fixture("github-user-googleapis.json")})
        key, e, log = self.add("https://github.com/googleapis/google-cloud-go", f,
                               tag="storage/v1.30.0")
        self.assertEqual(key, "googleapis2023google")
        self.assertEqual(e.fields, [
            ("author", "{{Google APIs}}"),
            ("title", "{google-cloud-go}"),
            ("year", "{2023}"),
            ("url", "{https://github.com/googleapis/google-cloud-go}"),
            ("note", "{Version storage/v1.30.0, commit %s, 2023-03-15}" % GCG_SHA)])
        self.assertEqual([u for u, _ in f.urls], [
            GCG, GCG + "/git/ref/tags/storage/v1.30.0",
            GCG + "/commits/refs/tags/storage/v1.30.0",
            GCG + "/contents/CITATION.cff?ref=" + GCG_SHA,
            GCG + "/contents/Cargo.toml?ref=" + GCG_SHA,
            "https://api.github.com/users/googleapis"])
        self.assertIn("the repository has no Cargo.toml at its root", log)
        self.assertTrue(any("ask the owner" in m for m in log))

    def test_tag_not_taken_for_a_branch(self):
        # A name that is a tag and a branch: /commits/<name> would be
        # ambiguous; the commit comes from /commits/refs/tags/<name> only.
        f = wgpu_fetcher({WGPU + "/commits/v31.0.1": "not asked for"})
        _, e, _ = self.add("https://github.com/gfx-rs/wgpu", f, tag="v31.0.1")
        self.assertIn(WGPU_SHA, e.value("note"))
        self.assertNotIn(WGPU + "/commits/v31.0.1", [u for u, _ in f.urls])

    def test_cff_read_at_the_tag(self):
        f = wgpu_fetcher({WGPU + "/contents/CITATION.cff?ref=" + WGPU_SHA:
                          fixture("cff-matplotlib.cff")})
        _, e, log = self.add("https://github.com/gfx-rs/wgpu", f, tag="v31.0.1")
        self.assertEqual(e.value("author"), "{The Matplotlib Development Team}")
        self.assertEqual(e.value("note"), "Version v31.0.1, commit %s, 2026-12-05" % WGPU_SHA)
        self.assertNotIn(WGPU + "/contents/Cargo.toml?ref=" + WGPU_SHA, [u for u, _ in f.urls])
        with self.assertRaises(bibtool.BibError) as cm:
            self.add("https://github.com/gfx-rs/wgpu", f, tag="v31.0.1",
                     cargo_toml="wgpu/Cargo.toml")
        self.assertIn("--cargo-toml is only for entries without one", str(cm.exception))

    def test_untagged_prints_reminder(self):
        _, _, log = self.add("https://github.com/Lokathor/bytemuck", StubFetcher({
            BYTEMUCK: fixture("github-repo-lokathor-bytemuck.json"),
            BYTEMUCK + "/commits/main": fixture("github-commit-lokathor-bytemuck-v1.25.2.json"),
            BYTEMUCK + "/contents/Cargo.toml?ref=" + BYTEMUCK_SHA: fixture("cargo-bytemuck.toml")}))
        self.assertTrue(any("no TAG= given" in m and "Cargo.lock" in m for m in log))

    def test_note_rule(self):
        def problems(note):
            e = bibtool.Entry("misc", "testauthor2026wgpu", [
                ("author", "{Testauthor, Ann}"), ("title", "{wgpu}"), ("year", "{2026}"),
                ("url", "{https://github.com/gfx-rs/wgpu}"), ("note", "{%s}" % note)])
            return bibtool.check_bib(bib_of(e))
        for good in ("Commit %s, 2026-12-05" % WGPU_SHA,
                     "Version v31.0.1, commit %s, 2026-12-05" % WGPU_SHA,
                     r"Version wgpu\_core-v0.19+x/1, commit %s, 2026-12-05" % WGPU_SHA):
            self.assertEqual(problems(good), [], good)
        for bad in ("Version v31.0.1, 2026-12-05",
                    "Version v31.0.1 commit %s, 2026-12-05" % WGPU_SHA,
                    "Version , commit %s, 2026-12-05" % WGPU_SHA,
                    "Version v1_0, commit %s, 2026-12-05" % WGPU_SHA,
                    "version v1, commit %s, 2026-12-05" % WGPU_SHA,
                    "Version v1, Commit %s, 2026-12-05" % WGPU_SHA):
            self.assertEqual(len(problems(bad)), 1, bad)
            self.assertIn("Version <tag>, commit <40-hex sha>", problems(bad)[0])

    def test_options_only_for_software_url(self):
        for argv in (["add", "--doi", "10.1/x", "--tag", "v1"],
                     ["add", "--url", "https://proceedings.mlr.press/v306/afshani26a.html",
                      "--cargo-toml", "Cargo.toml"],
                     ["add", "--manual", "webpage", "--tag", "v1"]):
            quiet = io.StringIO()
            with contextlib.redirect_stderr(quiet):
                self.assertEqual(bibtool.main(argv + ["--bib", os.devnull]), 1, argv)
            self.assertIn("is only for a software --url", quiet.getvalue(), argv)


CARGO_MEMBER = '[package]\nname = "member"\nauthors.workspace = true\n'
CARGO_ROOT = ('[workspace]\nmembers = ["member"]\n\n[workspace.package]\n'
              'authors = ["The Example Developers"]\nversion = "1.0.0"\n')


class CargoTomlTest(unittest.TestCase):
    """Authors from Cargo.toml (--cargo-toml, CARGO_TOML=). The real files
    are fixtures/cargo-*.toml; the TOML written inline here is made up."""

    def authors(self, text):
        return bibtool.cargo_authors(text, "Cargo.toml")

    def add(self, files, cargo_toml=None, author=None):
        """wgpu at v31.0.1, its files at the tag replaced by `files`."""
        extra = {WGPU + "/contents/%s?ref=%s" % (k, WGPU_SHA): v for k, v in files.items()}
        f = wgpu_fetcher(extra)
        log = []
        e = bibtool.fetch_url("https://github.com/gfx-rs/wgpu", bibtool.BibFile("", [], []), f,
                              log=log.append, tag="v31.0.1", cargo_toml=cargo_toml,
                              author=author)
        return e, f, log

    def test_real_files(self):
        self.assertEqual(self.authors(fixture("cargo-bytemuck.toml"))["package"],
                         ["Lokathor <zefria@gmail.com>"])
        for name in ("cargo-wgpu-root.toml", "cargo-wgpu.toml", "cargo-rug.toml"):
            got = self.authors(fixture(name))
            self.assertIsNone(got["package"], name)
            self.assertIsNone(got["workspace"], name)
        self.assertFalse(self.authors(fixture("cargo-wgpu-root.toml"))["has_package"])
        self.assertTrue(self.authors(fixture("cargo-rug.toml"))["has_package"])

    def test_forms_read(self):
        text = ('# a comment, authors = ["Not, Read"]\n[package]\nname = "x"  # trailing\n'
                'description = """\n[not a table]\nauthors = ["no"]"""\n'
                "authors = [\n  \"Ann Testauthor <ann@example.org>\",  # first\n"
                "  'Bob \\u00d6ther',\n  \"Cy \\u00d6ther\",\n]\n"
                '[package.metadata.docs.rs]\nall-features = true\n'
                "[target.'cfg(unix)'.dependencies]\nlibc = { version = \"0.2\" }\n")
        self.assertEqual(self.authors(text)["package"],
                         ["Ann Testauthor <ann@example.org>", "Bob \\u00d6ther", "Cy \u00d6ther"])
        self.assertEqual(self.authors(CARGO_MEMBER)["package"], bibtool.CARGO_WORKSPACE)
        self.assertEqual(self.authors('[package]\nauthors = { workspace = true }\n')["package"],
                         bibtool.CARGO_WORKSPACE)
        self.assertEqual(self.authors(CARGO_ROOT)["workspace"], ["The Example Developers"])
        self.assertEqual(self.authors('[package]\nauthors = []\n')["package"], [])

    def test_author_field(self):
        self.assertEqual(bibtool.cargo_author_field(
            ["Ann Testauthor <ann@example.org>", "Bob Other", "The Example Project Developers",
             "example contributors", "The Example Team", "Example Authors", "Big Project"], "C"),
            "Ann Testauthor and Bob Other and {The Example Project Developers} and "
            "{example contributors} and {The Example Team} and {Example Authors} and "
            "{Big Project}")
        for bad in ("Testauthor, Ann", "Ann and Bob", "<ann@example.org>", "", "Ann <a> b",
                    "{Ann}"):
            with self.assertRaises(bibtool.BibError, msg=bad):
                bibtool.cargo_author_field([bad], "C")

    def test_forms_refused(self):
        for text in ('[package.authors]\nx = "y"\n',
                     'package.authors = ["Ann"]\n',
                     'package = { authors = ["Ann"] }\n',
                     '[workspace]\npackage.authors = ["Ann"]\n',
                     '[package]\nauthors = "Ann"\n',
                     '[package]\nauthors = ["""Ann"""]\n',
                     '[package]\nauthors = [1]\n',
                     '[package]\nauthors = ["Ann"]\nauthors = ["Bob"]\n',
                     '[package]\nauthors.workspace = false\n',
                     '[workspace.package]\nauthors.workspace = true\n',
                     '[package]\nauthors = ["Ann\n',
                     '[package]\nauthors = ["Ann"\n',
                     '[package]\nauthors = ["A\\qB"]\n',
                     '[package] x\n',
                     '[package]\njust words\n'):
            with self.assertRaises(bibtool.BibError, msg=text):
                self.authors(text)

    def test_workspace_followed(self):
        e, f, log = self.add({"member/Cargo.toml": CARGO_MEMBER, "Cargo.toml": CARGO_ROOT},
                             cargo_toml="member/Cargo.toml")
        self.assertEqual(e.value("author"), "{The Example Developers}")
        self.assertTrue(any("[workspace.package], which member/Cargo.toml's authors.workspace = "
                            "true names" in m for m in log))
        self.assertTrue(any("ask the owner" in m for m in log))
        self.assertNotIn("https://api.github.com/users/gfx-rs", [u for u, _ in f.urls])
        with self.assertRaises(bibtool.BibError) as cm:  # the root has no authors
            self.add({"member/Cargo.toml": CARGO_MEMBER}, cargo_toml="member/Cargo.toml")
        self.assertIn("[workspace.package] has no authors", str(cm.exception))
        with self.assertRaises(bibtool.BibError) as cm:  # no root Cargo.toml
            self.add({"member/Cargo.toml": CARGO_MEMBER, "Cargo.toml": None},
                     cargo_toml="member/Cargo.toml")
        self.assertIn("no Cargo.toml at its root", str(cm.exception))

    def test_workspace_root_by_default(self):
        e, _, log = self.add({"Cargo.toml": CARGO_ROOT})
        self.assertEqual(e.value("author"), "{The Example Developers}")
        self.assertTrue(any("a workspace root, no [package]" in m for m in log))

    def test_named_file_missing_or_bad(self):
        with self.assertRaises(bibtool.BibError) as cm:
            self.add({}, cargo_toml="nothere/Cargo.toml")
        self.assertIn("no nothere/Cargo.toml at commit %s" % WGPU_SHA, str(cm.exception))
        for bad in ("../Cargo.toml", "wgpu/cargo.toml", "/Cargo.toml", "wgpu/Cargo.toml/x",
                    "Cargo.toml?x"):
            with self.assertRaises(bibtool.BibError, msg=bad):
                bibtool.check_cargo_toml(bad)

    def test_unusual_root_falls_back_to_owner(self):
        # Without CARGO_TOML=, the root Cargo.toml is read for every
        # repository; one bibtool cannot use never makes `add` fail.
        for text, why in (
                ('[package]\nauthors = "Ann"\n', "a form bibtool does not read"),
                ('[package]\nauthors.workspace = true\n', "[workspace.package] has no authors"),
                ('[package]\nauthors = ["Testauthor, Ann"]\n', "would be misread by BibTeX"),
                ('not toml at all\n', "neither a table header nor key = value"),
                ('[package]\nauthors = []\n', "gives no authors")):
            e, f, log = self.add({"Cargo.toml": text})
            self.assertEqual(e.value("author"), "{Rust Graphics Mages}", text)
            self.assertTrue(any(why in m for m in log), (text, log))
            self.assertTrue(any("ask the owner" in m for m in log), text)
            self.assertIn("https://api.github.com/users/gfx-rs", [u for u, _ in f.urls])
        # Named with CARGO_TOML=, the same file is refused: it was asked for.
        with self.assertRaises(bibtool.BibError) as cm:
            self.add({"wgpu/Cargo.toml": '[package]\nauthors = "Ann"\n'},
                     cargo_toml="wgpu/Cargo.toml")
        self.assertIn("a form bibtool does not read", str(cm.exception))

    def test_root_not_text_falls_back_but_failed_fetch_stops(self):
        url = WGPU + "/contents/Cargo.toml?ref=" + WGPU_SHA

        def fetcher_raising(err):
            stub = wgpu_fetcher()

            def f(u, accept):
                if u == url:
                    stub.urls.append((u, accept))
                    raise err
                return stub(u, accept)
            return f
        log = []
        e = bibtool.fetch_url("https://github.com/gfx-rs/wgpu", bibtool.BibFile("", [], []),
                              fetcher_raising(bibtool.NotText("fetching %s: not UTF-8" % url)),
                              log=log.append, tag="v31.0.1")
        self.assertEqual(e.value("author"), "{Rust Graphics Mages}")
        self.assertTrue(any("the root Cargo.toml is not used" in m for m in log))
        with self.assertRaises(bibtool.BibError) as cm:  # a rate limit is not a fallback
            bibtool.fetch_url("https://github.com/gfx-rs/wgpu", bibtool.BibFile("", [], []),
                              fetcher_raising(bibtool.BibError("fetching %s failed: HTTP 403"
                                                               % url)), tag="v31.0.1")
        self.assertIn("HTTP 403", str(cm.exception))

    def test_fetch_refuses_bytes_that_are_not_text(self):
        class Response(io.BytesIO):
            def __enter__(self):
                return self

            def __exit__(self, *a):
                return False
        urllib.request.urlopen = lambda req, timeout=None: Response(b"\xff\xfe[package]")
        try:
            with self.assertRaises(bibtool.NotText):
                bibtool.fetch("https://example.org/Cargo.toml")
        finally:
            urllib.request.urlopen = _no_network

    def test_no_cargo_toml_uses_owner(self):
        e, _, log = self.add({"Cargo.toml": None})
        self.assertEqual(e.value("author"), "{Rust Graphics Mages}")
        self.assertIn("the repository has no Cargo.toml at its root", log)

    def test_author_option_wins(self):
        e, f, log = self.add({"Cargo.toml": '[package]\nauthors = ["Bob Other"]\n'},
                             author="Testauthor, Ann")
        self.assertEqual(e.value("author"), "Testauthor, Ann")
        self.assertNotIn(WGPU + "/contents/Cargo.toml?ref=" + WGPU_SHA, [u for u, _ in f.urls])
        with self.assertRaises(bibtool.BibError):
            self.add({}, cargo_toml="wgpu/Cargo.toml", author="Testauthor, Ann")


class NameSplitTest(unittest.TestCase):
    """--pdf --author that re-splits a name the source swapped (Crossref's
    record for 10.1145/800076.802486 gives "Jia-Wei, Hong"). The PDF name
    is a test input."""

    DOI = "10.1145/800076.802486"
    FIXED = "Hong, Jia-Wei and Kung, H. T."

    def setUp(self):
        self.fetcher = StubFetcher(doi_responses(self.DOI, "jiawei1981complexity"))
        self.log = []

    def add(self, bib=None, **kw):
        bib = bib if bib is not None else bibtool.BibFile("", [], [])
        e = bibtool.fetch_doi(self.DOI, self.fetcher)
        return bib, bibtool.add_entry(bib, e, log=self.log.append, **kw)

    def test_fetched_key_and_fix_on_add(self):
        self.assertEqual(self.add()[1], "jiawei1981complexity")
        bib, key = self.add(author=self.FIXED, pdf="hong1981.pdf")
        self.assertEqual(key, "hong1981complexity")
        self.assertEqual(bib.entries[0].value("author"), self.FIXED)
        self.assertEqual(bibtool.check_bib(bibtool.parse(bib.text())), [])

    def test_only_a_resplit_is_accepted(self):
        for bad in ("Hong, Jia-Wei", "Hong, Jia-Wei and Kung, H. T. and Other, A",
                    "Hong, Jiawei and Kung, H. T.", "Kung, H. T. and Hong, Jia-Wei",
                    "Testauthor, Ann and Kung, H. T."):
            with self.assertRaises(bibtool.BibError, msg=bad) as cm:
                self.add(author=bad, pdf="hong1981.pdf")
            self.assertIn("may only re-split", str(cm.exception))
        self.add(author="hong, jia wei and Kung, H.T.", pdf="hong1981.pdf")  # case, punctuation

    def test_refresh_rekeys(self):
        bib, key = self.add()
        bib = bibtool.parse(bib.text())

        def refresh(**kw):
            return bibtool.refresh_entry(bib, key, self.fetcher, log=self.log.append,
                                         author=self.FIXED, pdf="hong1981.pdf", **kw)

        with self.assertRaises(bibtool.BibError) as cm:
            refresh()
        self.assertIn("jiawei1981complexity to hong1981complexity", str(cm.exception))
        self.assertEqual(refresh(rekey=True), "hong1981complexity")
        e = bib.entries[0]
        self.assertEqual((e.value("author"), e.value(bibtool.PDF_FIELD)),
                         (self.FIXED, "hong1981.pdf"))


class PmlrTest(unittest.TestCase):
    PAGE = "https://proceedings.mlr.press/v306/afshani26a.html"

    def setUp(self):
        self.fetcher = StubFetcher({self.PAGE: fixture("pmlr-v306-afshani26a.html")})
        self.log = []

    def add(self, bib=None, **kw):
        bib = bib if bib is not None else bibtool.BibFile("", [], [])
        e = bibtool.fetch_pmlr(self.PAGE, self.fetcher, self.log.append)
        return bib, bibtool.add_entry(bib, e, log=self.log.append, **kw)

    def test_add(self):
        bib, key = self.add()
        self.assertEqual(key, "afshani2026benefits")
        e = bibtool.parse(bib.text()).entries[0]
        self.assertEqual(e.entry_type, "inproceedings")
        self.assertEqual([n for n, _ in e.fields],
                         ["title", "author", "booktitle", "pages", "year", "editor", "volume",
                          "series", "month", "publisher", "url"])
        self.assertTrue(e.value("title").startswith("The benefits of full data shuffle, now "
                                                    "with optimal {I}/{O} cost: $k$-wise"))
        self.assertTrue(e.value("author").startswith("Afshani, Peyman and Chowdhury, Rezaul"))
        self.assertEqual(e.value("booktitle"),
                         "Proceedings of the 43rd International Conference on Machine Learning")
        self.assertEqual((e.get("month"), e.value("volume"), e.value("url")),
                         ("jul", "306", self.PAGE))
        self.assertEqual(bibtool.check_bib(bibtool.parse(bib.text())), [])
        text = "\n".join(self.log)
        for msg in ("dropped abstract", "dropped pdf", "fetched: {06--11 Jul}", "written: jul",
                    "@InProceedings -> @inproceedings"):
            self.assertIn(msg, text)

    def test_month(self):
        self.assertEqual(bibtool._pmlr_month("{30 Jun--05 Jul}", lambda m: None), None)
        self.assertEqual(bibtool._pmlr_month("{12--18 July}", lambda m: None), "jul")
        self.assertEqual(bibtool._pmlr_month("{2026}", lambda m: None), None)

    def test_url_shapes(self):
        self.assertEqual(bibtool.parse_pmlr_url("http://proceedings.mlr.press/v306/afshani26a.html"),
                         self.PAGE)
        for bad in ("https://proceedings.mlr.press/v306/", "https://proceedings.mlr.press/v306/"
                    "afshani26a/afshani26a.pdf", self.PAGE + "?x=1", "https://example.org/v1/a.html"):
            with self.assertRaises(bibtool.BibError, msg=bad):
                bibtool.parse_pmlr_url(bad)
        self.assertTrue(bibtool.is_pmlr_url(self.PAGE))
        self.assertFalse(bibtool.is_pmlr_url("https://github.com/a/b"))

    def test_page_must_name_itself(self):
        page = fixture("pmlr-v306-afshani26a.html")
        other = "https://proceedings.mlr.press/v306/other26a.html"
        with self.assertRaises(bibtool.BibError) as cm:
            bibtool.fetch_pmlr(other, StubFetcher({other: page}))
        self.assertIn("names url", str(cm.exception))
        with self.assertRaises(bibtool.BibError) as cm:
            bibtool.fetch_pmlr(self.PAGE, StubFetcher({self.PAGE: "<html></html>"}))
        self.assertIn("no BibTeX block", str(cm.exception))

    def test_duplicate_and_overrides(self):
        bib, _ = self.add()
        with self.assertRaises(bibtool.BibError) as cm:
            self.add(bib)
        self.assertIn("already in the bibliography as afshani2026benefits", str(cm.exception))
        bibtool.check_overrides("pmlr", title="T", pdf="x.pdf")
        with self.assertRaises(bibtool.BibError):
            bibtool.check_overrides("pmlr", author="A, B", pdf="x.pdf")

    def test_refresh(self):
        bib, key = self.add()
        bib = bibtool.parse(bib.text())
        before = bib.text()
        self.assertEqual(bibtool.refresh_entry(bib, key, self.fetcher, log=self.log.append), key)
        self.assertEqual(bib.text(), before)
        self.assertIn("no field changed", self.log)


class ManualTest(unittest.TestCase):
    """--manual entries. Field values are made-up test inputs; the handle
    lookup is served from a real Handle System answer."""

    HANDLE = "https://hdl.handle.net/2152/3170"
    API = "https://hdl.handle.net/api/handles/2152/3170"
    COPY = "https://example.org/~testauthor/paper.pdf"

    def setUp(self):
        self.fetcher = StubFetcher({self.API: fixture("handle-2152-3170.json")})
        self.probed = []
        self.log = []

    def prober(self, url):
        self.probed.append(url)
        if "missing" in url:
            raise bibtool.BibError("fetching %s failed: HTTP 404 Not Found" % url)

    def make(self, entry_type="phdthesis", **kw):
        args = dict(pdf="testauthor2007.pdf", author="Testauthor, Ann", title="Cache-Efficient Things",
                    year="2007", url=self.HANDLE, school="The University of Testing")
        if entry_type == "inproceedings":
            args.update(school=None, url=self.COPY, booktitle="Proceedings of the 19th Test "
                        "Symposium (TEST 2008)", pages="501--510", year="2008")
        args.update(kw)
        return bibtool.manual_entry(entry_type, fetcher=self.fetcher, prober=self.prober,
                                    log=self.log.append, **args)

    def add(self, e, bib=None):
        bib = bib if bib is not None else bibtool.BibFile("", [], [])
        return bib, bibtool.add_entry(bib, e, log=self.log.append, pdf="testauthor2007.pdf")

    def test_thesis(self):
        bib, key = self.add(self.make())
        self.assertEqual(key, "testauthor2007cache")
        e = bibtool.parse(bib.text()).entries[0]
        self.assertEqual(e.entry_type, "phdthesis")
        self.assertEqual([n for n, _ in e.fields],
                         ["author", "title", "pdfsource", "school", "year", "url"])
        self.assertEqual((e.value("url"), e.value("pdfsource")), (self.HANDLE, "testauthor2007.pdf"))
        self.assertEqual(bibtool.check_bib(bibtool.parse(bib.text())), [])
        self.assertEqual(self.fetcher.urls, [(self.API, None)])
        self.assertEqual(self.probed, [])
        text = "\n".join(self.log)
        self.assertIn("points to https://repositories.lib.utexas.edu/handle/2152/3170", text)
        self.assertIn("school = {The University of Testing}", text)
        self.assertIn("no record is fetched", text)
        e = self.make("mastersthesis")
        self.assertEqual(e.entry_type, "mastersthesis")

    def test_inproceedings(self):
        bib, key = self.add(self.make("inproceedings", title="Provably Good Things & More"))
        e = bibtool.parse(bib.text()).entries[0]
        self.assertEqual(key, "testauthor2008provably")
        self.assertEqual([n for n, _ in e.fields],
                         ["author", "title", "pdfsource", "booktitle", "year", "pages", "url"])
        self.assertEqual(e.value("title"), r"Provably Good Things \& More")  # converted
        self.assertEqual(self.probed, [self.COPY])
        self.assertEqual(bibtool.check_bib(bibtool.parse(bib.text())), [])
        self.make("inproceedings", pages=None)  # pages are optional

    def test_refusals(self):
        cases = [
            ("article", {}, "--manual takes one of"),
            ("phdthesis", {"pdf": None}, "needs --pdf"),
            ("phdthesis", {"school": None}, "needs --school"),
            ("phdthesis", {"booktitle": "B"}, "--booktitle is not a field"),
            ("inproceedings", {"booktitle": None}, "needs --booktitle"),
            ("inproceedings", {"school": "S"}, "--school is not a field"),
            ("phdthesis", {"year": None}, "needs --year"),
            ("phdthesis", {"year": "2007-08"}, "four digits"),
            ("phdthesis", {"author": None}, "needs --author"),
            ("phdthesis", {"url": None}, "needs --url"),
            ("phdthesis", {"title": "Unbalanced {brace"}, "balanced braces"),
            ("inproceedings", {"pages": "pp. 501-510"}, "N--M"),
            ("phdthesis", {"url": "hdl:2152/3170"}, "http(s) URL"),
            ("phdthesis", {"url": "https://hdl.handle.net/2152/9999"}, "does not exist"),
            ("phdthesis", {"url": "https://hdl.handle.net/x?y"}, "expected a handle"),
            ("inproceedings", {"url": "https://example.org/missing.pdf"}, "HTTP 404"),
        ]
        for t, kw, msg in cases:
            with self.assertRaises(bibtool.BibError, msg=(t, kw)) as cm:
                self.make(t, **kw)
            self.assertIn(msg, str(cm.exception), (t, kw))

    def test_check(self):
        good = self.make()
        good.fields.append(("pdfsource", "{t.pdf}"))
        good.key = "testauthor2007cache"
        bad_type = entry(key="testauthor2020method", url="https://x", pdfsource="t.pdf")
        no_school = bibtool.Entry("phdthesis", "testauthor2021method", [
            ("author", "{Testauthor, Ann}"), ("title", "{A Method}"), ("year", "{2021}"),
            ("url", "{https://y}"), ("note", "{extra}"), ("pdfsource", "{t.pdf}")])
        problems = bibtool.check_bib(bib_of(good, bad_type, no_school))
        self.assertEqual(len(problems), 3, problems)
        self.assertIn("testauthor2020method: a manual entry", problems[0])
        self.assertIn("needs a school field", problems[1])
        self.assertIn("field note is not one of", problems[2])
        # A software entry with pdfsource is not a manual entry kind either.
        sw = bibtool.software_entry("{Org}", "tool", "2020", "https://github.com/o/tool", "a" * 40,
                                    "2020-01-01")
        sw.key, sw.fields = "org2020tool", sw.fields + [("pdfsource", "{t.pdf}")]
        self.assertTrue(any("howpublished must be" in p for p in bibtool.check_bib(bib_of(sw))))

    def test_refresh_refused(self):
        bib, key = self.add(self.make())
        with self.assertRaises(bibtool.BibError) as cm:
            bibtool.refresh_entry(bibtool.parse(bib.text()), key, self.fetcher, pdf="x.pdf")
        self.assertIn("manual entry", str(cm.exception))

    def test_command_line_refusals(self):
        with tempfile.TemporaryDirectory() as d:
            pdf = os.path.join(d, "t.pdf")
            with open(pdf, "w") as f:
                f.write("x")
            for argv, msg in (
                    (["--manual", "phdthesis", "--doi", "10.1/x"], "no DOI or arXiv id"),
                    (["--manual", "phdthesis", "--url",
                      "https://proceedings.mlr.press/v1/a.html"], "PMLR page is fetched"),
                    (["--doi", "10.1/x", "--year", "2020"], "--year is only for --manual"),
                    (["--manual", "phdthesis", "--pdf", pdf, "--author", "A, B", "--title",
                      "T", "--year", "2020", "--url", "https://hdl.handle.net/1/2"],
                     "needs --school")):
                err = io.StringIO()
                with contextlib.redirect_stderr(err):
                    rc = bibtool.main(["add"] + argv + ["--bib", os.path.join(d, "x.bib")])
                self.assertEqual(rc, 1, argv)
                self.assertIn(msg, err.getvalue(), argv)


class WebSourceTest(unittest.TestCase):
    """--manual webpage and talk (Shadertoy pages as web pages), and the
    url check with the Internet Archive fallback. Names, titles and dates
    are made-up test inputs; the archive's answers are real
    (wayback-available-*.json), and every site answer is a stub."""

    PAGE = "https://iquilezles.org/articles/fbm/"
    SHADER = "https://www.shadertoy.com/view/4ttSWf"
    SLIDES = "https://example.org/talks/testing.pdf"

    def setUp(self):
        self.fetcher = StubFetcher({
            self.wayback(self.PAGE): fixture("wayback-available-iquilezles-fbm.json"),
            self.wayback(self.SHADER): fixture("wayback-available-shadertoy-4ttSWf.json"),
            self.wayback("https://example.org/gone/"): fixture("wayback-available-none.json"),
        })
        self.site = {}  # url -> "404", "net" (a network error) or absent (2xx)
        self.probed = []
        self.log = []
        self.root = tempfile.mkdtemp(prefix="bibtool-test-")
        self.addCleanup(lambda: __import__("shutil").rmtree(self.root, True))
        os.makedirs(os.path.join(self.root, "notes", "shader"))
        with open(os.path.join(self.root, "notes", "shader", "NOTES.md"), "w") as f:
            f.write("# Notes\n")
        bibtool.configure({}, root=self.root)
        self.addCleanup(bibtool.configure, {})

    @staticmethod
    def wayback(url):
        return bibtool.WAYBACK_API + urllib.parse.quote(url, safe="")

    def prober(self, url):
        self.probed.append(url)
        answer = self.site.get(url)
        if answer == "404":
            raise bibtool.HttpStatus("fetching %s failed: HTTP 404 Not Found" % url)
        if answer == "403":
            raise bibtool.HttpStatus("fetching %s failed: HTTP 403 Forbidden" % url)
        if answer == "net":
            raise bibtool.BibError("fetching %s failed: <urlopen error no network>" % url)

    def make(self, kind="webpage", **kw):
        args = dict(pdf="page.pdf", author="Testauthor, Ann", title="{fBM}", year="2019",
                    url=self.PAGE, accessed="2026-12-13")
        if kind == "talk":
            args.update(title="Rendering Things on the {GPU}", year="2008", month="aug",
                        event="Testing Party 08", url=self.SLIDES)
        args.update(kw)
        return bibtool.manual_entry(kind, fetcher=self.fetcher, prober=self.prober,
                                    log=self.log.append, **args)

    def add(self, e, bib=None, pdf="page.pdf"):
        bib = bib if bib is not None else bibtool.BibFile("", [], [])
        key = bibtool.add_entry(bib, e, log=self.log.append, pdf=pdf)
        return bibtool.parse(bib.text()), key

    def test_webpage(self):
        bib, key = self.add(self.make())
        self.assertEqual(key, "testauthor2019fbm")
        e = bib.entries[0]
        self.assertEqual(e.entry_type, "misc")
        self.assertEqual([(n, e.value(n)) for n, _ in e.fields], [
            ("author", "Testauthor, Ann"), ("title", "{fBM}"), ("pdfsource", "page.pdf"),
            ("howpublished", "Web page"), ("year", "2019"), ("url", self.PAGE),
            ("note", "Accessed 2026-12-13")])
        self.assertEqual(bibtool.check_bib(bib), [])
        self.assertEqual(self.probed, [self.PAGE])
        self.assertEqual(self.fetcher.urls, [])  # the site answered: the archive is not asked
        text = "\n".join(self.log)
        self.assertIn("manual @misc entry (--manual webpage)", text)
        self.assertIn("howpublished = {Web page}", text)
        self.assertIn("url: %s answers" % self.PAGE, text)

    def test_webpage_without_year_takes_access_year(self):
        bib, key = self.add(self.make(year=None, accessed="2025-03-04"))
        self.assertEqual((key, bib.entries[0].value("year")), ("testauthor2025fbm", "2025"))
        self.assertIn("the access year 2025 is written", "\n".join(self.log))
        with self.assertRaises(bibtool.BibError) as cm:  # a talk needs its year
            self.make("talk", year=None)
        self.assertIn("needs --year", str(cm.exception))

    def test_talk(self):
        bib, key = self.add(self.make("talk", title="Rendering Things & Stuff"), pdf="talk.pdf")
        self.assertEqual(key, "testauthor2008rendering")
        e = bib.entries[0]
        self.assertEqual([(n, v) for n, v in e.fields], [
            ("author", "{Testauthor, Ann}"), ("title", "{Rendering Things \\& Stuff}"),
            ("pdfsource", "{talk.pdf}"), ("howpublished", "{Slides of a talk at Testing Party 08}"),
            ("year", "{2008}"), ("month", "aug"), ("url", "{%s}" % self.SLIDES),
            ("note", "{Accessed 2026-12-13}")])
        self.assertEqual(bibtool.check_bib(bib), [])
        self.assertIn("    month = aug", self.log)
        self.make("talk", month=None)  # month is optional

    def test_shadertoy_from_notes(self):
        self.site[self.SHADER] = "403"
        bib, key = self.add(self.make(pdf=None, notes="notes/shader/NOTES.md",
                                      author="{testuser}", title="Rainforest", year="2016",
                                      url="http://shadertoy.com/view/4ttSWf/"), pdf=None)
        self.assertEqual(key, "testuser2016rainforest")
        e = bib.entries[0]
        self.assertEqual([n for n, _ in e.fields],
                         ["author", "title", "notessource", "howpublished", "year", "url", "note"])
        self.assertEqual((e.value("notessource"), e.value("url")),
                         ("notes/shader/NOTES.md", self.SHADER))
        self.assertEqual(bibtool.check_bib(bib), [])
        text = "\n".join(self.log)
        self.assertIn("written in Shadertoy's one form, %s" % self.SHADER, text)
        self.assertIn("snapshot of it with status 200, of 2025-08-30", text)
        self.assertIn("read from the owner's notes notes/shader/NOTES.md", text)
        # An absolute path inside the project is recorded from the root.
        self.assertEqual(bibtool.check_notes(os.path.join(self.root, "notes/shader/NOTES.md")),
                         "notes/shader/NOTES.md")

    def test_refusals(self):
        cases = [
            ("webpage", {"accessed": None}, "needs --accessed"),
            ("talk", {"accessed": None}, "needs --accessed"),
            ("talk", {"event": None}, "needs --event"),
            ("webpage", {"event": "Party"}, "--event is not a field"),
            ("webpage", {"month": "aug"}, "--month is not a field"),
            ("webpage", {"booktitle": "B"}, "--booktitle is not a field"),
            ("talk", {"month": "August 22"}, "month macros"),
            ("webpage", {"accessed": "13.12.2026"}, "Accessed YYYY-MM-DD"),
            ("webpage", {"accessed": "2026-02-30"}, "is not a date"),
            ("webpage", {"accessed": "2999-01-01"}, "after today"),
            ("webpage", {"accessed": "2018-01-01"}, "before the year 2019"),
            ("webpage", {"pdf": None}, "--notes: the owner's NOTES.md"),
            ("webpage", {"notes": "notes/shader/NOTES.md"}, "--pdf or --notes, not both"),
            ("webpage", {"pdf": None, "notes": "notes/shader/NOTES.md"}, "only for a Shadertoy"),
            ("talk", {"pdf": None, "notes": "notes/shader/NOTES.md"}, "only for --manual webpage"),
            ("webpage", {"url": "https://www.shadertoy.com/user/testuser"}, "/view/<id>"),
            ("webpage", {"url": "https://shadertoy.com/view/4ttSWf?x=1"}, "/view/<id>"),
            ("webpage", {"url": "https://shadertoy.com:abc/view/4ttSWf"}, "/view/<id>"),
            ("webpage", {"url": "https://www.shadertoy.com:8080/view/4ttSWf"}, "/view/<id>"),
            ("webpage", {"author": None}, "needs --author"),
            ("webpage", {"title": None}, "needs --title"),
            ("webpage", {"url": None}, "needs --url"),
            ("talk", {"author": None}, "needs --author"),
            ("talk", {"title": None}, "needs --title"),
            ("talk", {"url": None}, "needs --url"),
            ("phdthesis", {"accessed": "2026-12-13", "school": "S"}, "--accessed is not a field"),
        ]
        for kind, kw, msg in cases:
            with self.assertRaises(bibtool.BibError, msg=(kind, kw)) as cm:
                self.make(kind, **kw)
            self.assertIn(msg, str(cm.exception), (kind, kw))
        # --notes off Shadertoy is refused before the site or the archive is
        # asked.
        self.probed = []
        with self.assertRaises(bibtool.BibError):
            self.make(pdf=None, notes="notes/shader/NOTES.md")
        self.assertEqual((self.probed, self.fetcher.urls), ([], []))
        self.assertEqual(bibtool.check_bib(bib_of(bibtool.Entry("misc", "x2020y", [
            ("author", "{X}"), ("title", "{Y}"), ("year", "{2020}"),
            ("url", "{https://shadertoy.com:abc/view/1}")])))[-1].split(": ", 2)[-1],
            "a Shadertoy url must be https://www.shadertoy.com/view/<id>, got "
            "'https://shadertoy.com:abc/view/1'")
        for path, msg in (("notes/shader/notes.md", "called NOTES.md"),
                          ("notes/../notes/shader/NOTES.md", "path from the project root"),
                          ("notes/other/NOTES.md", "names no file"),
                          ("/etc/NOTES.md", "inside the project")):
            with self.assertRaises(bibtool.BibError, msg=path) as cm:
                bibtool.check_notes(path)
            self.assertIn(msg, str(cm.exception), path)

    def test_url_archive_fallback(self):
        self.site[self.PAGE] = "404"
        self.assertEqual(self.make().value("url"), self.PAGE)
        self.assertEqual(self.fetcher.urls, [(self.wayback(self.PAGE), None)])
        text = "\n".join(self.log)
        self.assertIn("the site answered: fetching %s failed: HTTP 404" % self.PAGE, text)
        self.assertIn("snapshot of it with status 200, of 2026-12-07: http://web.archive.org/web/"
                      "20261207114608/https://iquilezles.org/articles/fbm/", text)
        self.assertNotIn("OWNER_CHECKED", text)

    def test_url_refused_then_owner_checked(self):
        gone = "https://example.org/gone/"
        self.site[gone] = "404"
        with self.assertRaises(bibtool.BibError) as cm:
            self.make(url=gone)
        msg = str(cm.exception)
        self.assertIn("the site: fetching %s failed: HTTP 404 Not Found" % gone, msg)
        self.assertIn("the Internet Archive: no snapshot with status 200 (%s)"
                      % self.wayback(gone), msg)
        self.assertIn("save a PDF of the page", msg)
        self.assertIn("OWNER_CHECKED=1", msg)
        self.assertIn("name it in the hand-over", msg)
        e = self.make(url=gone, owner_checked=True)
        self.assertEqual(e.value("url"), gone)
        text = "\n".join(self.log)
        self.assertIn("OWNER_CHECKED=1 (--owner-checked): accepted", text)
        self.assertIn("name this entry in the hand-over", text)
        # A snapshot that is not a 200 does not confirm the url; nor does an
        # archive that does not answer.
        other = "https://example.org/moved/"
        self.site[other] = "404"
        self.fetcher.responses[self.wayback(other)] = json.dumps(
            {"url": other, "archived_snapshots": {"closest": {
                "status": "302", "available": True, "timestamp": "20200101000000",
                "url": "http://web.archive.org/web/20200101000000/" + other}}})
        for url in (other, "https://example.org/unarchived/"):
            self.site[url] = "404"
            with self.assertRaises(bibtool.BibError, msg=url) as cm:
                self.make(url=url)
            self.assertIn("cannot confirm the url", str(cm.exception))

    def test_every_manual_kind_checks_alike(self):
        # The archive fallback and OWNER_CHECKED=1 hold for a paper or a
        # thesis as for a web page (owner, 2026-12-13).
        copy = "https://example.org/gone/"
        self.site[copy] = "404"
        args = dict(pdf="p.pdf", author="Testauthor, Ann", title="Things", year="2008",
                    url=copy, booktitle="Proceedings of Testing", fetcher=self.fetcher,
                    prober=self.prober, log=self.log.append)
        with self.assertRaises(bibtool.BibError) as cm:
            bibtool.manual_entry("inproceedings", **args)
        self.assertIn("the Internet Archive: no snapshot", str(cm.exception))
        e = bibtool.manual_entry("inproceedings", owner_checked=True, **args)
        self.assertEqual(e.value("url"), copy)
        self.site[self.PAGE] = "404"
        args.update(url=self.PAGE)
        self.assertEqual(bibtool.manual_entry("inproceedings", **args).value("url"), self.PAGE)

    def test_network_error_not_sent_to_archive(self):
        self.site[self.PAGE] = "net"
        with self.assertRaises(bibtool.BibError) as cm:
            self.make()
        self.assertIn("not asked (a network error", str(cm.exception))
        self.assertEqual(self.fetcher.urls, [])

    def test_probe_tells_status_from_network_error(self):
        def urlopen(req, timeout=None):
            if "status" in req.full_url:
                raise urllib.error.HTTPError(req.full_url, 404, "Not Found", {}, None)
            raise urllib.error.URLError("no network in tests")
        urllib.request.urlopen = urlopen
        try:
            with self.assertRaises(bibtool.HttpStatus):
                bibtool.probe("https://example.org/status")
            with self.assertRaises(bibtool.BibError) as cm:
                bibtool.probe("https://example.org/net")
            self.assertNotIsInstance(cm.exception, bibtool.HttpStatus)
        finally:
            urllib.request.urlopen = _no_network

    def test_check_rules(self):
        good = self.make()
        good.key, good.fields = "testauthor2019fbm", good.fields + [("pdfsource", "{p.pdf}")]
        self.assertEqual(bibtool.check_bib(bib_of(good)), [])

        def variant(key, change=None, drop=(), add=()):
            e = bibtool.Entry("misc", key, [(n, (change or {}).get(n, v)) for n, v in good.fields
                                            if n not in drop] + list(add))
            return bibtool.check_bib(bib_of(e))

        cases = [
            ({"note": "{Seen in 2026}"}, (), (), "note must be `Accessed YYYY-MM-DD`"),
            ({"note": "{Accessed 2026-13-01}"}, (), (), "is not a date"),
            ({"note": "{Accessed 2999-01-01}"}, (), (), "after today"),
            ({"note": "{Accessed 2018-01-01}"}, (), (), "before the year 2019"),
            ({}, ("note",), (), "needs a note field"),
            ({"howpublished": "{Online}"}, (), (), "howpublished must be"),
            ({"howpublished": "{Slides of a talk at }"}, (), (), "howpublished must be"),
            ({}, (), (("month", "aug"),), "field month is not one of"),
            ({}, (), (("notessource", "{notes/shader/NOTES.md}"),), "exactly one of"),
            ({}, ("pdfsource",), (("notessource", "{notes/shader/NOTES.md}"),),
             "only for a manual web page on www.shadertoy.com"),
            ({"url": "{https://shadertoy.com/view/4ttSWf}"}, (), (),
             "must be https://www.shadertoy.com/view/<id>"),
        ]
        for change, drop, add, msg in cases:
            problems = variant("testauthor2019fbm", change, drop, add)
            self.assertTrue(any(msg in p for p in problems), (change, drop, add, problems))
        shader = bibtool.Entry("misc", "testuser2016rainforest", [
            ("author", "{{testuser}}"), ("title", "{Rainforest}"),
            ("notessource", "{notes/shader/NOTES.md}"), ("howpublished", "{Web page}"),
            ("year", "{2016}"), ("url", "{%s}" % self.SHADER), ("note", "{Accessed 2026-12-13}")])
        self.assertEqual(bibtool.check_bib(bib_of(shader)), [])
        for notes, msg in (("notes/NOTES.md", "names no file"),
                           ("notes/shader/README.md", "called NOTES.md")):
            shader.fields[2] = ("notessource", "{%s}" % notes)
            problems = bibtool.check_bib(bib_of(shader))
            self.assertTrue(any(msg in p for p in problems), problems)
        talk = self.make("talk")
        talk.key, talk.fields = "testauthor2008rendering", talk.fields + [("pdfsource", "{t.pdf}")]
        self.assertEqual(bibtool.check_bib(bib_of(talk)), [])
        # A software entry pins a commit.
        sw = bibtool.software_entry("{Org}", "tool", "2020", "https://github.com/o/tool", "a" * 40,
                                    "2020-01-01")
        sw.key = "org2020tool"
        self.assertEqual(bibtool.check_bib(bib_of(sw)), [])
        sw.fields[-1] = ("note", "{Commit main, 2020-01-01}")
        self.assertIn("a software entry's note must be", bibtool.check_bib(bib_of(sw))[0])

    def test_add_refuses_what_check_rejects(self):
        # A stub entry that today's add accepted: a manual @misc web page
        # whose note is not `Accessed ...`. add leaves the file unchanged.
        other = entry(author="Otherauthor, Bob", title="Meshes", key="otherauthor2020meshes",
                      url="https://example.org/meshes")
        bib = bib_of(other)
        before = bib.text()
        stub = bibtool.Entry("misc", "new", [
            ("author", "{Testauthor, Ann}"), ("title", "{fBM}"), ("howpublished", "{Web page}"),
            ("year", "{2019}"), ("url", "{%s}" % self.PAGE), ("note", "{Seen in 2026}")])
        with self.assertRaises(bibtool.BibError) as cm:
            bibtool.add_entry(bib, stub, log=self.log.append, pdf="page.pdf")
        self.assertIn("the new entry testauthor2019fbm would fail `check`", str(cm.exception))
        self.assertIn("note must be `Accessed YYYY-MM-DD`", str(cm.exception))
        self.assertEqual(bib.text(), before)
        # refresh too: a re-fetched DOI record whose url breaks the Shadertoy
        # rule leaves the entry as it was.
        doi = "https://doi.org/10.1/x"
        old = entry(key="testauthor2020method", doi="10.1/x")
        bib = bib_of(old)
        before = bib.text()
        fetcher = StubFetcher({doi: "@article{x, author = {Testauthor, Ann}, title = {A Method "
                                    "for Things}, year = {2020}, doi = {10.1/x}, url = "
                                    "{https://shadertoy.com/view/abc}}",
                               (doi, bibtool.CSL_JSON): "{}"})
        with self.assertRaises(bibtool.BibError) as cm:
            bibtool.refresh_entry(bib, old.key, fetcher)
        self.assertIn("the refreshed entry testauthor2020method would fail `check`",
                      str(cm.exception))
        self.assertEqual(bib.text(), before)

    def test_command_line(self):
        pdf = os.path.join(self.root, "page.pdf")
        with open(pdf, "w") as f:
            f.write("x")
        path = os.path.join(self.root, "x.bib")
        for argv, msg in (
                (["--doi", "10.1/x", "--accessed", "2026-12-13"], "--accessed is only for --manual"),
                (["--doi", "10.1/x", "--notes", "notes/shader/NOTES.md"], "--notes is only for"),
                (["--doi", "10.1/x", "--owner-checked"], "--owner-checked is only for --manual"),
                (["--manual", "webpage", "--notes", "notes/x/NOTES.md", "--author", "A, B",
                  "--title", "T", "--accessed", "2026-12-13", "--url", self.SHADER],
                 "names no file"),
                (["--manual", "talk", "--pdf", pdf, "--author", "A, B", "--title", "T",
                  "--year", "2008", "--accessed", "2026-12-13", "--url", self.SLIDES],
                 "needs --event")):
            err = io.StringIO()
            with contextlib.redirect_stderr(err):
                rc = bibtool.main(["add"] + argv + ["--bib", path])
            self.assertEqual(rc, 1, argv)
            self.assertIn(msg, err.getvalue(), argv)
        self.assertFalse(os.path.exists(path))


KEINERT_DOI = "10.2312/stag.20141233"


class EurographicsTest(unittest.TestCase):
    """DataCite's record of a paper in the Eurographics Digital Library
    (doi-keinert2014enhanced.bib and csl-keinert2014enhanced.json, as
    fetched from doi.org on 2026-12-13) is written as @inproceedings."""

    def setUp(self):
        self.fetcher = StubFetcher(doi_responses(KEINERT_DOI, "keinert2014enhanced"))

    def test_add_converts(self):
        bib = bibtool.BibFile("", [], [])
        log = []
        e = bibtool.fetch_doi(KEINERT_DOI, self.fetcher, log=log.append)
        self.assertEqual((e.entry_type, e.value("journal")), ("misc", KEINERT_VENUE))
        key = bibtool.add_entry(bib, e, log=log.append)
        self.assertEqual(key, "keinert2014enhanced")
        self.assertEqual(bib.text(), KEINERT_WRITTEN)
        text = "\n".join(log)
        self.assertIn("converted type:\n    fetched: @misc\n    written: @inproceedings", text)
        self.assertIn("converted journal:\n    fetched: journal = {%s}\n    written: "
                      "booktitle = {%s}" % (KEINERT_VENUE, KEINERT_VENUE), text)
        self.assertIn("converted pages:\n    fetched: (none; the url's handle ends .001-008)\n"
                      "    written: {1--8}", text)
        self.assertEqual(bibtool.check_bib(bibtool.parse(bib.text())), [])

    def test_only_eurographics_records(self):
        e = bibtool.parse_one(fixture("doi-keinert2014enhanced.bib"))
        for change in (("publisher", "{Another Publisher}"), ("journal", None), ("doi", None)):
            other = bibtool.Entry(e.entry_type, e.key,
                                  [(n, change[1] if n == change[0] else v)
                                   for n, v in e.fields if not (n == change[0] and
                                                                change[1] is None)])
            self.assertEqual(bibtool.eurographics_inproceedings(other), [], change)
            self.assertEqual(other.entry_type, "misc")

    def test_pages_only_from_the_entrys_own_handle(self):
        e = bibtool.parse_one(fixture("doi-keinert2014enhanced.bib"))
        for url in ("http://diglib.eg.org/handle/10.2312/stag.20141233",
                    "http://diglib.eg.org/handle/10.2312/other.20141234.001-008",
                    "https://example.org/handle/10.2312/stag.20141233.001-008"):
            other = bibtool.Entry(e.entry_type, e.key,
                                  [(n, "{%s}" % url if n == "url" else v) for n, v in e.fields])
            bibtool.eurographics_inproceedings(other)
            self.assertEqual((other.entry_type, other.get("pages")), ("inproceedings", None), url)
            self.assertEqual(other.value("booktitle"), KEINERT_VENUE)
        e = bibtool.parse_one(fixture("doi-keinert2014enhanced.bib"))
        e.fields.append(("pages", "{2--9}"))  # a record's own pages are kept
        bibtool.eurographics_inproceedings(e)
        self.assertEqual(e.value("pages"), "2--9")

    def test_check_refuses_misc_with_journal(self):
        e = bibtool.parse_one(fixture("doi-keinert2014enhanced.bib"))
        e.key = "keinert2014enhanced"
        e.raw = None
        problems = bibtool.check_bib(bib_of(e))
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("a @misc entry has a journal field", problems[0])
        ok = bibtool.parse_one(KEINERT_WRITTEN)
        self.assertEqual(bibtool.check_bib(bib_of(ok)), [])
        # Any @misc, whatever its publisher.
        other = entry(key="testauthor2020method", url="https://example.org/x",
                      journal="Some Journal")
        other.entry_type = "misc"
        self.assertTrue(any("journal field" in p for p in bibtool.check_bib(bib_of(other))))


KEINERT_VENUE = "Smart Tools and Apps for Graphics - Eurographics Italian Chapter Conference"
KEINERT_WRITTEN = """@inproceedings{keinert2014enhanced,
  doi = {10.2312/STAG.20141233},
  url = {http://diglib.eg.org/handle/10.2312/stag.20141233.001-008},
  author = {Keinert, Benjamin and Sch\u00e4fer, Henry and Kornd\u00f6rfer, Johann and Ganse, Urs and Stamminger, Marc},
  keywords = {I.3.5 [Computer Graphics], Curve, surface, solid, and object representations, Geometric algorithms, languages, and systems, I.3.7 [Computer Graphics], Three, Dimensional Graphics and Realism, Color, shading, shadowing, and texture},
  language = {en},
  title = {Enhanced Sphere Tracing},
  booktitle = {Smart Tools and Apps for Graphics - Eurographics Italian Chapter Conference},
  pages = {1--8},
  publisher = {The Eurographics Association},
  year = {2014},
}
"""


class IncollectionTest(unittest.TestCase):
    """--manual incollection: a book chapter online with no DOI (owner,
    2026-12-13). Names, titles and the url are made-up test inputs."""

    URL = "https://example.org/book/chapter01.html"

    def setUp(self):
        self.probed = []
        self.log = []

    def prober(self, url):
        self.probed.append(url)

    def make(self, **kw):
        args = dict(pdf="chapter01.pdf", author="Testauthor, Ann", title="Generating Things "
                    "on the {GPU}", year="2007", url=self.URL, booktitle="Test Gems 3",
                    editor="Testeditor, Bob", publisher="Testing-Wesley", chapter="1",
                    pages="7--37")
        args.update(kw)
        return bibtool.manual_entry("incollection", fetcher=StubFetcher({}), prober=self.prober,
                                    log=self.log.append, **args)

    def test_entry(self):
        bib = bibtool.BibFile("", [], [])
        key = bibtool.add_entry(bib, self.make(), log=self.log.append, pdf="chapter01.pdf")
        self.assertEqual(key, "testauthor2007generating")
        self.assertEqual(bib.text(), INCOLLECTION_WRITTEN)
        self.assertEqual(self.probed, [self.URL])
        self.assertEqual(bibtool.check_bib(bibtool.parse(bib.text())), [])
        self.assertIn("manual @incollection entry (--manual incollection)", "\n".join(self.log))
        e = self.make(editor=None, chapter=None, pages=None)  # optional
        self.assertEqual([n for n, _ in e.fields],
                         ["author", "title", "booktitle", "publisher", "year", "url"])

    def test_refusals(self):
        for kw, msg in (({"pdf": None}, "needs --pdf"),
                        ({"booktitle": None}, "needs --booktitle"),
                        ({"publisher": None}, "needs --publisher"),
                        ({"school": "S"}, "--school is not a field"),
                        ({"accessed": "2026-12-13"}, "--accessed is not a field"),
                        ({"pdf": None, "notes": "notes/NOTES.md"}, "--notes is only for --manual webpage"),
                        ({"chapter": "ch. 1"}, "--chapter must be"),
                        ({"editor": "Unbalanced {brace"}, "balanced braces"),
                        ({"pages": "pp. 7"}, "N--M")):
            with self.assertRaises(bibtool.BibError, msg=kw) as cm:
                self.make(**kw)
            self.assertIn(msg, str(cm.exception), kw)
        for opt in ("publisher", "editor", "chapter"):
            with self.assertRaises(bibtool.BibError, msg=opt) as cm:
                bibtool.manual_entry("inproceedings", "p.pdf", "Testauthor, Ann", "T", "2007",
                                     self.URL, booktitle="B", prober=self.prober,
                                     **{opt: "1"})
            self.assertIn("--%s is not a field" % opt, str(cm.exception))

    def test_check(self):
        good = bibtool.parse_one(INCOLLECTION_WRITTEN)
        self.assertEqual(bibtool.check_bib(bib_of(good)), [])
        bad = bibtool.Entry("incollection", "testauthor2007generating",
                            [(n, v) for n, v in good.fields if n != "publisher"]
                            + [("note", "{extra}")])
        problems = bibtool.check_bib(bib_of(bad))
        self.assertEqual(len(problems), 2, problems)
        self.assertIn("needs a publisher field", problems[0])
        self.assertIn("field note is not one of", problems[1])

    def test_command_line(self):
        with tempfile.TemporaryDirectory() as d:
            pdf = os.path.join(d, "chapter01.pdf")
            with open(pdf, "w") as f:
                f.write("x")
            for argv, msg in (
                    (["--doi", "10.1/x", "--publisher", "P"], "--publisher is only for --manual"),
                    (["--doi", "10.1/x", "--chapter", "1"], "--chapter is only for --manual"),
                    (["--manual", "incollection", "--pdf", pdf, "--author", "A, B", "--title",
                      "T", "--year", "2007", "--booktitle", "B", "--url", self.URL],
                     "needs --publisher")):
                err = io.StringIO()
                with contextlib.redirect_stderr(err):
                    rc = bibtool.main(["add"] + argv + ["--bib", os.path.join(d, "x.bib")])
                self.assertEqual(rc, 1, argv)
                self.assertIn(msg, err.getvalue(), argv)


INCOLLECTION_WRITTEN = """@incollection{testauthor2007generating,
  author = {Testauthor, Ann},
  title = {Generating Things on the {GPU}},
  pdfsource = {chapter01.pdf},
  booktitle = {Test Gems 3},
  editor = {Testeditor, Bob},
  publisher = {Testing-Wesley},
  year = {2007},
  chapter = {1},
  pages = {7--37},
  url = {https://example.org/book/chapter01.html},
}
"""


class UnknownHostTest(unittest.TestCase):
    """The refusal of URL= on a host bibtool does not fetch: one row of
    UNKNOWN_HOST_ADVICE each, and an unlisted host."""

    def refusal(self, url):
        with self.assertRaises(bibtool.BibError) as cm:
            bibtool.fetch_url(url, bibtool.BibFile("", [], []), fetcher=StubFetcher({}))
        msg = str(cm.exception)
        self.assertIn("URL= fetches software from GitHub and these GitLab instances", msg)
        self.assertIn("proceedings.mlr.press", msg)
        return msg

    def test_rows(self):
        for url, want in (
                ("https://www.shadertoy.com/view/4ttSWf", "MANUAL=webpage with a PDF of the page"),
                ("https://shadertoy.com/view/4ttSWf", "the owner's NOTES.md for the shader"),
                ("https://www.youtube.com/watch?v=x", "videos are not cited"),
                ("https://youtu.be/x", "videos are not cited"),
                ("https://www.bilibili.com/video/x", "videos are not cited"),
                ("https://bilibili.com/video/x", "videos are not cited"),
                ("https://m.youtube.com/watch?v=x", "videos are not cited"),
                ("https://crates.io/crates/x", "cite the crate's repository"),
                ("https://crates.io/crates/x", "URL=<repository> TAG=<tag>"),
                ("https://www.crates.io/crates/x", "cite the crate's repository"),
                ("https://example.org/page", "MANUAL=webpage or MANUAL=talk")):
            self.assertIn(want, self.refusal(url), url)
        self.assertIn("unknown host example.org", self.refusal("https://example.org/page"))


class CommandLineTest(unittest.TestCase):
    def test_check_exit_codes(self):
        quiet = io.StringIO()
        with tempfile.TemporaryDirectory() as d, contextlib.redirect_stdout(quiet), \
                contextlib.redirect_stderr(quiet):
            path = os.path.join(d, "x.bib")
            with open(path, "w", encoding="utf-8") as f:
                f.write(entry(author="Alpha, A", title="Meshes", key="alpha2020meshes", url="u").text() + "\n")
            self.assertEqual(bibtool.main(["check", "--bib", path]), 0)
            with open(os.path.join(d, bibtool.GRANDFATHERED_NAME), "w", encoding="utf-8") as f:
                f.write("# comment\nzzz\n")
            with open(path, "a", encoding="utf-8") as f:
                f.write("\n" + entry(author="Beta, B", title="Meshes", key="beta1", url="v").text() + "\n")
            self.assertEqual(bibtool.main(["check", "--bib", path]), 1)
            with open(os.path.join(d, bibtool.GRANDFATHERED_NAME), "a", encoding="utf-8") as f:
                f.write("beta1\n")
            self.assertEqual(bibtool.main(["check", "--bib", path]), 0)


def write_json(path, data):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        json.dump(data, f)


class ConfigTest(unittest.TestCase):
    """Settings read from workflow.json (module docstring, "Configuration")."""

    def project(self, bibtool_section=None, **top):
        d = tempfile.mkdtemp(prefix="bibtool-test-")
        self.addCleanup(lambda: __import__("shutil").rmtree(d, True))
        config = {"name": "demo", "bib": "tex/bib/demo.bib"}
        config.update(top)
        if bibtool_section is not None:
            config["bibtool"] = bibtool_section
        write_json(os.path.join(d, "workflow.json"), config)
        return d

    def test_defaults(self):
        d = self.project()
        got = bibtool.read_config(d)
        self.assertEqual(got, {"bib": os.path.join(d, "tex/bib/demo.bib"),
                               "user_agent": bibtool.DEFAULT_USER_AGENT,
                               "gitlab_hosts": (), "corrections": None})
        with configured():
            self.assertEqual(bibtool.GITLAB_HOSTS, ("gitlab.com", "i10git.cs.fau.de"))
            self.assertEqual(bibtool.USER_AGENT, "bibtool/1 (Python urllib)")
            self.assertIsNone(bibtool.DEFAULT_BIB)
            self.assertIsNone(bibtool.CORRECTIONS_PATH)

    def test_settings(self):
        d = self.project({"user_agent": "demo-bibtool/1 (Python urllib)",
                          "gitlab_hosts": ["gitlab.example.org", "gitlab.com",
                                           "gitlab.example.org"],
                          "corrections": "tex/bib/corrections.json", "bst": True})
        got = bibtool.read_config(d)
        self.assertEqual(got["user_agent"], "demo-bibtool/1 (Python urllib)")
        self.assertEqual(got["gitlab_hosts"], ("gitlab.example.org",))
        self.assertEqual(got["corrections"], os.path.join(d, "tex/bib/corrections.json"))
        with configured(**got):
            self.assertEqual(bibtool.GITLAB_HOSTS,
                             ("gitlab.com", "i10git.cs.fau.de", "gitlab.example.org"))
            self.assertEqual(bibtool.USER_AGENT, "demo-bibtool/1 (Python urllib)")
            self.assertEqual(bibtool.DEFAULT_BIB, os.path.join(d, "tex/bib/demo.bib"))
            self.assertEqual(bibtool.parse_forge_url("https://gitlab.example.org/g/p"),
                             ("gitlab", "gitlab.example.org", "g/p"))

    def test_bad_settings_refused(self):
        for section in ({"gitlab_host": []}, {"gitlab_hosts": "gitlab.example.org"},
                        {"gitlab_hosts": ["https://gitlab.example.org"]},
                        {"gitlab_hosts": ["GitLab.example.org"]}, {"gitlab_hosts": ["localhost"]},
                        {"user_agent": ""}, {"user_agent": "a\nb"}, {"user_agent": 1},
                        {"corrections": "/etc/corrections.json"},
                        {"corrections": "../corrections.json"}, {"corrections": ""},
                        {"bst": "yes"}, []):
            with self.assertRaises(bibtool.BibError, msg=repr(section)):
                bibtool.read_config(self.project(section))
        with self.assertRaises(bibtool.BibError):
            bibtool.read_config(self.project(bib="../outside.bib"))

    def test_user_agent_sent(self):
        sent = []

        def urlopen(req, timeout=None):
            sent.append(req.get_header("User-agent"))
            raise urllib.error.URLError("no network in tests")
        real = urllib.request.urlopen
        urllib.request.urlopen = urlopen
        try:
            with configured(user_agent="demo-bibtool/1 (Python urllib)"):
                with self.assertRaises(bibtool.BibError):
                    bibtool.fetch("https://doi.org/10.1/x")
                with self.assertRaises(bibtool.BibError):
                    bibtool.probe("https://example.org/thesis")
            with self.assertRaises(bibtool.BibError):
                bibtool.fetch("https://doi.org/10.1/x")
        finally:
            urllib.request.urlopen = real
        self.assertEqual(sent, ["demo-bibtool/1 (Python urllib)"] * 2
                         + ["bibtool/1 (Python urllib)"])

    def corrections(self, rows):
        d = self.project()
        path = os.path.join(d, "corrections.json")
        write_json(path, rows)
        return path

    def test_corrections_table(self):
        path = self.corrections([
            {"doi": "10.1/X", "field": "Author", "fetched": "Wrong, Ann",
             "written": "Right, Ann", "source": "the paper"},
            {"doi": "https://doi.org/10.1/x", "field": "pages", "fetched": None,
             "written": "e1", "source": "the record's JSON"}])
        self.assertEqual(bibtool.load_corrections(path), {"10.1/x": [
            ("author", "Wrong, Ann", "Right, Ann", "the paper"),
            ("pages", None, "e1", "the record's JSON")]})
        log = []
        with configured(corrections=path):
            e = entry(author="Wrong, Ann", doi="10.1/x")
            bibtool.apply_corrections(e, log.append)
            self.assertEqual((e.value("author"), e.value("pages")), ("Right, Ann", "e1"))
            self.assertEqual(len(log), 2)
            with self.assertRaises(bibtool.BibError) as cm:  # the source changed
                bibtool.apply_corrections(entry(author="Other, Ann", doi="10.1/x"))
            self.assertIn("corrections.json", str(cm.exception))
        # Without a table nothing is corrected.
        e = entry(author="Wrong, Ann", doi="10.1/x")
        bibtool.apply_corrections(e)
        self.assertEqual(e.value("author"), "Wrong, Ann")

    def test_corrections_applied_on_add(self):
        doi = "10.1007/pl00009321"
        path = self.corrections([
            {"doi": doi, "field": "author", "fetched": "Richard Shewchuk, Jonathan",
             "written": "Shewchuk, Jonathan Richard", "source": "the paper"},
            {"doi": doi, "field": "note", "fetched": None, "written": "A note",
             "source": "a test"}])
        log = []
        with configured(corrections=path):
            bib = bibtool.BibFile("", [], [])
            key = bibtool.add_entry(bib, bibtool.fetch_doi(doi, StubFetcher(
                doi_responses(doi, "shewchuk1997"))), log=log.append)
        e = bib.entries[0]
        self.assertEqual(key, "shewchuk1997adaptive")
        self.assertEqual((e.value("author"), e.value("note")),
                         ("Shewchuk, Jonathan Richard", "A note"))
        self.assertTrue(any(m.startswith("corrected author (from the paper)") for m in log))

    def test_bad_corrections_refused(self):
        good = {"doi": "10.1/x", "field": "author", "fetched": "A", "written": "B",
                "source": "s"}
        for rows in ({"10.1/x": []}, [good, good], [dict(good, extra=1)],
                     [{k: v for k, v in good.items() if k != "source"}],
                     [dict(good, written=None)], [dict(good, source="")], ["row"]):
            with self.assertRaises(bibtool.BibError, msg=repr(rows)):
                bibtool.load_corrections(self.corrections(rows))
        with self.assertRaises(bibtool.BibError):
            bibtool.load_corrections(os.path.join(self.project(), "missing.json"))

    def test_no_bib(self):
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            self.assertEqual(bibtool.main(["check"]), 1)
        self.assertIn("no --bib given", err.getvalue())

    def run_copy(self, d, args):
        """Run a copy of bibtool.py placed in project `d` as tools/bibtool/."""
        tool = os.path.join(d, "tools", "bibtool", "bibtool.py")
        os.makedirs(os.path.dirname(tool), exist_ok=True)
        with open(os.path.join(HERE, "bibtool.py"), "rb") as src, open(tool, "wb") as dst:
            dst.write(src.read())
        r = subprocess.run([sys.executable, tool] + args, cwd=d, stdout=subprocess.PIPE,
                           stderr=subprocess.STDOUT, universal_newlines=True)
        return r.returncode, r.stdout

    def test_reads_the_project_settings_at_run_time(self):
        d = self.project({"gitlab_hosts": ["gitlab.example.org"]})
        bib = os.path.join(d, "tex", "bib", "demo.bib")
        os.makedirs(os.path.dirname(bib))
        with open(bib, "w", encoding="utf-8") as f:
            f.write(entry(key="testauthor2020method", doi="10.1/x").text() + "\n")
        code, out = self.run_copy(d, ["check"])  # the default --bib is workflow.json's
        self.assertEqual(code, 0, out)
        self.assertIn("(1 entries)", out)
        d = self.project({"gitlab_hosts": "gitlab.example.org"})
        code, out = self.run_copy(d, ["check", "--bib", bib])  # a typo is never ignored
        self.assertEqual(code, 1, out)
        self.assertIn("bibtool.gitlab_hosts must be a list", out)


class ProjectConfigTest(unittest.TestCase):
    """The settings of the project this copy of bibtool belongs to."""

    def test_project_settings_are_valid(self):
        root = bibtool.find_root(HERE)
        if root is None:
            self.skipTest("no workflow.json above %s" % HERE)
        settings = bibtool.read_config(root)
        if settings["corrections"] is not None:
            bibtool.load_corrections(settings["corrections"])


if __name__ == "__main__":
    unittest.main()
