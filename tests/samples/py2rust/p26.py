def half(x: float) -> float:
    return x / 2.0


def mix(n: int, r: float = 1.5) -> float:
    return n * r


class Scale:
    def __init__(self, k: int):
        self.k = k

    def apply(self, v: float) -> float:
        return v * 3.0


print(half(3.0))
print(half(5))
print(mix(4))
print(mix(4, 2.5))
s = Scale(2)
print(s.apply(1.25))
a = half(7.0)
print(a)


def twice(n: int) -> float:
    k = n + 1
    return half(k) + half(n)


m = 9
print(half(m))
print(twice(3))
