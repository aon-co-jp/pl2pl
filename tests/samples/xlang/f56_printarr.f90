program t56
  implicit none
  integer :: a(5), i
  real :: r(3)
  a = (/ 3, 0, 4, 0, 9 /)
  r = (/ 1.5, 2.25, 3.0 /)
  print *, a
  print *, 'r:', r
  do i = 1, 5
    if (mod(a(i), 2) == 0) cycle
    print *, i, a(i)
  end do
end program t56
