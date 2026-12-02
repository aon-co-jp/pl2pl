program f34
  implicit none
  integer :: a(4) = (/ 5, 6, 7, 8 /)
  call run()
contains
  subroutine run()
    print *, a(1), a(4)
  end subroutine run
end program f34