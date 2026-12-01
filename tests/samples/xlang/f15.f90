program f15
  integer :: i, s
  s = 0
  do i = 1, 10
    if (mod(i, 2) == 0) cycle
    if (i > 7) exit
    s = s + i
  end do
  print *, s, i
end program f15
