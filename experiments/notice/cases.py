items = [
    {"title": " 開店します ", "day": "2026-12-01"},
    {"title": "", "day": "2026-12-02"},
    {"title": "年末の休み", "day": "2026-12-28"},
    {"title": "x" * 41, "day": "2026-12-29"},
    {"title": "bad", "day": "2026/12/30"},
    {"title": "新春", "day": "2027-01-04"},
]
for n in items:
    print(repr(validate(n["title"], n["day"])))
for limit in [0, 2, 99]:
    for n in latest(items, limit):
        print(limit, n["day"], n["title"].strip(), len(n["title"]))
    print("--")
print(f"total={len(latest(items, 20))}")
