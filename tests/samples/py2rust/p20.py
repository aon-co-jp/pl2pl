class Counter:
    def __init__(self, start, step):
        self.n = start
        self.step = step

    def inc(self):
        self.n += self.step

    def add(self, x):
        self.n = self.n + x
        return self.n

    def get(self):
        return self.n

c = Counter(10, 3)
c.inc()
c.inc()
print(c.get())
print(c.add(5))
c.n = 100
print(c.n)
print(c.get() + 1)
