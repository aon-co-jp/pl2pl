program p
  implicit none
  integer :: a(2,2,2), b(2,2,2), i, j, k
  do i = 1, 2
    do j = 1, 2
      do k = 1, 2
        a(i,j,k) = i*100 + j*10 + k
      end do
    end do
  end do
  b = 0
  where (a > 150)
    b = a
  elsewhere
    b = -1
  end where
  do i = 1, 2
    do j = 1, 2
      do k = 1, 2
        print *, b(i,j,k)
      end do
    end do
  end do
end program p
