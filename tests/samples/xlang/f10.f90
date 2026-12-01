program f10
  integer :: a(3, 3), i, j, s
  s = 0
  do i = 1, 3
    do j = 1, 3
      a(i, j) = i * 10 + j
    end do
  end do
  do i = 1, 3
    s = s + a(i, i)
  end do
  print *, s, a(2, 3)
end program f10
