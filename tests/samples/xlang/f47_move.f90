program t47
  implicit none
  integer, allocatable :: a(:), b(:)
  integer :: i
  allocate(a(3))
  do i = 1, 3
    a(i) = i + 10
  end do
  call move_alloc(a, b)
  print *, size(b), b(2)
  if (.not. allocated(a)) print *, 'moved'
end program t47
