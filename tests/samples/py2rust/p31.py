s = "  Hello,World  "
t = s.strip().upper()
print(t)
print(s.strip().lower().replace("o", "0"))
print(s.strip().upper().startswith("HE"))
sep = ","
parts = s.strip().split(sep)
print(parts[0], parts[1])
glue = " / "
print(glue.join(parts))
u = glue.join(parts)
print(u.upper())
