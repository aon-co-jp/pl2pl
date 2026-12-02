program f52
  implicit none
  integer :: a(2,2,2)
  integer :: i, j, k, s
  s = 0
  do k = 1, 2
    do j = 1, 2
      do i = 1, 2
        a(i,j,k) = i + 10*j + 100*k
        s = s + a(i,j,k)
      end do
    end do
  end do
  print *, s, a(2,2,2), a(1,2,1)
end program f52
