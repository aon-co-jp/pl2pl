program t40
  implicit none
  real :: x
  double precision :: d
  integer :: i
  x = 2.0
  d = 3.0d0
  print *, sqrt(x)
  print *, d ** 2
  print *, x ** 3
  i = int(7.9)
  print *, i, real(i) / 2.0
  print *, mod(17, 5), 7 / 2
end program t40