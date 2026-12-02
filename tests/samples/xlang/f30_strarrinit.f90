program f30
  implicit none
  character(len=5) :: nm(3) = (/ 'one  ', 'two  ', 'three' /)
  integer :: i
  do i = 1, 3
    print *, trim(nm(i))
  end do
  print *, len(nm(1))
end program f30
