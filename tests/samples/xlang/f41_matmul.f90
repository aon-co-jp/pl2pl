program t41
  implicit none
  integer, parameter :: n = 3
  integer :: a(n, n), b(n, n), c(n, n)
  integer :: i, j, k
  do i = 1, n
    do j = 1, n
      a(i, j) = i + j
      b(i, j) = i * j
      c(i, j) = 0
    end do
  end do
  do i = 1, n
    do j = 1, n
      do k = 1, n
        c(i, j) = c(i, j) + a(i, k) * b(k, j)
      end do
    end do
  end do
  do i = 1, n
    print *, c(i, 1), c(i, 2), c(i, 3)
  end do
  print *, size(a, 1)
end program t41