import tempfile
import unittest
from pathlib import Path

from check_tasks import check

HEAD = '<!doctype html><html lang="ja"><head><meta name="viewport" content="width=device-width"></head><body>'
GOOD = {
    "news": '<ul id="news"><li><time datetime="2027-01-04">1/4</time> 新春</li><li><time datetime="2026-12-28">12/28</time> 休み</li></ul>',
    "videos": '<div class="videos"><a href="https://youtu.be/abcdefghijk">題名</a></div>',
    "tools": '<div data-tool="search"></div><div data-tool="translate"></div><script src="tools.js"></script>',
    "repair": "<p>直った</p>",
}
BAD = {
    "news": '<ul id="news"><li><time datetime="2026-01-01">a</time></li><li><time datetime="2027-01-01">b</time></li></ul>',
    "videos": '<div class="videos"><a href="https://youtu.be/abcdefghijk"></a></div>',
    "tools": '<div data-tool="search"></div>',
    "repair": '<div><p>閉じ忘れ</div><img src="missing.png">',
}


def run(task, body, js='fetch("/aruaru-api/x")'):
    with tempfile.TemporaryDirectory() as d:
        Path(d, "index.html").write_text(HEAD + body + "</body></html>", encoding="utf-8")
        Path(d, "tools.js").write_text(js, encoding="utf-8")
        return check(task, d)


class Tasks(unittest.TestCase):
    def test_good_pages_pass_and_bad_pages_fail(self):
        for task in GOOD:
            with self.subTest(task):
                self.assertEqual(run(task, GOOD[task]), [])
                self.assertTrue(run(task, BAD[task]))

    def test_html_injection_is_rejected(self):
        self.assertTrue(run("tools", GOOD["tools"], 'x.innerHTML = r; fetch("/aruaru-api/x")'))


if __name__ == "__main__":
    unittest.main()
