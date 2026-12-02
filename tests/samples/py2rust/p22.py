def vol(w, h=2, d=1):
    return w * h * d

print(vol(3))
print(vol(3, 4))
print(vol(3, d=5))
print(vol(h=4, w=2))
print(vol(2, d=3, h=5))
