a = [3, 1, 4]
a.append(1)
a.append(5)
t = 0
for v in a:
    t += v
print(len(a), t, sum(a), a[2])
i = 0
while i < len(a):
    i += 1
print("done", i)
