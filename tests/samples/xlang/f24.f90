module mymod
  implicit none
contains
  integer function sq(n)
    integer :: n
    sq = n * n
  end function sq
  subroutine hello(k)
    integer :: k
    print *, 'k=', k
  end subroutine hello
end module mymod

program f24
  use mymod
  implicit none
  integer :: i
  i = sq(7)
  call hello(i)
end program f24
