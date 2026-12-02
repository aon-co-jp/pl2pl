program t57
  implicit none
  integer :: a(6), n
  a = (/ 3, 8, 4, 0, 9, 8 /)
  n = count(a > 3)
  print *, n, count(a == 8), count(a /= 0)
  if (count(a < 4) == 2) print *, 'two'
end program t57
