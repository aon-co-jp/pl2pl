program f22
  character(len=6) :: names(3)
  integer :: i
  names(1) = 'alpha'
  names(2) = 'beta'
  names(3) = names(1) // 'x'
  do i = 1, 3
    print *, i, trim(names(i))
  end do
  print *, len(names(2))
end program f22
