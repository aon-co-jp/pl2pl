program f13
  integer :: k
  real :: x
  double precision :: y
  x = 2.7
  k = int(x) + int(-x)
  print *, k
  x = sin(0.5) + cos(0.5) + real(k)
  print *, x
  y = exp(1.0d0) + log(10.0d0)
  print *, y
end program f13
