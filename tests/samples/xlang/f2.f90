program f2
  implicit none
  integer :: i, j, n = 0
  do i = 1, 3
    do j = i, 1, -1
      n = n + i * j
    end do
  end do
  do i = 5, 1
    n = n + 100
  end do
  print *, n, i, j
end program f2
