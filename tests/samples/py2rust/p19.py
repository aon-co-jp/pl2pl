def safe_div(a, b):
    r = 0
    try:
        r = a // b
    except ZeroDivisionError:
        r = -1
    return r

print(safe_div(10, 2))
print(safe_div(10, 0))
x = 1
try:
    raise ValueError("bad")
except ValueError:
    x = 2
finally:
    print("done")
print(x)
