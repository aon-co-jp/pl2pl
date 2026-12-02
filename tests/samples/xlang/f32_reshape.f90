program f32
  implicit none
  integer :: m(2,3) = reshape((/ 1, 2, 3, 4, 5, 6 /), (/ 2, 3 /))
  integer :: i, j, s
  s = 0
  do i = 1, 2
    do j = 1, 3
      s = s + m(i,j) * (10 * i + j)
    end do
  end do
  print *, s
  print *, m(1,2), m(2,3)
end program f32
