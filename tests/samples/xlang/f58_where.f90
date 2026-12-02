program t58
  implicit none
  integer :: a(5)
  real :: r(3)
  a = (/ 3, -1, 4, -5, 9 /)
  where (a < 0) a = 0
  print *, a
  where (a >= 4) a = 1
  print *, a
  r = (/ 1.5, -2.0, 3.0 /)
  where (r < 0.0) r = 0.0
  print *, r
end program t58
