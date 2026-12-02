program t48
  implicit none
  integer :: m(2,3), i, j
  m = reshape((/ 1, 2, 3, 4, 5, 6 /), (/ 2, 3 /))
  do i = 1, 2
    print *, (m(i, j), j = 1, 3)
  end do
  print *, sum(m)
end program t48
