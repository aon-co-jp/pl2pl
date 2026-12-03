def half(x: float):
    return x / 2.0

def area(w: float, h: float) -> float:
    return w * h

n = 7
print(half(1.5))
print(half(n))
print(half(n + 3))
print(area(2.5, n * 2))
print(half(n - 1 * 2))
print(area(n, n + 0.5))
