def is_prime(n):
    if n < 2:
        return False
    i = 2
    while i * i <= n:
        if n % i == 0:
            return False
        i += 1
    return True
c = 0
for k in range(30):
    if is_prime(k):
        c += 1
print(c)
