program f17
  integer :: i, j, s
  s = 0
  do i = 1, 4
    do j = i, 4
      s = s + mod(-i * j, 3)
    end do
  end do
  print *, s, mod(-7, 3), abs(-7)
end program f17
