program t42
  implicit none
  integer, allocatable :: v(:)
  integer :: i, n, s
  n = 5
  allocate(v(n))
  s = 0
  do i = 1, n
    v(i) = i * i
    s = s + v(i)
  end do
  print *, s
  print *, size(v)
  deallocate(v)
end program t42