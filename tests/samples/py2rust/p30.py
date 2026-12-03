s = "a,bb,ccc"
parts = s.split(",")
print(len(parts))
print(parts[0], parts[-1])
for p in parts:
    print(p, len(p))
t = "-".join(parts)
print(t)
print(s[::-1])
words = "  x  y ".split()
print("+".join(words))
