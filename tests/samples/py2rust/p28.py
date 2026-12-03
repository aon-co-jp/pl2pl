def longer(a: str, b: str) -> str:
    if len(a) > len(b):
        return a
    return b


def same(a: str, b: str) -> bool:
    return a == b


class User:
    def __init__(self, name: str):
        self.name = name

    def hello(self) -> str:
        return "hi " + self.name


x = longer("abc", "de")
print(x, len(x))
print(same("a", "a"))
if x == "abc":
    print("yes")
u = User("bob")
print(u.hello())
print(u.name)
