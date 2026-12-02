program f35
  implicit none
  integer :: total
  real :: scale
  integer :: i
  total = 10
  scale = 2.5
  call bump()
  do i = 1, 3
    total = total + i
  end do
  print *, total
  call show()
contains
  subroutine bump()
    total = total + 5
    scale = scale * 2.0
  end subroutine bump
  subroutine show()
    print *, total, scale
  end subroutine show
end program f35
