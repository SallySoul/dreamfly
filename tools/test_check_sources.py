#!/usr/bin/env python3
"""Unit tests for tools/check_sources.py (python3 tools/test_check_sources.py)."""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_sources as cs  # noqa: E402

BIB = """@article{quilez2008terrain,
  title = {x},
  url = {https://iquilezles.org/articles/terrainmarching/},
}
@string{foo = "bar"}
@misc{ testauthor2019fbm ,
  title = {y},
  url = "https://iquilezles.org/articles/fbm/",
}
@article{hart1996sphere,
  doi = {10.1007/S003710050084},
  url = {http://dx.doi.org/10.1007/s003710050084},
}
@misc{nolink2020,
  title = {z},
}
"""


class CheckSourcesTest(unittest.TestCase):
    def test_bib_keys(self):
        self.assertEqual(cs.bib_keys(BIB), {"quilez2008terrain", "testauthor2019fbm", "hart1996sphere", "nolink2020"})

    def test_bib_entries_links(self):
        entries = cs.bib_entries(BIB)
        self.assertEqual(entries["testauthor2019fbm"], {"iquilezles.org/articles/fbm"})
        self.assertEqual(entries["hart1996sphere"], {"doi.org/10.1007/s003710050084"})
        self.assertEqual(entries["nolink2020"], set())

    def test_link_id(self):
        same = ["https://www.w3.org/TR/WGSL/#texturegather", "http://w3.org/TR/WGSL", "https://www.w3.org/tr/wgsl/"]
        self.assertEqual({cs.link_id(u) for u in same}, {"w3.org/tr/wgsl"})
        self.assertEqual(cs.link_id("http://dx.doi.org/10.2312/STAG.20141233"), cs.link_id("https://doi.org/10.2312/stag.20141233"))
        self.assertNotEqual(cs.link_id("https://iquilezles.org/articles/fbm/"), cs.link_id("https://iquilezles.org/articles/fog/"))

    def test_parse_source(self):
        self.assertEqual(cs.parse_source("https://iquilezles.org/articles/fbm/"), (None, "https://iquilezles.org/articles/fbm/"))
        self.assertEqual(cs.parse_source("key2019 https://doi.org/10.1/x"), ("key2019", "https://doi.org/10.1/x"))
        for bad in ["", "key2019", "Quilez, fbm", "https://a https://b", "key https://a extra"]:
            with self.assertRaises(ValueError):
                cs.parse_source(bad)

    def test_check_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "a.wgsl").write_text(
                "// Source: https://example.org/no-entry/\n"
                "fn f() {}\n"
                "// Source: quilez2008terrain https://iquilezles.org/articles/terrainmarching/\n"
                "// Source: missing2020 https://example.org/\n"
                "    /// Source: no link here\n"
                "// Source: https://iquilezles.org/articles/fbm/\n"
                "// Source: quilez2008terrain https://iquilezles.org/articles/fbm/\n"
                "// Source: hart1996sphere https://doi.org/10.1007/s003710050084\n"
                "// Source: nolink2020 https://example.org/anything\n"
            )
            (root / "b.rs").write_text("//! Source: testauthor2019fbm https://iquilezles.org/articles/fbm/\n")
            (root / "c.txt").write_text("// Source: ignored\n")
            sources, problems = cs.check([root], cs.bib_entries(BIB), root=root)
            self.assertEqual(len(sources), 8)
            self.assertEqual(len(problems), 4, problems)
            self.assertIn("a.wgsl:4: key `missing2020`", problems[0])
            self.assertIn("a.wgsl:5:", problems[1])
            # A link alone that is an entry's: name its key.
            self.assertIn("a.wgsl:6: the link is `testauthor2019fbm`'s", problems[2])
            # A key whose entry has another link.
            self.assertIn("a.wgsl:7: the link is not `quilez2008terrain`'s", problems[3])


if __name__ == "__main__":
    unittest.main()
