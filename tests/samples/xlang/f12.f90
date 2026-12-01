program f12
  integer :: i, k
  real :: x
  i = 17
  k = mod(i, 5) + abs(-3) + max(i, 20) + min(2, i)
  x = sqrt(2.0) + abs(-1.5)
  print *, k
  print *, x
end program f12
