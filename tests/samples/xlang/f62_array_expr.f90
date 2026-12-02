program ae
  integer :: a(4), b(4), c(4)
  a = (/ 1, 2, 3, 4 /)
  b = (/ 10, 20, 30, 40 /)
  c = a + b
  print *, c
  c = a * b - 1
  print *, c
end program ae
