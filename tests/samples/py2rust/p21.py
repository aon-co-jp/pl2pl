def total(xs):
    s = 0
    for x in xs:
        s += x
    return s

def add_one(xs):
    xs.append(len(xs) + 1)

def squares(n):
    out = []
    for i in range(n):
        out.append(i * i)
    return out

a = [1, 2, 3]
print(total(a))
add_one(a)
print(len(a))
print(total(a))
b = squares(5)
print(b)
print(total(b))
