program f53
  implicit none
  integer :: a(2,2,2)
  integer :: i, j, k
  do k = 1, 2
    do j = 1, 2
      do i = 1, 2
        a(i,j,k) = i * j * k
      end do
    end do
  end do
  print *, sum(a), maxval(a), minval(a), size(a)
  print *, size(a, 3)
end program f53
