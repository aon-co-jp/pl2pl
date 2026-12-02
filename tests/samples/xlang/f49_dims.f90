program t49
  implicit none
  integer :: m(2,3), i, j, t
  do i = 1, 2
    do j = 1, 3
      m(i, j) = i * 10 + j
    end do
  end do
  t = 0
  do i = 1, size(m, 1)
    do j = 1, size(m, 2)
      t = t + m(i, j)
    end do
  end do
  print *, t
  print *, size(m)
  print *, maxval(m), minval(m)
end program t49
