module names
  implicit none
  character(len=4) :: tag(3) = (/ 'ab  ', 'cd  ', 'efgh' /)
  integer :: g(2,2) = reshape((/ 1, 2, 3, 4 /), (/ 2, 2 /))
contains
  subroutine show()
    integer :: i
    do i = 1, 3
      print *, trim(tag(i))
    end do
    print *, g(1,2), g(2,1)
  end subroutine show
end module names

program f33
  use names
  implicit none
  call show()
  tag(2) = 'zz'
  print *, trim(tag(2))
end program f33
