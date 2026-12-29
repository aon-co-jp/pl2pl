# お知らせの処理(FastAPI と RMojo で共通)
def validate(title: str, day: str) -> str:
    t = title.strip()
    if len(t) == 0:
        return "empty title"
    if len(t) > 40:
        return "title too long"
    parts = day.split("-")
    if len(parts) != 3 or not all(p.isdigit() for p in parts):
        return "bad date"
    return ""

def latest(items: list, limit: int) -> list:
    ok = [n for n in items if validate(n["title"], n["day"]) == ""]
    ok.sort(key=lambda n: n["day"], reverse=True)
    return ok[:max(1, min(limit, 20))]
