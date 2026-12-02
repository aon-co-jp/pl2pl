program t37
  implicit none
  integer :: i, n, s
  n = 0
  s = 0
  do while (n < 10)
    n = n + 1
    if (mod(n, 2) == 0) cycle
    if (n > 7) exit
    s = s + n
  end do
  print *, s
  do i = 10, 1, -3
    print *, i
  end do
end program t37