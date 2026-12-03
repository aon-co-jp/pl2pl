s = "\x1c ab \x1f"
a = s.strip()
b = s.lstrip()
c = s.rstrip()
print(len(a), len(b), len(c))
