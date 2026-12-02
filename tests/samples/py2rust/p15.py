def collatz(n):
    steps = 0
    while n != 1:
        if n % 2 == 0:
            n = n // 2
        else:
            n = 3 * n + 1
        steps += 1
    return steps
best = 0
arg = 0
for k in range(1, 30):
    c = collatz(k)
    if c > best:
        best = c
        arg = k
print(arg, best)
print(0.1 + 0.2, 1 / 3, 2.0 ** 0.5, 100 / 8)
