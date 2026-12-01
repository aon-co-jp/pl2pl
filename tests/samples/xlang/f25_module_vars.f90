module cfg
  implicit none
  integer :: total = 10
  real :: rate = 0.5
contains
  subroutine bump(n)
    integer :: n
    total = total + n
  end subroutine bump
end module cfg

program f25
  use cfg
  implicit none
  call bump(5)
  call bump(7)
  print *, total
  print *, rate * 2.0
end program f25
