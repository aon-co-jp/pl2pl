class Animal:
    def __init__(self, legs: int):
        self.legs = legs

    def count(self) -> int:
        return self.legs

    def double(self) -> int:
        return self.count() * 2


class Dog(Animal):
    def tail(self) -> int:
        return self.legs + 1


class Puppy(Dog):
    def count(self) -> int:
        return self.legs - 1


d = Dog(4)
print(d.count())
print(d.double())
print(d.tail())
p = Puppy(4)
print(p.double())
print(p.tail())
