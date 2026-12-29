"""aruaru-llm の Web 開発課題を自動で合否判定する。 Pass/fail checks for web tasks.
使い方 / usage: python3 -I check_tasks.py <task> <site_dir>
静的な検査のみ(ブラウザーでは動かさない)。 Static checks only; nothing is run in a browser."""
import re
import sys
from html.parser import HTMLParser
from pathlib import Path

VOID = {"meta", "link", "br", "img", "input", "hr", "source"}


class Page(HTMLParser):
    def __init__(self, text):
        super().__init__()
        self.tags, self.stack, self.errors, self.text = [], [], [], {}
        self.feed(text)
        self.close()
        self.errors += [f"閉じていないタグ: <{t}>" for t, _ in self.stack]

    def handle_starttag(self, tag, attrs):
        node = (tag, dict(attrs))
        self.tags.append(node)
        if tag not in VOID:
            self.stack.append(node)

    def handle_endtag(self, tag):
        if tag in VOID:
            return
        if not self.stack or self.stack[-1][0] != tag:
            self.errors.append(f"対応しない閉じタグ: </{tag}>")
            return
        self.stack.pop()

    def handle_data(self, data):
        for _, attrs in self.stack:
            self.text[id(attrs)] = self.text.get(id(attrs), "") + data

    def having(self, tag=None, **attrs):
        return [a for t, a in self.tags
                if (tag is None or t == tag) and all(a.get(k.rstrip("_").replace("_", "-")) == v for k, v in attrs.items())]


def classes(attrs):
    return (attrs.get("class") or "").split()


def common(page, site):
    """basic: どの課題でも守ること"""
    out = list(page.errors)
    if not any(a.get("lang") for a in page.having("html")):
        out.append("<html lang> がない")
    if not page.having("meta", name="viewport"):
        out.append("スマホ表示の viewport がない")
    for tag, attr in (("a", "href"), ("script", "src"), ("link", "href"), ("img", "src")):
        for a in page.having(tag):
            url = (a.get(attr) or "").strip()
            if url.lower().startswith("javascript:"):
                out.append(f"javascript: リンク: <{tag}>")
            elif url and not re.match(r"([a-z]+:|//|#|/)", url, re.I) and not (site / url.split("?")[0].split("#")[0]).is_file():
                out.append(f"ファイルがない: {url}")
    return out


def news(page, site):
    """basic: お知らせ欄。日付つきの項目が新しい順に1件以上"""
    box = page.having(id="news")
    if not box:
        return ['id="news" の欄がない']
    days = [a.get("datetime", "") for a in page.having("time")]
    if not days or not all(re.fullmatch(r"\d{4}-\d\d-\d\d", d) for d in days):
        return ['お知らせには <time datetime="YYYY-MM-DD"> が必要']
    return [] if days == sorted(days, reverse=True) else ["お知らせが新しい順でない"]


def videos(page, site):
    """applied: 動画一覧。1本ずつ題名つきの YouTube リンク(素人が1行で直せる形)"""
    links = [a for a in page.having("a") if re.match(r"https://(youtu\.be/|www\.youtube\.com/watch\?v=)[\w-]{11}", a.get("href") or "")]
    out = [] if links else ["YouTube のリンクがない"]
    out += [f"題名がない: {a['href']}" for a in links if not page.text.get(id(a), "").strip()]
    if not any("videos" in classes(a) for _, a in page.tags):
        out.append('class="videos" の一覧がない')
    return out


def tools(page, site):
    """advanced: 検索と翻訳の欄。同じ入口だけを呼び、結果を HTML として差し込まない"""
    out = [f'{n} の欄がない' for n in ("search", "translate") if not page.having(data_tool=n)]
    js = "".join(p.read_text(encoding="utf-8") for p in site.glob("*.js"))
    if "/aruaru-api/" not in js:
        out.append("JavaScript が /aruaru-api/ を呼んでいない")
    if re.search(r"innerHTML|insertAdjacentHTML|document\.write|\beval\(", js):
        out.append("受け取った文字を HTML として扱う書き方がある")
    return out


TASKS = {"news": news, "videos": videos, "tools": tools, "repair": lambda page, site: []}


def check(task, site):
    site = Path(site)
    page = Page((site / "index.html").read_text(encoding="utf-8"))
    return common(page, site) + TASKS[task](page, site)


if __name__ == "__main__":
    if len(sys.argv) != 3 or sys.argv[1] not in TASKS:
        sys.exit(__doc__)
    problems = check(sys.argv[1], sys.argv[2])
    print("PASS" if not problems else "FAIL\n- " + "\n- ".join(problems))
    sys.exit(1 if problems else 0)
