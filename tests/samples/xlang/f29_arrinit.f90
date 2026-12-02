module cfg
  implicit none
  integer :: p(4) = (/ 10, 20, 30, 40 /)
  real :: q(3) = (/ 1.5, 2.5, 3.5 /)
contains
  subroutine inc()
    p(2) = p(2) + 1
  end subroutine inc
end module cfg

program f29
  use cfg
  implicit none
  integer :: a(3) = (/ 1, 2, 3 /)
  integer :: i, s
  call inc()
  s = 0
  do i = 1, 3
    s = s + a(i)
  end do
  print *, s
  print *, p(1), p(2), p(4)
  print *, q(2)
end program f29
