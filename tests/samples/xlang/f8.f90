program f8
  implicit none
  integer :: i = 7, j = 2
  real :: x = 1.0, z
  z = x * (i / 2)
  print *, z
  z = x * (i / j) + i / 2.0
  print *, z
end program f8
