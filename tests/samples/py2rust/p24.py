class Box:
    def __init__(self, w: int, h: int):
        self.w = w
        self.h = h

    def area(self, scale: int = 1, extra: int = 0) -> int:
        return self.w * self.h * scale + extra


def main():
    b = Box(h=3, w=2)
    print(b.area())
    print(b.area(extra=5))
    print(b.area(2, extra=1))


main()
