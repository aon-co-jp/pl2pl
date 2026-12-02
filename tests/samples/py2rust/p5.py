def fact(n):
    if n <= 1:
        return 1
    return n * fact(n - 1)
def gcd(a, b):
    while b != 0:
        a, b = b, a % b
    return a
i = 0
while True:
    i += 1
    if i % 2 == 0:
        continue
    if i > 7:
        break
    print(i, fact(i))
print(gcd(48, 18))
