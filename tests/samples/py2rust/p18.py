d = {"a": 1, "b": 2}
d["c"] = 3
d["a"] = d["a"] + 10
print(d["a"])
print(len(d))
if "b" in d:
    print("has b")
if "z" in d:
    print("has z")
for k in d:
    print(k)
print(d)
