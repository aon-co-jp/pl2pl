def greet(name: str) -> str:
    return "hi " + name


def twice(s: str) -> str:
    return s + s


class Tag:
    def __init__(self, n: int):
        self.n = n

    def wrap(self, w: str) -> str:
        return "<" + w + ">"


who = "bob"
print(greet(who))
print(greet("amy"))
print(twice("ab"))
print(greet(who))
msg = greet("zed")
print(msg)
t = Tag(1)
print(t.wrap("x"))
