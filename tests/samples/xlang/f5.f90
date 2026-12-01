program f5
  implicit none
  integer :: a(5), i, s = 0
  real :: r(3)
  do i = 1, 5
    a(i) = i * i
  end do
  do i = 1, 5
    s = s + a(i)
  end do
  r(1) = 0.5
  r(2) = r(1) * 3.0
  print *, s, a(3)
  print *, r(2)
end program f5
