program t43
  implicit none
  real, allocatable :: m(:,:)
  integer :: i, j
  allocate(m(2, 3))
  do i = 1, 2
    do j = 1, 3
      m(i, j) = i * 10 + j
    end do
  end do
  print *, m(2, 3), size(m, 2)
  deallocate(m)
end program t43