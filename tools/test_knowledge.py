import json
import pathlib
import tempfile
import unittest

import knowledge


class KnowledgeTest(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        knowledge.ROOT = pathlib.Path(self.dir.name)
        config = {"sources": [{"url": "https://a", "pair": "p"}], "queries": [{"q": "laravel fastapi", "lang": "en", "pair": "p"}]}
        (knowledge.ROOT / "sources.json").write_text(json.dumps(config))

    def tearDown(self):
        self.dir.cleanup()

    def test_change_date_moves_only_when_headings_change(self):
        page = "<title>T</title><h1>A</h1><p>{}</p>"
        knowledge.watch(lambda _: page.format(1), "d1")
        self.assertEqual(knowledge.watch(lambda _: page.format(2), "d2")[0]["changed"], "d1")
        self.assertEqual(knowledge.watch(lambda _: "<h1>B</h1>", "d3")[0]["changed"], "d3")

    def test_search_keeps_only_related_https_results(self):
        results = [
            {"link": "https://x/laravel-fastapi", "title": "Guide <script>"},
            {"link": "https://x/cats", "title": "cats"},
            {"link": "http://x/laravel-fastapi", "title": "plain http"},
        ]
        rows = knowledge.search(lambda _: {"results": results}, "d1")
        self.assertEqual([r["url"] for r in rows], ["https://x/laravel-fastapi"])
        self.assertNotIn("<", rows[0]["title"])

    def test_digest_skips_copies_and_unchanged_pages(self):
        body = "<p>" + "Rust truncates integer division toward zero while Python floors the result. " * 3 + "</p>"
        knowledge.watch(lambda _: "<h1>A</h1>" + body, "d1")
        self.assertEqual(knowledge.digest(lambda _: "Rust truncates integer division toward zero while Python", lambda _: body), 0)
        ask = lambda _: "整数の割り算は丸める向きが違うので、負の数では補助関数を使って合わせる。"
        self.assertEqual(knowledge.digest(ask, lambda _: body), 1)
        self.assertEqual(knowledge.digest(ask, lambda _: body), 0)
        self.assertFalse(knowledge.load("notes_auto.jsonl")[0]["verified"])


if __name__ == "__main__":
    unittest.main()
