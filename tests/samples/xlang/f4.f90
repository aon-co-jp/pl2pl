program f4
  implicit none
  integer :: i, k = 0
  real :: x = 1.5
  double precision :: y = 2.0d0
  do i = 1, 4
    k = k + i ** 2
  end do
  x = x ** 2
  y = y ** 0.5d0
  print *, k, 2 ** 10
  print *, x
  print *, y
end program f4
