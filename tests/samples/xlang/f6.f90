program f6
  implicit none
  integer, parameter :: n = 4
  real, parameter :: h = 0.25
  integer :: a(n), i, s = 0
  do i = 1, n
    a(i) = i + n
  end do
  do i = n, 1, -1
    s = s * 2 + a(i)
  end do
  print *, s, n
  print *, h * 4.0
end program f6
