program w2
  implicit none
  integer :: a(2,3), b(2,3)
  integer :: i, j
  do j = 1, 3
    do i = 1, 2
      a(i,j) = i * 10 + j - 4
    end do
  end do
  b = 0
  where (a > 10)
    b = a
  elsewhere
    b = -1
  end where
  do j = 1, 3
    do i = 1, 2
      print *, b(i,j)
    end do
  end do
end program w2
