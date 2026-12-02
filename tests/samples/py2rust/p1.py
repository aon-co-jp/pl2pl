# basic
n = 10
s = 0
for i in range(1, n + 1):
    s += i * i
print("sum", s)
x = 7 / 2
print(x, n // 3, n % 3, 2 ** 10)
k = 0
while k < 3:
    k += 1
if s > 100:
    print("big")
elif s > 50:
    print("mid")
else:
    print("small")
def sq(a):
    return a * a
def half(a):
    return a / 2
print(sq(5), half(5))
for j in range(10, 0, -3):
    print(j)
