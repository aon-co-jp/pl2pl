import unittest

import learn


class LearnTest(unittest.TestCase):
    def test_only_plain_expressions_are_allowed(self):
        self.assertTrue(learn.safe("abs({x} - {a0})"))
        self.assertTrue(learn.safe("(lambda v: math.copysign(1.0, v))({x})"))
        for bad in ['__import__("os")', "open({x})", "{x}.__class__", '"{0.__globals__}".format({x})', "9 ** 9 ** 9", "eval({x})", "(lambda __a: 1)({x})"]:
            self.assertFalse(learn.safe(bad), bad)

    def test_first_candidate_that_matches_is_adopted(self):
        results = {"bad": "differs", "good": "ok"}
        rules, log = learn.learn([{"key": "Int.f()", "ret": "Int", "py": ["abs", "len"]}], [], check=lambda k, r, py, w: results["bad" if py == "abs" else "good"])
        self.assertEqual([r["py"] for r in rules], ["len"])

    def test_gaps_are_counted(self):
        import pathlib
        import tempfile
        with tempfile.TemporaryDirectory() as d:
            p = pathlib.Path(d, "r.md")
            p.write_text("- メソッド `.foo()` は未対応か型が分からない(Int)\n" * 2, encoding="utf-8")
            self.assertEqual(learn.gaps([p]), [{"receiver": "Int", "method": "foo", "count": 2}])


if __name__ == "__main__":
    unittest.main()
