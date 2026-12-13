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
}
@string{foo = "bar"}
@misc{ testauthor2019fbm ,
  title = {y},
}
"""


class CheckSourcesTest(unittest.TestCase):
    def test_bib_keys(self):
        self.assertEqual(cs.bib_keys(BIB), {"quilez2008terrain", "testauthor2019fbm"})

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
                "// Source: https://iquilezles.org/articles/fbm/\n"
                "fn f() {}\n"
                "// Source: quilez2008terrain https://iquilezles.org/articles/terrainmarching/\n"
                "// Source: missing2020 https://example.org/\n"
                "    /// Source: no link here\n"
            )
            (root / "b.rs").write_text("//! Source: testauthor2019fbm https://iquilezles.org/articles/fbm/\n")
            (root / "c.txt").write_text("// Source: ignored\n")
            sources, problems = cs.check([root], cs.bib_keys(BIB), root=root)
            self.assertEqual(len(sources), 4)
            self.assertEqual(len(problems), 2)
            self.assertIn("a.wgsl:4: key `missing2020`", problems[0])
            self.assertIn("a.wgsl:5:", problems[1])


if __name__ == "__main__":
    unittest.main()
